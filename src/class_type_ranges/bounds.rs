//! §11.6, §11.8: the constants in a bound of a packed range, with the width and
//! sign that each has where it stands.

use super::{each_range, each_range_mut, plain_name, type_names};
use xezim_core::Value;
use xezim_core::ast::expr::{BinaryOp, ExprKind, Expression, NumberBase, NumberLiteral, UnaryOp};
use xezim_core::elaborate::{eval_const_expr_val_env, for_each_sub_expr, for_each_sub_expr_mut};
use xezim_core::hasher::HashMap;

/// The value of the integer `n`.
pub(crate) fn integer(n: i64) -> Value {
    let width = if i32::try_from(n).is_ok() { 32 } else { 64 };
    let mut v = Value::from_u64(n as u64, width);
    v.is_signed = true;
    v
}

/// The literal for `v`.
pub(super) fn literal(v: &Value) -> ExprKind {
    if v.is_real {
        return ExprKind::Number(Box::new(NumberLiteral::Real(v.to_f64())));
    }
    match v.to_i64() {
        Some(n) if v.is_signed && v.width == 32 && !v.has_xz() => number(n),
        _ => ExprKind::Number(Box::new(NumberLiteral::Integer {
            size: Some(v.width),
            signed: v.is_signed,
            base: NumberBase::Binary,
            value: v.to_bin(),
            cached_val: Default::default(),
        })),
    }
}

/// The literal `n` without a size.
fn number(n: i64) -> ExprKind {
    ExprKind::Number(Box::new(NumberLiteral::Integer {
        size: None,
        signed: true,
        base: NumberBase::Decimal,
        value: n.to_string(),
        cached_val: Default::default(),
    }))
}

/// Write the parts of the bound `e` that have no name in them as their values,
/// each at the width that §11.6.1 gives it: a run evaluates a bound at 64 bits,
/// where `Q + 3'd2` isn't cut and `4'sd13` isn't negative. `is_unsigned` tells
/// whether a parameter of the class, whose name stays, is unsigned.
pub(crate) fn settle(e: &mut Expression, is_unsigned: &dyn Fn(&str) -> bool) {
    match own_value(e).and_then(|v| v.to_i64()) {
        Some(n) => e.kind = number(n),
        None => settle_in_context(&mut [e], is_unsigned),
    }
}

/// `settle` for `operands` that have the width of a wider expression.
fn settle_in_context(operands: &mut [&mut Expression], is_unsigned: &dyn Fn(&str) -> bool) {
    let mut is_signed = true;
    for e in operands.iter_mut() {
        each_operand(e, &mut |e, in_context| {
            is_signed &= !in_context
                || match own_value(e) {
                    Some(v) => v.is_signed,
                    None => !plain_name(e).is_some_and(is_unsigned),
                };
        });
    }
    for e in operands {
        each_operand(e, &mut |e, in_context| match own_value(e) {
            _ if !in_context => settle(e, is_unsigned),
            Some(mut v) => {
                // §11.8.2: one unsigned operand makes the expression unsigned.
                v.is_signed &= is_signed || v.width >= 32;
                e.kind = number(v.to_i64().unwrap_or(0));
            }
            None => settle_operands(e, is_unsigned),
        });
    }
}

/// Table 11-21: call `f` with the operands of the operators in `e`, and whether
/// an operand takes its width from what `e` is in. `e` is the only one when it
/// is no such operator.
fn each_operand(e: &mut Expression, f: &mut dyn FnMut(&mut Expression, bool)) {
    use BinaryOp::*;
    match &mut e.kind {
        ExprKind::Paren(inner) => each_operand(inner, f),
        ExprKind::Unary {
            op: UnaryOp::Plus | UnaryOp::Minus | UnaryOp::BitNot,
            operand,
        } => each_operand(operand, f),
        ExprKind::Binary {
            op: Add | Sub | Mul | Div | Mod | BitAnd | BitOr | BitXor | BitXnor,
            left,
            right,
        } => {
            each_operand(left, f);
            each_operand(right, f);
        }
        ExprKind::Binary {
            op: Power | ShiftLeft | ShiftRight | ArithShiftLeft | ArithShiftRight,
            left,
            right,
        } => {
            each_operand(left, f);
            f(right, false);
        }
        ExprKind::Conditional {
            condition,
            then_expr,
            else_expr,
        } => {
            f(condition, false);
            each_operand(then_expr, f);
            each_operand(else_expr, f);
        }
        _ => f(e, true),
    }
}

