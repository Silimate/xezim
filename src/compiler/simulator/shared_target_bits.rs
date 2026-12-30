//! §6.6.1: continuous assignments that drive the same bits of a signal and
//! that elaboration has not resolved into one driver.
//!
//! Elaboration resolves overlapping drivers of a whole net, of a bit- or
//! part-select of a vector and of a member of a packed struct. Drivers of a
//! select inside one of these (`w[3].f`, `s.m[1]`), or of an element of a net
//! with several packed dimensions, reach the simulator as separate
//! assignments, and the one that runs last wins. The order comes from sorting
//! all combinational code by what it reads and writes, which depends on what
//! is compiled. So a design with such drivers leaves out the lowerings that
//! would change it (`BytecodeCompiler::unresolved_drivers`), until elaboration
//! resolves them too.

use super::*;
use crate::compiler::elaborate::{
    ContinuousAssignment, FullContinuousAssignment, PendingContAssign,
};

/// By signal, the bit ranges `(high, low)` that drivers write.
type DrivenRanges = HashMap<usize, Vec<(u32, u32)>>;

impl Simulator {
    /// Whether elaboration leaves overlapping drivers of `target` unresolved
    /// (see the module comment). For a concatenation, whether it does so for
    /// any part.
    fn is_nested_select_target(&self, target: &Expression) -> bool {
        let whole = |e: &Expression| matches!(&e.kind, ExprKind::Ident(h) if h.path.iter().all(|s| s.selects.is_empty()));
        let nested_select = |base: &Expression| match &base.kind {
            ExprKind::Ident(h) if whole(base) => {
                let name = Self::flat_ident_name(h, &self.module);
                let dims = self.module.packed_full_dims.get(name.as_ref());
                dims.is_some_and(|d| d.len() > 1)
            }
            _ => true,
        };
        match &target.kind {
            ExprKind::Paren(inner) => self.is_nested_select_target(inner),
            ExprKind::Concatenation(parts) => {
                parts.iter().any(|part| self.is_nested_select_target(part))
            }
            ExprKind::MemberAccess(m) => !whole(&m.expr),
            ExprKind::Index { expr, .. } => nested_select(expr),
            ExprKind::RangeSelect(r) => nested_select(&r.expr),
            ExprKind::Ident(_) => !whole(target),
            _ => false,
        }
    }

    /// Whether an assignment to `target` can drive a signal of `ranges`: true
    /// also when the signal is not found under the target's own name, and has
    /// to be looked up in a scope.
    fn may_drive(&self, target: &Expression, ranges: &DrivenRanges) -> bool {
        let base = match &target.kind {
            ExprKind::Ident(h) => {
                let name = Self::flat_ident_name(h, &self.module);
                // `s.f` is a member of the signal `s`, unless it is a signal.
                let id = std::iter::once(name.len())
                    .chain(name.rmatch_indices('.').map(|(end, _)| end))
                    .find_map(|end| self.signal_name_to_id.get(&name[..end]));
                return id.is_none_or(|id| ranges.contains_key(id));
            }
            ExprKind::Concatenation(parts) => {
                return parts.iter().any(|part| self.may_drive(part, ranges));
            }
            ExprKind::Paren(inner) => inner,
            ExprKind::MemberAccess(m) => &m.expr,
            ExprKind::Index { expr, .. } => expr,
            ExprKind::RangeSelect(r) => &r.expr,
            _ => return false,
        };
        self.may_drive(base, ranges)
    }

    /// The bits `(signal, high, low)` that `target` selects by constant indices
    /// (`hit[2][0]`, `hit[1 + Cfg.N]`) from a whole packed signal, from an
    /// unpacked array of them, whose elements are signals of their own, or
    /// from a member (`w[3].f[7:4]`). None for any other target, and when an
    /// index is outside the range.
    fn packed_index_bits(
        &self,
        target: &Expression,
        scope: Option<&str>,
    ) -> Option<(usize, u32, u32)> {
        // The last select in the source is the first here.
        let mut selects = Vec::new();
        let mut base = target;
        let hier = loop {
            let inner = match &base.kind {
                ExprKind::Index { expr, .. } => expr,
                ExprKind::RangeSelect(r) => &r.expr,
                ExprKind::Ident(h) if h.path.iter().all(|s| s.selects.is_empty()) => break h,
                ExprKind::MemberAccess(_) if !selects.is_empty() => {
                    return self.member_part_bits(base, &selects, scope);
                }
                _ => return None,
            };
            selects.push(base);
            base = inner;
        };
        let name = Self::flat_ident_name(hier, &self.module);
        let scoped = scope.map(|s| format!("{s}.{name}"));
        let unpacked_dims = |n: &str| {
            if self.signal_name_to_id.contains_key(n) {
                Some(0)
            } else if self.array_first_id.contains_key(n) {
                Some(1)
            } else {
                self.array_nd_first_id.get(n).map(|(_, shape)| shape.len())
            }
        };
        let (name, unpacked) = [scoped.as_deref(), Some(name.as_ref())]
            .into_iter()
            .flatten()
            .find_map(|n| Some((n, unpacked_dims(n)?)))?;
        let compiler = self.cont_assign_compiler(scope.map(str::to_string));
        let label = |index: &Expression| compiler.const_elem_label(index);
        let (packed, unpacked) = selects.split_at(selects.len().checked_sub(unpacked)?);
        let element = unpacked.iter().rev().map(|select| match &select.kind {
            ExprKind::Index { index, .. } => label(index),
            _ => None,
        });
        let id = self.elem_cell(name, &element.collect::<Option<Vec<_>>>()?)?;
        if is_packed_id(id) {
            return None;
        }
        let width = self.signal_widths[id];
        if packed.is_empty() {
            return Some((id, width.checked_sub(1)?, 0));
        }
        let dims = self.module.packed_full_dims.get(name)?;
        let (low, width, ..) = Self::member_select_slice(dims, width, packed, label)?;
        Some((id, low + width - 1, low))
    }

