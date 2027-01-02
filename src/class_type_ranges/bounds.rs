//! §11.6, §11.8: the constants in a bound of a packed range, with the width and
//! sign that each has where it stands.

use super::{TYPE_QUERIES, each_range, each_range_mut, type_names, written_name};
use xezim_core::Value;
use xezim_core::ast::expr::{
    BinaryOp, ExprKind, Expression, NumberBase, NumberLiteral, SystemCallData, UnaryOp,
};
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

/// `settle` for the bound `e`. That of a class argument (`is_arg`) is evaluated at the
/// widths and signs that its operands have, so they stay. False when a run would read
/// only 64 bits of a parameter in it.
pub(crate) fn settle_bound(e: &mut Expression, is_arg: bool, sign_of: SignOf<'_>) -> bool {
    fold_parts(e);
    if !is_arg {
        settle(e, sign_of);
        return true;
    }
    fold_sized(e);
    let mut is_whole = true;
    for_each_sub_expr(e, &mut |e| {
        let name = written_name(e);
        is_whole &= !name.is_some_and(|name| sign_of(Named::Wide(&name)) == Some(true));
    });
    is_whole
}

/// Write each constant part of `e` that nothing around it sizes (table 11-21) as its
/// value, with its own width and sign: a cast, a comparison, a concatenation, the amount
/// of a shift. A string stays one for the function that it is an argument of.
fn fold_sized(e: &mut Expression) {
    use ExprKind::{Number, Range, StringLiteral, TypeLiteral};
    for_each_sub_expr_mut(e, &mut |e| {
        let whole = std::ptr::from_ref(e);
        each_operand(e, &mut |e, place| {
            let mut has_text = false;
            for_each_sub_expr(e, &mut |e| has_text |= matches!(e.kind, StringLiteral(_)));
            let is_sized = !matches!(place, Place::InContext) || std::ptr::eq(whole, e);
            if is_sized
                && !matches!(e.kind, Number(_) | Range(..) | TypeLiteral(_))
                && (!has_text || is_comparison(e))
                && let Some(v) = own_value(e)
            {
                e.kind = literal(&v);
            }
        });
    });
}

/// Write each select and each order of numbers in `e` as its value: a run can't tell
/// what a number stood for, see `selects_number` and `Text::Number`.
pub(crate) fn fold_parts(e: &mut Expression) {
    for_each_sub_expr_mut(e, &mut |e| {
        if (is_part(e) || is_order(e))
            && let Some(v) = own_value(e)
        {
            e.kind = literal(&v);
        }
    });
}

/// Whether `e` is a `<`, `<=`, `>` or `>=`, which orders strings by their first
/// characters.
pub(super) fn is_order(e: &Expression) -> bool {
    use BinaryOp::{Geq, Gt, Leq, Lt};
    matches!(&e.kind, ExprKind::Binary { op, .. } if matches!(op, Lt | Leq | Gt | Geq))
}

/// Write `64'(e)` for an `e` with a string or a constant of more than 64 bits and
/// without a call, which a cast doesn't read. Whether it did.
fn cast_wide(e: &mut Expression, sign_of: SignOf<'_>) -> bool {
    let mut has_call = false;
    for_each_sub_expr(e, &mut |e| has_call |= matches!(e.kind, ExprKind::Call(_)));
    if has_call || !is_wide(e, sign_of) {
        return false;
    }
    let inner = std::mem::replace(&mut e.kind, ExprKind::Empty);
    let args = [number(64), inner].map(|kind| Expression::new(kind, e.span));
    e.kind = system_call("$__xz_size_cast", args.into());
    true
}

/// Whether `e` compares its operands.
fn is_comparison(e: &Expression) -> bool {
    use BinaryOp::*;
    match &e.kind {
        ExprKind::Binary { op, .. } => matches!(
            op,
            Eq | Neq | CaseEq | CaseNeq | WildcardEq | WildcardNeq | Lt | Leq | Gt | Geq
        ),
        ExprKind::Inside(_) => true,
        _ => false,
    }
}

