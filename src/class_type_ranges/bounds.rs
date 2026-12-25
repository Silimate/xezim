//! §11.6, §11.8: the constants in a bound of a packed range, with the width and
//! sign that each has where it stands.

use super::{each_range, each_range_mut, type_names, written_name};
use xezim_core::Value;
use xezim_core::ast::expr::{BinaryOp, ExprKind, Expression, NumberBase, NumberLiteral, UnaryOp};
use xezim_core::ast::types::{DataType, IntegerAtomType, Signing};
use xezim_core::elaborate::{
    TypeEnv, eval_const_expr_val_env, expression_signedness, for_each_sub_expr,
    for_each_sub_expr_mut,
};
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
/// where `Q + 3'd2` isn't cut and `4'sd13` isn't negative. `sign_of` has the
/// signs of the names that stay.
pub(crate) fn settle(e: &mut Expression, sign_of: SignOf<'_>) {
    match own_value(e).and_then(|v| v.to_i64()) {
        Some(n) => e.kind = number(n),
        None => settle_in_context(&mut [e], sign_of),
    }
}

/// Whether a name of the class, or of the design where the class is, is signed.
/// None when there is no such name.
pub(crate) type SignOf<'a> = &'a dyn Fn(Named<'_>) -> Option<bool>;

/// A name in a bound, by what it stands for.
#[derive(Clone, Copy)]
pub(crate) enum Named<'a> {
    /// A parameter or the result of a function.
    Value(&'a str),
    Type(&'a str),
}

/// §11.8.1: the signs of the operands of the operators in a bound.
struct Signs<'a>(SignOf<'a>);

impl TypeEnv for Signs<'_> {
    fn leaf_signedness(&mut self, e: &Expression) -> Option<bool> {
        match &e.kind {
            ExprKind::Number(n) => match &**n {
                NumberLiteral::Integer { signed, .. } => Some(*signed),
                NumberLiteral::UnbasedUnsized(_) => Some(false),
                _ => None,
            },
            // A bit of a parameter.
            ExprKind::Index { .. } | ExprKind::Inside(_) => Some(false),
            ExprKind::Call(call) => self.0(Named::Value(&written_name(&call.func)?)),
            ExprKind::SystemCall(call) => match call.name.as_str() {
                "$onehot" | "$onehot0" | "$isunknown" => Some(false),
                // §6.24.1: a cast to a size keeps the sign.
                "$__xz_size_cast" => expression_signedness(call.args.get(1)?, self),
                "$__xz_type_cast" | "$__xz_named_cast" => match &call.args.first()?.kind {
                    ExprKind::TypeLiteral(dt) => match &**dt {
                        DataType::IntegerVector { signing, .. } => {
                            Some(*signing == Some(Signing::Signed))
                        }
                        DataType::IntegerAtom { kind, signing, .. } => Some(match signing {
                            Some(signing) => *signing == Signing::Signed,
                            None => *kind != IntegerAtomType::Time,
                        }),
                        _ => None,
                    },
                    _ => self.0(Named::Type(&written_name(&call.args[0])?))
                        .or_else(|| expression_signedness(call.args.get(1)?, self)),
                },
                _ => Some(true),
            },
            _ => self.0(Named::Value(&written_name(e)?)),
        }
    }
}

/// `settle` for `operands` that have the width of a wider expression.
fn settle_in_context(operands: &mut [&mut Expression], sign_of: SignOf<'_>) {
    // §11.8.2: one unsigned operand makes the expression unsigned.
    let is_signed =
        (operands.iter()).all(|e| expression_signedness(e, &mut Signs(sign_of)) != Some(false));
    for e in operands {
        each_operand(e, &mut |e, place| match (place, own_value(e)) {
            (Place::InContext, Some(mut v)) => {
                // A run would read a negative number of 32 bits as 2 ** 32 more.
                v.is_signed &= is_signed || v.width >= 32;
                e.kind = number(v.to_i64().unwrap_or(0));
            }
            (Place::InContext, None) => settle_operands(e, sign_of),
            // §11.4.10: the number of bits to shift by is unsigned.
            (Place::ShiftAmount, Some(mut v)) => {
                v.is_signed = false;
                e.kind = number(v.to_i64().unwrap_or(0));
            }
            _ => settle(e, sign_of),
        });
    }
}

/// Where an operand is (table 11-21).
#[derive(Clone, Copy)]
enum Place {
    /// It takes its width and its sign from what the expression is in.
    InContext,
    ShiftAmount,
    /// Another place that no other operand sizes.
    Alone,
}

/// Call `f` with the operands of the operators in `e` that take their width from
/// what `e` is in, and with the others beside them. `e` is the only one when it
/// is no such operator.
fn each_operand(e: &mut Expression, f: &mut dyn FnMut(&mut Expression, Place)) {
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
            op: op @ (Power | ShiftLeft | ShiftRight | ArithShiftLeft | ArithShiftRight),
            left,
            right,
        } => {
            each_operand(left, f);
            let is_power = matches!(op, Power);
            f(right, if is_power { Place::Alone } else { Place::ShiftAmount });
        }
        ExprKind::Conditional {
            condition,
            then_expr,
            else_expr,
        } => {
            f(condition, Place::Alone);
            each_operand(then_expr, f);
            each_operand(else_expr, f);
        }
        _ => f(e, Place::InContext),
    }
}

/// `settle` for what is in `e`, which has a name and a width of its own.
fn settle_operands(e: &mut Expression, sign_of: SignOf<'_>) {
    use BinaryOp::*;
    let settle = |e: &mut Expression| settle(e, sign_of);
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
            settle_in_context(&mut [left, right], sign_of);
        }
        ExprKind::Unary { operand, .. } => settle(operand),
        ExprKind::Inside(d) => {
            settle_in_context(&mut [&mut d.expr], sign_of);
            for range in &mut d.ranges {
                match &mut range.kind {
                    ExprKind::Range(low, high) => settle_in_context(&mut [low, high], sign_of),
                    _ => settle_in_context(&mut [range], sign_of),
                }
            }
        }
        ExprKind::Concatenation(parts) => {
            parts.iter_mut().for_each(|e| settle_bits(e, sign_of));
        }
        ExprKind::Replication(d) => {
            settle(&mut d.count);
            d.exprs.iter_mut().for_each(|e| settle_bits(e, sign_of));
        }
        ExprKind::Call(call) => {
            for arg in &mut call.args {
                settle_in_context(&mut [arg], sign_of);
            }
        }
        ExprKind::SystemCall(call) if BIT_FUNCTIONS.contains(&call.name.as_str()) => {
            for e in &mut call.args {
                match own_value(e) {
                    Some(v) => e.kind = literal(&v),
                    None => settle(e),
                }
            }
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
fn settle_bits(e: &mut Expression, sign_of: SignOf<'_>) {
    match own_value(e) {
        Some(mut v) => {
            v.is_signed = false;
            e.kind = literal(&v);
        }
        None => settle_operands(e, sign_of),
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
