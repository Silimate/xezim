//! §11.4.12, §11.5.1: a constant select of a concatenation, read as the bits
//! of the operands it covers.
//!
//! Inlining substitutes a port's connection for every read of the port, so a
//! child that reads `i_clkph[j]` of an input wired to `{p15, ..., p0}` reaches
//! the simulator as `{p15, ..., p0}[j]`. A continuous assignment of that
//! expression reads all sixteen nets: it wakes on a change of any of them and
//! evaluates every operand each time, although its value depends on one.
//! `fold_concat_selects` spells such a select as the operands, or the bits of
//! them, that it names. It runs once the assignment's scope has been chosen
//! from the source expression, and the assignment's reads are then collected
//! from the result.
//!
//! The rewrite keeps the value exactly. A select is unsigned, and so is a
//! concatenation of the pieces (§11.8.1); a single whole operand that may be
//! signed is read through a concatenation of itself. Bits of a named vector
//! are spelled with its declared labels (§7.4.1), and constant operands become
//! unsigned literals of the selected bits. An x or z index reads x (§11.5.1).
//! Everything else is left alone: a bound that is not constant or is out of
//! range (an out-of-range bit reads x as before), a string concatenation
//! (§6.16), an operand whose width is not known before the run, and any
//! operand or bound that calls a function, whose calls the rewrite would
//! drop. So is a select that names a signal the assignment's scope also
//! qualifies: compiled code looks a bare name up in that scope first and the
//! interpreter reads it as written, and the rewrite must read the same
//! signal as whichever of them evaluates it.

use super::event_bits::{
    int_literal, label_to_phys, phys_to_label, select_label_span, vector_decl_dim,
};
use super::packed_mem::is_packed_id;
use super::*;

/// More operands than this (after replications) are left alone.
const MAX_PIECES: usize = 4096;

/// An x-index select wider than this is left alone.
const MAX_X_BITS: u32 = 1 << 16;

/// A constant select bound: its value, or x or z in it.
enum Bound {
    Known(i64),
    Unknown,
}

/// One operand of a concatenation, with what a select may take of it.
#[derive(Clone)]
enum Piece<'a> {
    /// A plain vector `base`, whole (`expr` is `base`) or a constant part of
    /// it (`expr` is `base[7:4]`), whose LSB is physical bit `lsb` of `base`.
    /// `wrap`: whole, it may be signed.
    Bits {
        expr: &'a Expression,
        base: &'a Expression,
        dim: (i64, i64),
        lsb: i64,
        width: i64,
        wrap: bool,
    },
    /// A literal or a parameter.
    Const(Value),
    /// Anything else of known width, taken whole or not at all. `wrap`: it
    /// may be signed.
    Whole {
        expr: &'a Expression,
        width: i64,
        wrap: bool,
    },
}

impl Piece<'_> {
    fn width(&self) -> i64 {
        match self {
            Piece::Bits { width, .. } | Piece::Whole { width, .. } => *width,
            Piece::Const(v) => i64::from(v.width),
        }
    }
}

fn unparen(mut e: &Expression) -> &Expression {
    while let ExprKind::Paren(inner) = &e.kind {
        e = inner;
    }
    e
}

/// Is `e` made only of names, literals, operators and selects (no call, no
/// assignment)?
fn plain_operand(e: &Expression) -> bool {
    match &e.kind {
        ExprKind::Number(_) | ExprKind::Ident(_) => true,
        ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => plain_operand(x),
        ExprKind::Binary { left, right, .. }
        | ExprKind::Index {
            expr: left,
            index: right,
        } => plain_operand(left) && plain_operand(right),
        ExprKind::Conditional {
            condition,
            then_expr,
            else_expr,
        } => plain_operand(condition) && plain_operand(then_expr) && plain_operand(else_expr),
        ExprKind::RangeSelect(rs) => {
            plain_operand(&rs.expr) && plain_operand(&rs.left) && plain_operand(&rs.right)
        }
        ExprKind::MemberAccess(m) => plain_operand(&m.expr),
        ExprKind::Concatenation(parts) => parts.iter().all(plain_operand),
        ExprKind::Replication(rep) => {
            plain_operand(&rep.count) && rep.exprs.iter().all(plain_operand)
        }
        _ => false,
    }
}