    /// The bits `(signal, high, low)` that `selects`, the last one in the
    /// source first, select from `member` of a structure. None when the
    /// member's place or its ranges are unknown, and when an index is not
    /// constant or outside the range.
    fn member_part_bits(
        &self,
        member: &Expression,
        selects: &[&Expression],
        scope: Option<&str>,
    ) -> Option<(usize, u32, u32)> {
        let compiler = || self.cont_assign_compiler(scope.map(str::to_string));
        let types = compiler();
        let dims = types
            .member_chain_dims(member)
            .or_else(|| types.member_chain_struct_elem_dims(member))?;
        let &[(id, high, low)] = compiler().stored_bits(member)?.as_slice() else {
            return None;
        };
        let label = |index: &Expression| types.const_elem_label(index);
        let (offset, width, ..) = Self::member_select_slice(&dims, high - low + 1, selects, label)?;
        Some((id, low + offset + width - 1, low + offset))
    }

    /// The bits that a continuous assignment to `target`, whose names are
    /// looked up in `scope` first, drives, as `(signal, high, low)`. A select
    /// whose bits are not known before the run counts as all it selects from.
    /// Empty when `target` names no signal.
    fn driven_bits(&self, target: &Expression, scope: Option<&str>) -> Vec<(usize, u32, u32)> {
        let base = match &target.kind {
            ExprKind::Concatenation(parts) => {
                return parts
                    .iter()
                    .flat_map(|part| self.driven_bits(part, scope))
                    .collect();
            }
            ExprKind::Ident(_) => None,
            ExprKind::Paren(inner) => return self.driven_bits(inner, scope),
            ExprKind::MemberAccess(m) => Some(&m.expr),
            ExprKind::Index { expr, .. } => Some(expr),
            ExprKind::RangeSelect(r) => Some(&r.expr),
            _ => return Vec::new(),
        };
        let compiler = self.cont_assign_compiler(scope.map(str::to_string));
        if let Some(bits) = compiler.stored_bits(target) {
            return bits;
        }
        if let Some(bits) = self.packed_index_bits(target, scope) {
            return vec![bits];
        }
        if let Some(base) = base {
            return self.driven_bits(base, scope);
        }
        let mut names = HashSet::default();
        Self::collect_lhs_writes(target, &self.module, &mut names);
        names
            .iter()
            .flat_map(|name| {
                let scoped = scope.map(|s| format!("{s}.{name}"));
                let cells = [scoped.as_deref(), Some(name.as_str())]
                    .into_iter()
                    .flatten()
                    .find_map(|n| self.cells_named(n));
                cells.unwrap_or_default()
            })
            .filter(|&id| !is_packed_id(id))
            .map(|id| (id, self.signal_widths[id].saturating_sub(1), 0))
            .collect()
    }

    /// The signals that `name` stands for: one, or those of the elements of an
    /// unpacked array. None when it names neither.
    fn cells_named(&self, name: &str) -> Option<std::ops::Range<usize>> {
        if let Some(id) = self.elem_cell(name, &[]) {
            return Some(id..id + 1);
        }
        let count = |&(low, high): &(i64, i64)| high.abs_diff(low) as usize + 1;
        if let Some(&(first, low, high)) = self.array_first_id.get(name) {
            return Some(first..first + count(&(low, high)));
        }
        let (first, shape) = self.array_nd_first_id.get(name)?;
        Some(*first..first + shape.iter().map(count).product::<usize>())
    }