/// `settle` for what is in `e`, which has a name and a width of its own.
fn settle_operands(e: &mut Expression, is_unsigned: &dyn Fn(&str) -> bool) {
    use BinaryOp::*;
    let settle = |e: &mut Expression| settle(e, is_unsigned);
    match &mut e.kind {
        ExprKind::Binary {
            op: LogAnd | LogOr | LogImplies | LogEquiv,
            left,
            right,
        } => {
            settle(left);
            settle(right);
        }
        ExprKind::Binary { left, right, .. } => {
            settle_in_context(&mut [left, right], is_unsigned);
        }
        ExprKind::Unary { operand, .. } => settle(operand),
        ExprKind::Inside(d) => {
            settle_in_context(&mut [&mut d.expr], is_unsigned);
            for range in &mut d.ranges {
                match &mut range.kind {
                    ExprKind::Range(low, high) => settle_in_context(&mut [low, high], is_unsigned),
                    _ => settle_in_context(&mut [range], is_unsigned),
                }
            }
        }
        ExprKind::Concatenation(parts) => {
            parts.iter_mut().for_each(|e| settle_bits(e, is_unsigned));
        }
        ExprKind::Replication(d) => {
            settle(&mut d.count);
            d.exprs.iter_mut().for_each(|e| settle_bits(e, is_unsigned));
        }
        ExprKind::Call(call) => {
            for arg in &mut call.args {
                settle_in_context(&mut [arg], is_unsigned);
            }
        }
        ExprKind::SystemCall(call) if BIT_FUNCTIONS.contains(&call.name.as_str()) => {
            call.args.iter_mut().for_each(settle);
        }
        // A run evaluates the operands of the others at their own widths.
        ExprKind::SystemCall(_) | ExprKind::TypeLiteral(_) => {
            for_each_sub_expr_mut(e, &mut |e| {
                if let ExprKind::TypeLiteral(dt) = &mut e.kind {
                    each_range_mut(dt, &mut |left, right| {
                        settle(left);
                        settle(right);
                    });
                }
            });
        }
        _ => {}
    }
}

/// `settle` for an operand of a concatenation.
fn settle_bits(e: &mut Expression, is_unsigned: &dyn Fn(&str) -> bool) {
    match own_value(e) {
        Some(mut v) => {
            v.is_signed = false;
            e.kind = literal(&v);
        }
        None => settle_operands(e, is_unsigned),
    }
}

/// The value of `e` with its own width. None when it isn't known or has x or z.
pub(super) fn own_value(e: &Expression) -> Option<Value> {
    let mut is_known = true;
    for_each_sub_expr(e, &mut |e| {
        is_known &= match &e.kind {
            ExprKind::Number(_)
            | ExprKind::StringLiteral(_)
            | ExprKind::Paren(_)
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Conditional { .. }
            | ExprKind::Concatenation(_)
            | ExprKind::Replication(_)
            | ExprKind::Index { .. }
            | ExprKind::RangeSelect(_)
            | ExprKind::Inside(_)
            | ExprKind::Range(..) => true,
            ExprKind::TypeLiteral(dt) => {
                let mut is_plain = !type_names(dt, &|_| true);
                let is_number = |e: &Expression| matches!(e.kind, ExprKind::Number(_));
                each_range(dt, &mut |l, r| is_plain &= is_number(l) && is_number(r));
                is_plain
            }
            ExprKind::SystemCall(call) => {
                let name = call.name.as_str();
                VALUE_FUNCTIONS.contains(&name) || BIT_FUNCTIONS.contains(&name)
            }
            _ => false,
        }
    });
    let no_names = HashMap::<String, Value>::default();
    let v = is_known.then(|| eval_const_expr_val_env(e, &no_names))?;
    (!v.has_xz() && !v.is_real && !v.is_fill && v.width > 0).then_some(v)
}

/// The other functions and casts that have a value without the names of the
/// design.
const VALUE_FUNCTIONS: [&str; 6] = [
    "$__xz_size_cast",
    "$__xz_type_cast",
    "$clog2",
    "$rtoi",
    "$signed",
    "$unsigned",
];

/// §20.9: the functions that look at the bits of an operand.
const BIT_FUNCTIONS: [&str; 4] = ["$countbits", "$countones", "$onehot", "$onehot0"];