/// `base[label]` or `base[l:r]` for physical bits `hi..=lo` of `base`, a
/// vector declared with range `dim`.
fn select_bits(
    base: &Expression,
    dim: (i64, i64),
    hi: i64,
    lo: i64,
    span: crate::ast::Span,
) -> Expression {
    if hi == lo {
        return Expression::new(
            ExprKind::Index {
                expr: Box::new(base.clone()),
                index: Box::new(int_literal(phys_to_label(dim, lo), span)),
            },
            span,
        );
    }
    Expression::new(
        ExprKind::RangeSelect(Box::new(RangeSelectData {
            expr: Box::new(base.clone()),
            kind: RangeKind::Constant,
            left: Box::new(int_literal(phys_to_label(dim, hi), span)),
            right: Box::new(int_literal(phys_to_label(dim, lo), span)),
        })),
        span,
    )
}

/// An unsigned sized literal of `v`'s bits, x and z included.
fn bits_literal(v: &Value, span: crate::ast::Span) -> Expression {
    Expression::new(
        ExprKind::Number(Box::new(NumberLiteral::Integer {
            size: Some(v.width),
            signed: false,
            base: NumberBase::Binary,
            value: v.to_bin(),
            cached_val: crate::ast::cache::LiteralCache::new(None),
        })),
        span,
    )
}

impl Simulator {
    /// Spell each constant select of a concatenation in `e` as the operand
    /// bits it names (see the module docs).
    pub(super) fn fold_concat_selects(&mut self, e: &mut Expression, scope: Option<&str>) -> bool {
        let mut changed = false;
        match &mut e.kind {
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => {
                changed |= self.fold_concat_selects(x, scope);
            }
            ExprKind::Binary { left, right, .. }
            | ExprKind::Index {
                expr: left,
                index: right,
            } => {
                changed |= self.fold_concat_selects(left, scope);
                changed |= self.fold_concat_selects(right, scope);
            }
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => {
                changed |= self.fold_concat_selects(condition, scope);
                changed |= self.fold_concat_selects(then_expr, scope);
                changed |= self.fold_concat_selects(else_expr, scope);
            }
            ExprKind::RangeSelect(rs) => {
                changed |= self.fold_concat_selects(&mut rs.expr, scope);
                changed |= self.fold_concat_selects(&mut rs.left, scope);
                changed |= self.fold_concat_selects(&mut rs.right, scope);
            }
            ExprKind::Concatenation(parts) => {
                for p in parts.iter_mut() {
                    changed |= self.fold_concat_selects(p, scope);
                }
            }
            ExprKind::Replication(rep) => {
                for p in rep.exprs.iter_mut() {
                    changed |= self.fold_concat_selects(p, scope);
                }
            }
            _ => return false,
        }
        let base = match &e.kind {
            ExprKind::Index { expr, .. } => unparen(expr),
            ExprKind::RangeSelect(rs) => unparen(&rs.expr),
            _ => return changed,
        };
        if matches!(
            base.kind,
            ExprKind::Concatenation(_) | ExprKind::Replication(_)
        ) && self.scope_stable(e, scope)
            && let Some(folded) = self.concat_select_parts(e)
        {
            *e = folded;
            return true;
        }
        changed
    }

    /// Whether each name in `e` reads one signal for every kind of entry:
    /// none of them is also declared in `scope`. A root-marked name is
    /// absolute (§23.3.3).
    fn scope_stable(&self, e: &Expression, scope: Option<&str>) -> bool {
        let Some(scope) = scope else {
            return true;
        };
        match &e.kind {
            ExprKind::Number(_) => true,
            ExprKind::Ident(h) => {
                if h.root.is_some() {
                    return true;
                }
                let q = format!(
                    "{scope}.{}",
                    Self::resolve_hier_name_static(h, &self.module)
                );
                let q = q.as_str();
                let m = &self.module;
                !(self.signal_name_to_id.contains_key(q)
                    || self.array_first_id.contains_key(q)
                    || self.array_nd_first_id.contains_key(q)
                    || m.parameters.contains_key(q)
                    || m.arrays.contains_key(q)
                    || m.arrays_2d.contains_key(q)
                    || m.arrays_nd.contains_key(q)
                    || m.associative_arrays.contains_key(q)
                    || m.dynamic_arrays.contains(q)
                    || m.queue_vars.contains(q)
                    || m.string_signals.contains(q)
                    || m.events.contains(q))
            }
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => {
                self.scope_stable(x, Some(scope))
            }
            ExprKind::Binary { left, right, .. }
            | ExprKind::Index {
                expr: left,
                index: right,
            } => self.scope_stable(left, Some(scope)) && self.scope_stable(right, Some(scope)),
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => {
                self.scope_stable(condition, Some(scope))
                    && self.scope_stable(then_expr, Some(scope))
                    && self.scope_stable(else_expr, Some(scope))
            }
            ExprKind::RangeSelect(rs) => {
                self.scope_stable(&rs.expr, Some(scope))
                    && self.scope_stable(&rs.left, Some(scope))
                    && self.scope_stable(&rs.right, Some(scope))
            }
            ExprKind::MemberAccess(m) => self.scope_stable(&m.expr, Some(scope)),
            ExprKind::Concatenation(parts) => {
                parts.iter().all(|p| self.scope_stable(p, Some(scope)))
            }
            ExprKind::Replication(rep) => {
                self.scope_stable(&rep.count, Some(scope))
                    && rep.exprs.iter().all(|p| self.scope_stable(p, Some(scope)))
            }
            _ => false,
        }
    }