/// `v` for a run. One with a size that needs more than 64 bits has all of them.
fn settled(v: &Value) -> ExprKind {
    match v.to_i64() {
        Some(n) if fits(v) => number(n),
        _ => literal(v),
    }
}

/// Write the parts of the bound `e` that have no name in them as their values,
/// each at the width that §11.6.1 gives it: a run evaluates a bound at 64 bits,
/// where `Q + 3'd2` isn't cut and `4'sd13` isn't negative. `sign_of` has the
/// signs of the names that stay.
pub(crate) fn settle(e: &mut Expression, sign_of: SignOf<'_>) {
    match const_value(e) {
        Some(v) => e.kind = settled(&v),
        None if cast_wide(e, sign_of) => {}
        None => settle_in_context(&mut [e], sign_of),
    }
}

/// What reads the value of an operand of a bound: a name, an element or member
/// of one, a call or a type query.
pub(crate) type ReadOperand<'a> = &'a mut dyn FnMut(&Expression) -> Option<Value>;

/// §11.6.1, §11.8: the value of the bound `e`, whose operands have the values that
/// `read` gives, with their widths and signs. None when one is not known.
pub(crate) fn value_of(mut e: Expression, read: ReadOperand<'_>) -> Option<i64> {
    bound_number(&put_operands(&mut e, read).then(|| const_value(&e))??)
}

/// §6.9.1, §6.24.1: the number that a range reads for a bound with the value `v`. One of at most
/// 32 bits is converted to an `int`: the `W - 1` of an unsigned `W` of 0 is -1. A wider one
/// keeps its value. None when `v` has an x or a z, or doesn't fit in 64 bits.
pub(super) fn bound_number(v: &Value) -> Option<i64> {
    let n = v.to_i64()?;
    Some(if v.width == 32 { (n as i32).into() } else { n })
}

/// Put what `read` gives for the operands of `e` in their places. False when it
/// does not know one.
fn put_operands(e: &mut Expression, read: ReadOperand<'_>) -> bool {
    match &mut e.kind {
        ExprKind::Number(_) | ExprKind::StringLiteral(_) | ExprKind::TypeLiteral(_) => true,
        ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => put_operands(x, read),
        ExprKind::Binary { left, right, .. } | ExprKind::Range(left, right) => {
            put_operands(left, read) && put_operands(right, read)
        }
        ExprKind::Conditional {
            condition,
            then_expr,
            else_expr,
        } => [condition, then_expr, else_expr]
            .into_iter()
            .all(|x| put_operands(x, read)),
        ExprKind::Concatenation(parts) => parts.iter_mut().all(|x| put_operands(x, read)),
        ExprKind::Replication(d) => {
            put_operands(&mut d.count, read) && d.exprs.iter_mut().all(|x| put_operands(x, read))
        }
        ExprKind::Inside(d) => {
            put_operands(&mut d.expr, read) && d.ranges.iter_mut().all(|x| put_operands(x, read))
        }
        ExprKind::SystemCall(call) if has_own_value(&call.name) => {
            call.args.iter_mut().all(|x| put_operands(x, read))
        }
        _ => {
            let mut is_known = !selects_number(e);
            for_each_sub_expr_mut(e, &mut |x| match &mut x.kind {
                // §6.23: `$bits(type(x))` is `$bits(x)`.
                ExprKind::SystemCall(call) if call.name == "$__xz_type_op" => {
                    if let Some(of) = call.args.pop() {
                        *x = of;
                    }
                }
                ExprKind::Unary { .. } | ExprKind::Binary { .. } | ExprKind::Conditional { .. } => {
                    is_known &= put_operands(x, read);
                }
                // A formal of a two-state type has 0 for an argument that is x.
                ExprKind::Call(call) => {
                    for arg in call.args.iter().map(actual).filter(|arg| is_part(arg)) {
                        is_known &= put_operands(&mut arg.clone(), read);
                    }
                }
                _ => {}
            });
            let value = is_known.then(|| read(e)).flatten();
            let Some(v) = value.filter(|v| !v.has_xz()) else {
                return false;
            };
            e.kind = literal(&v);
            true
        }
    }
}

