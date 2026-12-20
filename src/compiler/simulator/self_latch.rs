//! `@*` blocks that read a variable before they overwrite it.
//!
//! IEEE 1800-2023 §9.4.2.2, §4.4: `always @(*) begin d = sel ? in : q; q = aq;
//! end` runs at each change of its inputs. When `sel` follows the same clock
//! as `aq` through some logic, its change comes after `aq`'s, so the block
//! runs twice and the second run reads the new `q`. The settle loop runs an
//! entry once, after all its inputs have settled, and left `d` on the old `q`.
//! Such an entry runs a second time when the source of an overwritten
//! variable changed two or more combinational levels before its last input.
//! When nothing arrives that late, the block runs once, and `c = b; b = a;`
//! stays one change behind, as written.

use super::bytecode::Insn;
use super::comb_compilation::signal_id_u32;
use super::*;

/// One signal in the sensitivity of a self-latching entry.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct SelfLatchInput {
    pub(super) id: u32,
    /// Combinational entries between the signal and a register.
    pub(super) depth: u32,
    /// An overwritten variable takes its new value from this signal.
    pub(super) source: bool,
}

/// Inputs above this count keep the single run.
const MAX_INPUTS: usize = 256;

/// A variable by name, with the index of an element when that is a literal.
#[derive(Clone, PartialEq)]
struct Var {
    base: String,
    index: Option<i64>,
}

impl Var {
    fn of(e: &Expression) -> Option<Self> {
        match &e.kind {
            ExprKind::Paren(e) => Self::of(e),
            ExprKind::Ident(h) => {
                let base: Vec<&str> = h.path.iter().map(|s| s.name.name.as_str()).collect();
                let index = match h.path.last()?.selects.first() {
                    Some(s) => literal_index(s),
                    None => None,
                };
                Some(Self {
                    base: base.join("."),
                    index,
                })
            }
            ExprKind::Index { expr, index } => {
                let mut v = Self::of(expr)?;
                if let ExprKind::Ident(h) = &expr.kind
                    && h.path.iter().all(|s| s.selects.is_empty())
                {
                    v.index = literal_index(index);
                }
                Some(v)
            }
            ExprKind::RangeSelect { expr, .. } | ExprKind::MemberAccess { expr, .. } => {
                Self::of(expr)
            }
            _ => None,
        }
    }

    fn overlaps(&self, other: &Self) -> bool {
        let within = |a: &str, b: &str| {
            a.strip_prefix(b)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        };
        (within(&self.base, &other.base) || within(&other.base, &self.base))
            && match (self.index, other.index) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            }
    }
}

fn literal_index(e: &Expression) -> Option<i64> {
    match &e.kind {
        ExprKind::Number(NumberLiteral::Integer { .. }) => {
            super::elaborate::const_eval_i64_with_params(e, None)
        }
        ExprKind::Paren(e) => literal_index(e),
        _ => None,
    }
}

/// Variables `e` reads. `None` for anything but plain operators and selects:
/// a call may have effects, which a second run would repeat.
fn expr_reads(e: &Expression, out: &mut Vec<Var>) -> Option<()> {
    match &e.kind {
        ExprKind::Number(_) | ExprKind::StringLiteral(_) => {}
        ExprKind::Paren(e) => expr_reads(e, out)?,
        ExprKind::Ident(h) => {
            for s in h.path.iter().flat_map(|s| &s.selects) {
                expr_reads(s, out)?;
            }
            out.push(Var::of(e)?);
        }
        ExprKind::Index { expr, index } => {
            expr_reads(index, out)?;
            select_base_reads(expr, out)?;
            out.push(Var::of(e)?);
        }
        ExprKind::RangeSelect {
            expr, left, right, ..
        } => {
            expr_reads(left, out)?;
            expr_reads(right, out)?;
            select_base_reads(expr, out)?;
            out.push(Var::of(e)?);
        }
        ExprKind::MemberAccess { expr, .. } => {
            select_base_reads(expr, out)?;
            out.push(Var::of(e)?);
        }
        ExprKind::Unary { op, operand } => {
            if matches!(
                op,
                UnaryOp::PreIncr | UnaryOp::PreDecr | UnaryOp::PostIncr | UnaryOp::PostDecr
            ) {
                return None;
            }
            expr_reads(operand, out)?;
        }
        ExprKind::Binary { left, right, .. } => {
            expr_reads(left, out)?;
            expr_reads(right, out)?;
        }
        ExprKind::Conditional {
            condition,
            then_expr,
            else_expr,
        } => {
            expr_reads(condition, out)?;
            expr_reads(then_expr, out)?;
            expr_reads(else_expr, out)?;
        }
        ExprKind::Concatenation(parts) => {
            for p in parts {
                expr_reads(p, out)?;
            }
        }
        ExprKind::Replication { count, exprs } => {
            expr_reads(count, out)?;
            for p in exprs {
                expr_reads(p, out)?;
            }
        }
        ExprKind::SystemCall { name, args } if name == "$signed" || name == "$unsigned" => {
            for a in args {
                expr_reads(a, out)?;
            }
        }
        _ => return None,
    }
    Some(())
}