    /// `e`, a select of a concatenation, spelled as the bits it names.
    fn concat_select_parts(&mut self, e: &Expression) -> Option<Expression> {
        let (base, hi, lo) = match &e.kind {
            ExprKind::Index { expr, index } => match self.select_bound(index)? {
                Bound::Known(i) => (unparen(expr), i, i),
                Bound::Unknown => return self.unknown_select(unparen(expr), 1, e.span),
            },
            ExprKind::RangeSelect(rs) => {
                let base = unparen(&rs.expr);
                let (l, r) = match (self.select_bound(&rs.left)?, self.select_bound(&rs.right)?) {
                    (Bound::Known(l), Bound::Known(r)) => (l, r),
                    (Bound::Unknown, Bound::Known(w))
                        if rs.kind != RangeKind::Constant && w > 0 =>
                    {
                        return self.unknown_select(base, w, e.span);
                    }
                    _ => return None,
                };
                // As the evaluator reads them: `[l:r]` covers min..max, and an
                // indexed select runs up (`+:`) or down (`-:`) from `l`.
                let (hi, lo) = match rs.kind {
                    RangeKind::Constant => (l.max(r), l.min(r)),
                    RangeKind::IndexedUp if r > 0 => (l.checked_add(r - 1)?, l),
                    RangeKind::IndexedDown if r > 0 => (l, l.checked_sub(r - 1)?),
                    _ => return None,
                };
                (base, hi, lo)
            }
            _ => return None,
        };
        if !self.foldable_concat(base) {
            return None;
        }
        let saved_hint = self.name_resolve_hint.replace(None);
        let mut pieces = Vec::new();
        let flat = self.concat_pieces(base, &mut pieces);
        self.name_resolve_hint.replace(saved_hint);
        flat?;
        let total: i64 = pieces.iter().map(Piece::width).sum();
        if lo < 0 || hi >= total {
            return None;
        }
        let span = e.span;
        let mut out: Vec<Expression> = Vec::new();
        let mut wrap_one = false;
        let mut lits: Option<Value> = None;
        let mut above = total;
        for p in &pieces {
            let (p_hi, p_lo) = (above - 1, above - p.width());
            above = p_lo;
            if p_lo > hi || p_hi < lo {
                continue;
            }
            // The covered bits, counted from the piece's LSB.
            let (a, b) = (hi.min(p_hi) - p_lo, lo.max(p_lo) - p_lo);
            let whole = b == 0 && a == p.width() - 1;
            if let Piece::Const(v) = p {
                let bits = v.range_select(a as usize, b as usize);
                lits = Some(match lits.take() {
                    Some(high) => Value::concat_refs([&high, &bits].into_iter()),
                    None => bits,
                });
                continue;
            }
            if let Some(v) = lits.take() {
                out.push(bits_literal(&v, span));
            }
            let (x, wrap) = match p {
                Piece::Bits { expr, wrap, .. } | Piece::Whole { expr, wrap, .. } if whole => {
                    ((*expr).clone(), *wrap)
                }
                Piece::Bits { base, dim, lsb, .. } => {
                    (select_bits(base, *dim, lsb + a, lsb + b, span), false)
                }
                _ => return None,
            };
            wrap_one = wrap;
            out.push(x);
        }
        if let Some(v) = lits.take() {
            out.push(bits_literal(&v, span));
        }
        Some(match out.len() {
            1 if !wrap_one => out.pop()?,
            _ => Expression::new(ExprKind::Concatenation(out), span),
        })
    }