/// Whether `e` has a select, a member or the dimensions of a number. Elaboration
/// puts a number for the name of a constant, also for that of an array or struct:
/// its bits are no elements.
pub(crate) fn selects_number(e: &Expression) -> bool {
    let is_number = |e: &Expression| matches!(e.kind, ExprKind::Number(_));
    let mut found = false;
    for_each_sub_expr(e, &mut |e| {
        found |= match &e.kind {
            ExprKind::Index { expr, .. } => is_number(expr),
            ExprKind::RangeSelect(d) => is_number(&d.expr),
            ExprKind::MemberAccess(d) => is_number(&d.expr),
            ExprKind::SystemCall(call) => {
                call.name != "$bits" && is_query(e) && call.args.first().is_some_and(is_number)
            }
            _ => false,
        };
    });
    found
}

/// Whether `e` is an element or a member of something, or bits of it.
fn is_part(e: &Expression) -> bool {
    use ExprKind::{Index, MemberAccess, RangeSelect};
    matches!(e.kind, Index { .. } | MemberAccess(_) | RangeSelect(_))
}

/// §13.5.4: what the argument `arg` gives, by position or by name.
pub(crate) fn actual(arg: &Expression) -> &Expression {
    match &arg.kind {
        ExprKind::NamedArg(d) => d.expr.as_deref().unwrap_or(arg),
        _ => arg,
    }
}

/// Whether `e` reads the type of its operand, not its value.
pub(crate) fn is_query(e: &Expression) -> bool {
    matches!(&e.kind, ExprKind::SystemCall(call) if TYPE_QUERIES.contains(&call.name.as_str()))
}