/// The index expressions below a select's base; the base itself is no read of
/// its own (`m[1][j]` reads `m[1]`, not all of `m`).
fn select_base_reads(e: &Expression, out: &mut Vec<Var>) -> Option<()> {
    match &e.kind {
        ExprKind::Paren(e) | ExprKind::MemberAccess { expr: e, .. } => select_base_reads(e, out),
        ExprKind::Ident(h) => {
            for s in h.path.iter().flat_map(|s| &s.selects) {
                expr_reads(s, out)?;
            }
            Some(())
        }
        ExprKind::Index { expr, index } => {
            expr_reads(index, out)?;
            select_base_reads(expr, out)
        }
        ExprKind::RangeSelect {
            expr, left, right, ..
        } => {
            expr_reads(left, out)?;
            expr_reads(right, out)?;
            select_base_reads(expr, out)
        }
        _ => expr_reads(e, out),
    }
}

#[derive(Default)]
struct BodyScan {
    /// Reads of a variable no earlier statement writes.
    exposed: Vec<Var>,
    writes: Vec<Var>,
    /// Right-hand reads of each write to a variable in `exposed`.
    overwrites: Vec<Vec<Var>>,
}

impl BodyScan {
    fn reads(&mut self, e: &Expression, written: &[Var]) -> Option<Vec<Var>> {
        let mut reads = Vec::new();
        expr_reads(e, &mut reads)?;
        for r in &reads {
            if !written.iter().any(|w| w.overlaps(r)) {
                self.exposed.push(r.clone());
            }
        }
        Some(reads)
    }

    /// Scan `st`, with `written` the variables written before it. `None` for a
    /// statement whose second run could show.
    fn stmt(&mut self, st: &Statement, written: &mut Vec<Var>) -> Option<()> {
        match &st.kind {
            StatementKind::Null => {}
            StatementKind::SeqBlock { stmts, .. } => {
                for s in stmts.iter() {
                    self.stmt(s, written)?;
                }
            }
            StatementKind::If {
                condition,
                then_stmt,
                else_stmt,
                ..
            } => {
                self.reads(condition, written)?;
                let mut other = written.clone();
                self.stmt(then_stmt, written)?;
                if let Some(e) = else_stmt {
                    self.stmt(e, &mut other)?;
                    written.extend(other);
                }
            }
            StatementKind::Case { expr, items, .. } => {
                self.reads(expr, written)?;
                let before = written.clone();
                for it in items {
                    if it.pattern.is_some() || it.guard.is_some() {
                        return None;
                    }
                    for p in &it.patterns {
                        self.reads(p, &before)?;
                    }
                    let mut own = before.clone();
                    self.stmt(&it.stmt, &mut own)?;
                    written.extend(own.split_off(before.len()));
                }
            }
            StatementKind::BlockingAssign { lvalue, rvalue } => {
                let reads = self.reads(rvalue, written)?;
                let mut targets = vec![lvalue];
                while let Some(t) = targets.pop() {
                    if let ExprKind::Concatenation(parts) = &t.kind {
                        targets.extend(parts);
                        continue;
                    }
                    let mut index_reads = Vec::new();
                    select_base_reads(t, &mut index_reads)?;
                    for r in index_reads {
                        if !written.iter().any(|w| w.overlaps(&r)) {
                            self.exposed.push(r);
                        }
                    }
                    let target = Var::of(t)?;
                    if self.exposed.iter().any(|r| r.overlaps(&target)) {
                        self.overwrites.push(reads.clone());
                    }
                    self.writes.push(target.clone());
                    written.push(target);
                }
            }
            _ => return None,
        }
        Some(())
    }
}