    /// `driven_bits` of `ca`, in the scope its names belong to. Empty for a
    /// port connection whose two sides are one signal: it drives nothing.
    fn cont_assign_bits(&self, ca: &FullContinuousAssignment) -> Vec<(usize, u32, u32)> {
        let whole_signal = |e: &Expression| match &e.kind {
            ExprKind::Ident(h) => {
                let name = Self::flat_ident_name(h, &self.module);
                self.signal_name_to_id.get(name.as_ref()).copied()
            }
            _ => None,
        };
        let target = whole_signal(&ca.lhs);
        if target.is_some() && target == whole_signal(&ca.rhs) {
            return Vec::new();
        }
        let scope = if ca.rhs_parent_scoped || self.names_top_level_signal(&ca.lhs) {
            None
        } else {
            // As `build_comb_entries` finds it.
            self.infer_contassign_scope_hint(&ca.lhs, &ca.rhs)
                .or_else(|| {
                    let (mut writes, mut reads) = (HashSet::default(), HashSet::default());
                    Self::collect_lhs_writes(&ca.lhs, &self.module, &mut writes);
                    Self::collect_expr_reads(&ca.rhs, &self.module, &mut reads);
                    self.infer_scope_from_rw_sets(&writes, &reads)
                })
        };
        self.driven_bits(&ca.lhs, scope.as_deref())
    }

    /// How many drivers among the continuous assignments `cas` and `pending`
    /// share bits with another one and stay unresolved (see the module
    /// comment). 0, after one look at each target, for a design in which none
    /// drives a nested select.
    pub(super) fn count_unresolved_drivers(
        &self,
        cas: &[ContinuousAssignment],
        pending: &[PendingContAssign],
    ) -> usize {
        let mut ranges = DrivenRanges::default();
        let mut others: Vec<FullContinuousAssignment> = Vec::new();
        // The nested selects first: they give the signals to look for.
        for ca in cas {
            if let ContinuousAssignment::Full(f) = ca
                && self.is_nested_select_target(&f.lhs)
            {
                for (id, hi, lo) in self.cont_assign_bits(f) {
                    ranges.entry(id).or_default().push((hi, lo));
                }
            }
        }
        // A plain name stands for a select only if it is a port, and a select
        // is connected to it.
        let maybe_nested = |p: &PendingContAssign| {
            !matches!(&p.lhs_source.kind, ExprKind::Ident(h)
                if h.path.len() == 1
                    && h.path[0].selects.is_empty()
                    && !p.ctx.port_map.contains_key(&h.path[0].name.name))
        };
        let nested: Vec<bool> = pending
            .iter()
            .map(|p| maybe_nested(p) && self.is_nested_select_target(&p.materialize_lhs()))
            .collect();
        for (p, _) in pending.iter().zip(&nested).filter(|(_, nested)| **nested) {
            let ca = p.materialize_ref(&self.module.parameters).into_full();
            for (id, hi, lo) in self.cont_assign_bits(&ca) {
                ranges.entry(id).or_default().push((hi, lo));
            }
        }
        if ranges.is_empty() {
            return 0;
        }
        // Then the other drivers of these signals.
        for ca in cas {
            let may_drive = match ca {
                ContinuousAssignment::PlainLink { lhs, .. } => self
                    .signal_name_to_id
                    .get(lhs.as_str())
                    .is_none_or(|id| ranges.contains_key(id)),
                ContinuousAssignment::Full(f) => {
                    !self.is_nested_select_target(&f.lhs) && self.may_drive(&f.lhs, &ranges)
                }
            };
            if may_drive {
                others.push(ca.clone().into_full());
            }
        }
        for (p, _) in pending.iter().zip(&nested).filter(|(_, nested)| !**nested) {
            if self.may_drive(&p.materialize_lhs(), &ranges) {
                others.push(p.materialize_ref(&self.module.parameters).into_full());
            }
        }
        for ca in &others {
            for (id, hi, lo) in self.cont_assign_bits(ca) {
                if let Some(ranges) = ranges.get_mut(&id) {
                    ranges.push((hi, lo));
                }
            }
        }
        let shared = |of_signal: &mut Vec<(u32, u32)>| {
            of_signal.sort_unstable_by_key(|&(_, lo)| lo);
            // The highest bit of the ranges seen so far.
            let mut top = None;
            let mut count = 0;
            for (i, &(hi, lo)) in of_signal.iter().enumerate() {
                let with_earlier = top.is_some_and(|top| lo <= top);
                let with_later = of_signal.get(i + 1).is_some_and(|&(_, next)| next <= hi);
                count += usize::from(with_earlier || with_later);
                top = top.max(Some(hi));
            }
            count
        };
        let mut counts: Vec<(usize, usize)> = ranges
            .iter_mut()
            .map(|(&id, of_signal)| (shared(of_signal), id))
            .filter(|&(count, _)| count > 0)
            .collect();
        if std::env::var_os("XEZIM_COMPILE_FAIL_STATS").is_some() {
            counts.sort_unstable_by(|a, b| b.cmp(a));
            for &(count, id) in counts.iter().take(5) {
                let name = self.name_for_id(id);
                eprintln!("[COMPILE_FAIL_SAMPLE] {count} drivers share bits of {name}");
            }
        }
        counts.iter().map(|&(count, _)| count).sum()
    }
}