    /// Is `base` a concatenation or replication the rewrite may take apart:
    /// no call, and not a string concatenation (§6.16)?
    fn foldable_concat(&mut self, base: &Expression) -> bool {
        matches!(
            base.kind,
            ExprKind::Concatenation(_) | ExprKind::Replication(_)
        ) && plain_operand(base)
            && !self.operand_has_string_type(base)
    }

    /// §11.5.1: a select of `base` whose index is x or z reads x, `width`
    /// bits of it (one for a bit-select, the width of an indexed part-select).
    fn unknown_select(
        &mut self,
        base: &Expression,
        width: i64,
        span: crate::ast::Span,
    ) -> Option<Expression> {
        let width = u32::try_from(width).ok().filter(|&w| w <= MAX_X_BITS)?;
        self.foldable_concat(base)
            .then(|| bits_literal(&Value::new(width), span))
    }

    /// A constant select bound or replication count: literals and
    /// parameters under operators. None when it names anything else.
    fn select_bound(&self, e: &Expression) -> Option<Bound> {
        if !self.const_operand(e) {
            return None;
        }
        let v = super::elaborate::eval_const_expr_val_env(e, &self.module.parameters);
        if v.is_real {
            return None;
        }
        if v.has_xz() {
            return Some(Bound::Unknown);
        }
        v.to_index().map(Bound::Known)
    }

    /// `select_bound` when it is a known value.
    fn select_const(&self, e: &Expression) -> Option<i64> {
        match self.select_bound(e)? {
            Bound::Known(v) => Some(v),
            Bound::Unknown => None,
        }
    }

    /// Is `e` built from integer literals and parameters alone?
    fn const_operand(&self, e: &Expression) -> bool {
        match &e.kind {
            ExprKind::Number(n) => matches!(&**n, NumberLiteral::Integer { .. }),
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => self.const_operand(x),
            ExprKind::Binary { left, right, .. } => {
                self.const_operand(left) && self.const_operand(right)
            }
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => {
                self.const_operand(condition)
                    && self.const_operand(then_expr)
                    && self.const_operand(else_expr)
            }
            ExprKind::Ident(h) => {
                h.root.is_none()
                    && self.concat_signal(e).is_none()
                    && self.concat_parameter(e).is_some()
            }
            _ => false,
        }
    }