/// The names the overwritten variables of `body` take their new values from.
/// Empty when the body overwrites nothing it has read, when a new value
/// depends on the block's own writes (`t = q + 1; q = t;` would count twice),
/// or when a second run could show in any other way.
pub(super) fn self_latch_sources(body: &Statement) -> Vec<String> {
    let mut scan = BodyScan::default();
    if scan.stmt(body, &mut Vec::new()).is_none() || scan.overwrites.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for reads in &scan.overwrites {
        if reads
            .iter()
            .any(|r| scan.writes.iter().any(|w| w.overlaps(r)))
        {
            return Vec::new();
        }
        for r in reads {
            if !out.contains(&r.base) {
                out.push(r.base.clone());
            }
        }
    }
    out
}

/// Does the entry only connect nets (a copy or a constant select)?
fn is_wiring(item: &CombItem) -> bool {
    match item {
        CombItem::DirectCopy { .. }
        | CombItem::FastDirectCopy { .. }
        | CombItem::FastDirectFanout { .. }
        | CombItem::BulkArrayCopy { .. } => true,
        CombItem::CompiledContAssign { compiled } => compiled.instructions.iter().all(|i| {
            matches!(
                i,
                Insn::LoadConst(..)
                    | Insn::LoadSignal(..)
                    | Insn::LoadSignalSigned(..)
                    | Insn::ClearSigned(..)
                    | Insn::Resize(..)
                    | Insn::MoveResize(..)
                    | Insn::BitSelectConst(..)
                    | Insn::RangeSelectConst(..)
                    | Insn::BlockingAssign(..)
                    | Insn::BlockingAssignRange(..)
            )
        }),
        _ => false,
    }
}

/// Fill in the depths of every self-latching entry's inputs. `entries` is in
/// writer-before-reader order, and each entry still stands for one construct.
pub(super) fn set_self_latch_depths(entries: &mut [CombEntry]) {
    if entries.iter().all(|e| e.cold.self_latch.is_empty()) {
        return;
    }
    let mut depth: HashMap<u32, u32> = HashMap::default();
    for e in entries.iter_mut() {
        let reads = e.cold.read_signal_ids.iter();
        let deepest = reads.filter_map(|id| depth.get(id)).max().copied();
        for i in &mut e.cold.self_latch {
            i.depth = depth.get(&i.id).copied().unwrap_or(0);
        }
        let own = deepest.unwrap_or(0) + u32::from(!is_wiring(&e.item));
        for &id in &e.cold.write_signal_ids {
            let d = depth.entry(id).or_insert(0);
            *d = own.max(*d);
        }
    }
}

/// `SelfLatchInput`s for an entry with the sensitivity `reads`.
pub(super) fn self_latch_inputs(reads: &[usize], sources: &[usize]) -> Vec<SelfLatchInput> {
    if sources.is_empty() || reads.len() > MAX_INPUTS || reads.iter().any(|&id| is_packed_id(id)) {
        return Vec::new();
    }
    reads
        .iter()
        .map(|&id| SelfLatchInput {
            id: signal_id_u32(id),
            depth: 0,
            source: sources.contains(&id),
        })
        .collect()
}

impl Simulator {
    /// Per comb entry, the input values at its last run; empty for an entry
    /// that isn't self-latching, and altogether when no entry is.
    pub(super) fn build_self_latch_last(&mut self) {
        self.self_latch_last.clear();
        if self
            .comb_entries
            .iter()
            .any(|e| !e.cold.self_latch.is_empty())
        {
            let values = |e: &CombEntry| {
                (e.cold.self_latch.iter())
                    .map(|i| self.signal_table[i.id as usize].clone())
                    .collect()
            };
            self.self_latch_last = self.comb_entries.iter().map(values).collect();
        }
    }

    /// The entry is about to run: must it run again afterwards? Keeps the
    /// input values for the next call.
    pub(super) fn self_latch_runs_twice(&mut self, eidx: usize, inputs: &[SelfLatchInput]) -> bool {
        let Some(last) = self.self_latch_last.get_mut(eidx) else {
            return false;
        };
        let mut source = None;
        let mut deepest = 0;
        for (i, old) in inputs.iter().zip(last) {
            let now = &self.signal_table[i.id as usize];
            if old != now {
                old.clone_from(now);
                deepest = deepest.max(i.depth);
                if i.source {
                    source = Some(source.map_or(i.depth, |d: u32| d.min(i.depth)));
                }
            }
        }
        // The source wakes the block while the first level behind a register
        // is already waiting to run, so that level is settled when the block
        // gets its turn. Anything deeper comes later and wakes it again.
        source.is_some_and(|d| d + 1 < deepest)
    }
}