/// Whether a name of the class, or of the design where the class is, is signed.
/// None when there is no such name.
pub(crate) type SignOf<'a> = &'a dyn Fn(Named<'_>) -> Option<bool>;

/// A name in a bound, by what it stands for.
#[derive(Clone, Copy)]
pub(crate) enum Named<'a> {
    /// A parameter or the result of a function.
    Value(&'a str),
    /// The result of a function.
    Result(&'a str),
    Type(&'a str),
    /// A parameter: whether it can need more than 64 bits, not its sign.
    Wide(&'a str),
}

/// Whether a constant in `e` can need more than 64 bits.
fn is_wide(e: &Expression, sign_of: SignOf<'_>) -> bool {
    let mut found = false;
    for_each_sub_expr(e, &mut |e| {
        found |= match &e.kind {
            ExprKind::StringLiteral(_) => true,
            ExprKind::Number(_) => own_value(e).is_some_and(|v| !fits(&v)),
            _ => written_name(e).is_some_and(|name| sign_of(Named::Wide(&name)) == Some(true)),
        };
    });
    found
}

/// Whether 64 bits have the value of `v`.
fn fits(v: &Value) -> bool {
    let is_set = |i: usize| v.get_bit_code(i) != 0;
    let top = v.is_signed && v.width > 0 && is_set(v.width as usize - 1);
    v.width <= 64 || (63..v.width as usize).all(|i| is_set(i) == top)
}

/// Whether an operand is a string (§6.16).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Text {
    Is,
    Not,
    /// A string literal of this width, which can also be a vector.
    Literal(u32),
    /// A number of this width which elaboration may have put for the name of a string
    /// constant.
    Number(u32),
    /// A constant or a part of one, whose type the design doesn't have, with the
    /// width of its value if that is known.
    Open(Option<u32>),
}

impl Text {
    /// The width of its value, if that is known.
    fn width(self) -> Option<u32> {
        match self {
            Text::Is | Text::Not => None,
            Text::Literal(width) | Text::Number(width) => Some(width),
            Text::Open(width) => width,
        }
    }
}

pub(crate) type TextOf<'a> = &'a dyn Fn(Named<'_>) -> Text;

/// §6.16, §11.4.4: write `<`, `<=`, `>` and `>=` of strings in `e` as those of
/// two vectors that start with the characters: the value of a string ends with
/// them. False when an operand can't be read so, or can be a string: that order
/// stays.
pub(crate) fn put_text_order(e: &mut Expression, text_of: TextOf<'_>) -> bool {
    use BinaryOp::{Geq, Gt, Leq, Lt};
    let mut is_known = true;
    for_each_sub_expr_mut(e, &mut |e| {
        let ExprKind::Binary { op, left, right } = &mut e.kind else {
            return;
        };
        if !matches!(op, Lt | Leq | Gt | Geq) {
            return;
        }
        match [&**left, &**right].map(|e| operand_text(e, text_of)) {
            [Text::Is, _] | [_, Text::Is] => {
                let is_text = |e: &Expression| {
                    own_value(e).is_some()
                        || written_name(unwrapped(e))
                            .is_some_and(|name| text_of(Named::Value(&name)) == Text::Is)
                };
                match is_text(left) && is_text(right) {
                    true => put_first(left, right),
                    false => is_known = false,
                }
            }
            // No string compares with one of these.
            [Text::Not, _] | [_, Text::Not] | [Text::Literal(_), Text::Literal(_)] => {}
            // Strings and vectors of one width have the same order.
            [left, right] => is_known &= left.width().is_some() && left.width() == right.width(),
        }
    });
    is_known
}

/// Whether the operand `e` is a string.
pub(super) fn operand_text(e: &Expression, text_of: TextOf<'_>) -> Text {
    let of_parts = |parts: &mut dyn Iterator<Item = &Expression>| {
        let is_same =
            |a: Text, b: Text| a == b || matches!((a, b), (Text::Literal(_), Text::Literal(_)));
        let parts = parts.map(|e| operand_text(e, text_of));
        let all = parts.reduce(|all, part| match (all, part) {
            (Text::Is, _) | (_, Text::Is) => Text::Is,
            _ if is_same(all, part) => all,
            _ => Text::Open(None),
        });
        all.unwrap_or(Text::Not)
    };
    let whole = |text: Text| match text {
        Text::Number(_) | Text::Open(_) => Text::Open(None),
        _ => text,
    };
    let text = match &e.kind {
        ExprKind::StringLiteral(_) => Text::Literal(0),
        ExprKind::Paren(inner) => operand_text(inner, text_of),
        ExprKind::Conditional {
            then_expr,
            else_expr,
            ..
        } => of_parts(&mut [&**then_expr, &**else_expr].into_iter()),
        // The width of a part isn't that of the whole.
        ExprKind::Concatenation(parts) => whole(of_parts(&mut parts.iter())),
        ExprKind::Replication(d) => whole(of_parts(&mut d.exprs.iter())),
        ExprKind::Number(_) => own_value(e).map_or(Text::Not, |v| match value_text(&v) {
            Text::Open(Some(width)) => Text::Number(width),
            text => text,
        }),
        ExprKind::Call(call) => match written_name(&call.func) {
            Some(name) => text_of(Named::Result(&name)),
            None => Text::Open(None),
        },
        _ => written_name(e).map_or(Text::Not, |name| text_of(Named::Value(&name))),
    };
    match (text, own_value(e)) {
        (Text::Literal(_), Some(v)) => Text::Literal(v.width),
        (Text::Open(None), Some(v)) => value_text(&v),
        (Text::Literal(_), None) => Text::Open(None),
        _ => text,
    }
}

/// Whether the constant value `v`, whose type isn't known, is a string. Open with
/// the width when it starts with a character, as a string does that isn't in a
/// wider value.
pub(super) fn value_text(v: &Value) -> Text {
    let first = (v.width as usize).saturating_sub(8)..v.width as usize;
    match v.is_signed || v.width % 8 != 0 {
        true => Text::Not,
        false => {
            Text::Open(Some(v.width).filter(|_| first.into_iter().any(|i| v.get_bit_code(i) != 0)))
        }
    }
}

/// Write `W'(left) << $bits(right)` and `W'(right) << $bits(left)` for the strings
/// `left` and `right`, where `W` is `$bits(left) + $bits(right) + 1`: both then start
/// at bit `W - 2` with their first character, whatever their lengths are. The bit above
/// is there for two empty strings.
fn put_first(left: &mut Expression, right: &mut Expression) {
    let bits = [&*left, &*right].map(|text| {
        let kind = match own_value(text) {
            Some(v) => number(8 * v.sv_string_bytes().len() as i64),
            None => system_call("$bits", vec![text.clone()]),
        };
        Expression::new(kind, text.span)
    });
    for (text, other) in [(left, &bits[1]), (right, &bits[0])] {
        let span = text.span;
        let binary = |op, left, right| {
            let (left, right) = (Box::new(left), Box::new(right));
            Expression::new(ExprKind::Binary { op, left, right }, span)
        };
        let both = binary(BinaryOp::Add, bits[0].clone(), bits[1].clone());
        let whole = binary(BinaryOp::Add, both, Expression::new(number(1), span));
        let cast = system_call("$__xz_size_cast", vec![whole, text.clone()]);
        let cast = Expression::new(cast, span);
        *text = binary(BinaryOp::ShiftLeft, cast, other.clone());
    }
}

/// The call `name(args)` of a system function.
fn system_call(name: &str, args: Vec<Expression>) -> ExprKind {
    let name = name.to_string();
    ExprKind::SystemCall(Box::new(SystemCallData { name, args }))
}

/// `e` without parentheses.
fn unwrapped(e: &Expression) -> &Expression {
    match &e.kind {
        ExprKind::Paren(inner) => unwrapped(inner),
        _ => e,
    }
}

/// §11.8.1: the signs of the operands of the operators in a bound.
struct Signs<'a>(SignOf<'a>);

impl TypeEnv for Signs<'_> {
    /// The sign of the operand `e`: that of its type for a number, a constant or a
    /// cast to a type, and that of what it casts for a cast to a size. A select is
    /// unsigned. None when the type of a name isn't known.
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
                e.kind = settled(&v);
            }
            (Place::InContext, None) => settle_operands(e, sign_of),
            // §11.4.10: the number of bits to shift by is unsigned.
            (Place::ShiftAmount, Some(mut v)) => {
                v.is_signed = false;
                e.kind = settled(&v);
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
            f(
                right,
                if is_power {
                    Place::Alone
                } else {
                    Place::ShiftAmount
                },
            );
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
    if is_comparison(e) && cast_wide(e, sign_of) {
        return;
    }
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
                if !matches!(arg.kind, ExprKind::StringLiteral(_)) {
                    settle_in_context(&mut [arg], sign_of);
                }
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

/// The value of `e` with its own width. None when it isn't known, has x or z, or
/// takes the width of what it is in (`'0`).
pub(super) fn own_value(e: &Expression) -> Option<Value> {
    const_value(e).filter(|v| !v.is_fill)
}

/// §5.7.1: `own_value` for an `e` that nothing else sizes, where `'1` is 1.
fn const_value(e: &Expression) -> Option<Value> {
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
            ExprKind::SystemCall(call) => has_own_value(&call.name),
            _ => false,
        }
    });
    let no_names = HashMap::<String, Value>::default();
    let v = is_known.then(|| eval_const_expr_val_env(e, &no_names))?;
    (!v.has_xz() && !v.is_real && v.width > 0).then_some(v)
}

/// Whether the system function `name` has a value without the names of the design.
pub(super) fn has_own_value(name: &str) -> bool {
    VALUE_FUNCTIONS.contains(&name) || BIT_FUNCTIONS.contains(&name)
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