    /// The operands of the concatenation or replication `e`, MSB first.
    fn concat_pieces<'a>(&mut self, e: &'a Expression, out: &mut Vec<Piece<'a>>) -> Option<()> {
        let e = unparen(e);
        match &e.kind {
            ExprKind::Concatenation(parts) => {
                for p in parts {
                    self.concat_pieces(p, out)?;
                }
            }
            ExprKind::Replication(rep) => {
                // §11.4.12.1: copies of the concatenated operands.
                let n = usize::try_from(self.select_const(&rep.count)?).ok()?;
                if n == 0 {
                    return None;
                }
                let start = out.len();
                for p in &rep.exprs {
                    self.concat_pieces(p, out)?;
                }
                let one = out.len() - start;
                if start + one.checked_mul(n)? > MAX_PIECES {
                    return None;
                }
                for _ in 1..n {
                    out.extend_from_within(start..start + one);
                }
            }
            _ => out.push(self.concat_piece(e)?),
        }
        (out.len() <= MAX_PIECES).then_some(())
    }

    /// One operand that is not itself a concatenation or replication.
    fn concat_piece<'a>(&mut self, e: &'a Expression) -> Option<Piece<'a>> {
        match &e.kind {
            ExprKind::Number(n) => {
                let NumberLiteral::Integer { size: Some(_), .. } = &**n else {
                    return None;
                };
                let v = super::elaborate::eval_const_expr_val_env(e, &self.module.parameters);
                (!v.is_real && !v.is_fill && v.width > 0).then_some(Piece::Const(v))
            }
            ExprKind::Ident(_) => {
                if let Some((name, id)) = self.concat_signal(e) {
                    let width = *self.signal_widths.get(id)?;
                    if width == 0 || self.signal_real.get(id).is_none_or(|&r| r) {
                        return None;
                    }
                    let signed = self.signal_signed.get(id).is_none_or(|&s| s)
                        || self.signed_signals.contains(name.as_str());
                    if let Some(dim) = vector_decl_dim(&self.module, &name, width) {
                        return Some(Piece::Bits {
                            expr: e,
                            base: e,
                            dim,
                            lsb: 0,
                            width: i64::from(width),
                            wrap: signed,
                        });
                    }
                    // A packed array or struct: whole only.
                    let m = &self.module;
                    let name = name.as_str();
                    if m.arrays.contains_key(name)
                        || m.arrays_2d.contains_key(name)
                        || m.arrays_nd.contains_key(name)
                        || m.associative_arrays.contains_key(name)
                        || m.dynamic_arrays.contains(name)
                        || m.queue_vars.contains(name)
                        || m.string_signals.contains(name)
                        || m.events.contains(name)
                    {
                        return None;
                    }
                    return Some(Piece::Whole {
                        expr: e,
                        width: i64::from(width),
                        wrap: true,
                    });
                }
                let v = self.concat_parameter(e)?;
                (!v.is_real && !v.is_fill && v.width > 0).then(|| Piece::Const(v.clone()))
            }
            ExprKind::Index { expr: base, index } => {
                if !plain_operand(index) {
                    return None;
                }
                if self.concat_vector(base).is_some() {
                    return Some(Piece::Whole {
                        expr: e,
                        width: 1,
                        wrap: false,
                    });
                }
                self.whole_piece(e)
            }
            ExprKind::RangeSelect(rs) => {
                let (dim, vec_width) = self.concat_vector(&rs.expr)?;
                if !plain_operand(&rs.left) || !plain_operand(&rs.right) {
                    return None;
                }
                match (self.select_const(&rs.left), self.select_const(&rs.right)) {
                    (Some(l), Some(r)) => {
                        let (lo, hi) = select_label_span(dim, rs.kind, l, r)?;
                        let lsb = label_to_phys(dim, if dim.0 >= dim.1 { lo } else { hi });
                        let width = hi - lo + 1;
                        if lsb < 0 || lsb + width > i64::from(vec_width) {
                            return None;
                        }
                        Some(Piece::Bits {
                            expr: e,
                            base: &rs.expr,
                            dim,
                            lsb,
                            width,
                            wrap: false,
                        })
                    }
                    (None, Some(w)) if rs.kind != RangeKind::Constant && w > 0 => {
                        Some(Piece::Whole {
                            expr: e,
                            width: w,
                            wrap: false,
                        })
                    }
                    _ => None,
                }
            }
            ExprKind::MemberAccess(_) => self.whole_piece(e),
            _ => None,
        }
    }

    /// The flat name and id of the signal the name `e` reads: spelled as it
    /// is or, absolute, without the top module's name. None for a select or
    /// a signal of the packed-array store.
    fn concat_signal(&self, e: &Expression) -> Option<(String, usize)> {
        let ExprKind::Ident(h) = &e.kind else {
            return None;
        };
        if h.path.last().is_some_and(|s| !s.selects.is_empty()) {
            return None;
        }
        let raw = Self::resolve_hier_name_static(h, &self.module);
        let (name, id) = match self.signal_name_to_id.get(raw.as_str()) {
            Some(&id) => (raw, id),
            None => {
                let top = format!("{}.", self.module.name);
                let leaf = raw.strip_prefix(top.as_str())?;
                (leaf.to_string(), *self.signal_name_to_id.get(leaf)?)
            }
        };
        (!is_packed_id(id)).then_some((name, id))
    }

    /// The value of the parameter the name `e` reads.
    fn concat_parameter(&self, e: &Expression) -> Option<&Value> {
        let ExprKind::Ident(h) = &e.kind else {
            return None;
        };
        if h.path.iter().any(|s| !s.selects.is_empty()) {
            return None;
        }
        let name = Self::resolve_hier_name_static(h, &self.module);
        self.module.parameters.get(name.as_str())
    }

    /// The declared range and width of `e` when it names a plain 1-D packed
    /// vector (see `vector_decl_dim`).
    fn concat_vector(&self, e: &Expression) -> Option<((i64, i64), u32)> {
        let (name, id) = self.concat_signal(e)?;
        let width = *self.signal_widths.get(id)?;
        if self.signal_real.get(id).is_none_or(|&r| r) {
            return None;
        }
        Some((vector_decl_dim(&self.module, &name, width)?, width))
    }

    /// An element or member read, taken whole at its declared width.
    fn whole_piece<'a>(&mut self, e: &'a Expression) -> Option<Piece<'a>> {
        if !plain_operand(e) {
            return None;
        }
        let width = self.lrm_self_width(e)?;
        (width > 0).then_some(Piece::Whole {
            expr: e,
            width: i64::from(width),
            wrap: true,
        })
    }
}
