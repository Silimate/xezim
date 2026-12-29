//! §20.6.2, §8.25: `$bits(<type>)` in a declared range of a class, where the
//! type depends on a parameter of the class (`logic [$bits(T)*2-1:0] w;`).
//!
//! One class entry serves every specialization, and a range is folded from
//! the VALUE parameters and body constants an object or a static call binds.
//! A type parameter has no value there, so `$bits(T)` folded to one bit, or
//! to the width of the parameter's default type. At startup each such query
//! becomes a hidden constant of the class that declares the type, as if the
//! class had `localparam int N = $bits(T);` and the range read `[N*2-1:0]`:
//! objects carry its value, static calls evaluate it in their
//! specialization, and every reader of a class constant sees it. The queries
//! of a constraint (§18.5) are rewritten too: the solver reads no type.

use super::*;
use crate::ast::decl::{ClassMethodKind, ConstraintItem, ParamValue};
use crate::ast::expr::SystemCallData;
use crate::ast::types::{DataType, IntegerVectorType, PackedDimension, Signing, UnpackedDimension};
use crate::class_type_ranges::{
    SelectRanges, TypedefKeys, Unread, classes_seen, integer, is_query, is_wide, names_type,
    put_text_order, queried_in_scope, selects_number, text_of, typedef_bits, typedef_is_bare,
    value_of,
};

/// How the name of a hidden constant starts. No identifier of a source does.
const TYPE_WIDTH_PREFIX: &str = "$bits_";

/// The initializer of a hidden constant: the width of its first operand, a
/// type name, in the class its second operand names.
pub(super) const CLASS_TYPE_BITS: &str = "$__xz_class_type_bits";

/// The type names a declaration can query, each with the class declaring it
/// and the hidden constant that stands for its width. A name a scope
/// redeclares is dropped for that scope.
type QueryNames = Vec<(String, String)>;

/// Whether `name` is a hidden constant for the width of a type.
pub(super) fn is_type_width_const(name: &str) -> bool {
    name.starts_with(TYPE_WIDTH_PREFIX)
}

/// The type name `$bits` queries in `e`: `$bits(T)`.
pub(super) fn queried_type(e: &Expression) -> Option<&str> {
    let ExprKind::SystemCall(d) = &e.kind else {
        return None;
    };
    let ([arg], "$bits") = (d.args.as_slice(), d.name.as_str()) else {
        return None;
    };
    match &arg.kind {
        ExprKind::Ident(h)
            if h.root.is_none() && h.path.len() == 1 && h.path[0].selects.is_empty() =>
        {
            Some(&h.path[0].name.name)
        }
        ExprKind::TypeLiteral(dt) => bare_type_name(dt),
        _ => None,
    }
}

/// The name of a type reference with nothing written around it.
pub(super) fn bare_type_name(dt: &DataType) -> Option<&str> {
    match dt {
        DataType::TypeReference {
            name,
            dimensions,
            type_args,
            ..
        } if !name.has_scope() && dimensions.is_empty() && type_args.is_empty() => {
            Some(&name.name.name)
        }
        _ => None,
    }
}

/// Visit the bounds, sizes and associative keys `dt` declares, nested
/// members, `$bits(logic [...])` operands and the arguments of `C#(..)::t`
/// included.
pub(super) fn for_each_range_expr(dt: &DataType, f: &mut dyn FnMut(&Expression)) {
    let packed = |dims: &[PackedDimension], f: &mut dyn FnMut(&Expression)| {
        for d in dims {
            if let PackedDimension::Range { left, right, .. } = d {
                f(left);
                f(right);
            }
        }
    };
    match dt {
        DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
            packed(dimensions, f);
        }
        DataType::TypeReference {
            name, dimensions, ..
        } => {
            (name.scopes.iter().flat_map(|s| &s.type_args)).for_each(&mut *f);
            packed(dimensions, f);
        }
        DataType::Struct(su) => {
            packed(&su.dimensions, f);
            for m in &su.members {
                for_each_range_expr(&m.data_type, f);
                for d in &m.declarators {
                    for_each_dim_expr(&d.dimensions, f);
                }
            }
        }
        DataType::Enum(et) => {
            packed(&et.dimensions, f);
            if let Some(b) = &et.base_type {
                for_each_range_expr(b, f);
            }
        }
        _ => {}
    }
}

/// `for_each_range_expr` of the unpacked dimensions `dims`.
fn for_each_dim_expr(dims: &[UnpackedDimension], f: &mut dyn FnMut(&Expression)) {
    for d in dims {
        match d {
            UnpackedDimension::Range { left, right, .. } => {
                f(left);
                f(right);
            }
            UnpackedDimension::Expression { expr, .. } => f(expr),
            UnpackedDimension::Queue {
                max_size: Some(e), ..
            } => f(e),
            UnpackedDimension::Associative {
                data_type: Some(k), ..
            } => for_each_range_expr(k, f),
            _ => {}
        }
    }
}

/// Whether `e` queries the width of a type name or of a written-out type
/// that `width_expr` expands.
pub(super) fn queries_type(e: &Expression) -> bool {
    let mut hit = false;
    crate::elaborate::for_each_sub_expr(e, &mut |x| {
        hit = hit
            || queried_type(x).is_some()
            || queried_literal(x).is_some_and(|dt| !width_is_literal(dt))
    });
    hit
}

/// The type `$bits` queries in `e` when it is written out:
/// `$bits(logic [W-1:0])`, or a class typedef that names a type parameter,
/// which elaboration replaces by its target at each use.
fn queried_literal(e: &Expression) -> Option<&DataType> {
    let ExprKind::SystemCall(d) = &e.kind else {
        return None;
    };
    match d.args.as_slice() {
        [arg] if d.name == "$bits" => match &arg.kind {
            ExprKind::TypeLiteral(dt) => Some(dt),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the width of `dt` needs neither a constant nor a type name.
pub(super) fn width_is_literal(dt: &DataType) -> bool {
    let mut lit = true;
    for_each_range_expr(dt, &mut |e| lit &= matches!(e.kind, ExprKind::Number(_)));
    lit && match dt {
        DataType::TypeReference { .. } => false,
        DataType::Struct(su) => su.members.iter().all(|m| width_is_literal(&m.data_type)),
        DataType::Enum(et) => et.base_type.as_deref().is_none_or(width_is_literal),
        _ => true,
    }
}

/// The text of the specialization argument `arg`, a vector type or a value,
/// that contains a `$bits(T)`.
pub(super) fn query_arg_text(arg: &ParamValue) -> Option<String> {
    let mut dt = match arg {
        ParamValue::Type(dt) => dt.clone(),
        ParamValue::Expr(e) => match &e.kind {
            ExprKind::TypeLiteral(dt) => (**dt).clone(),
            // A value is spelled as the bound of a vector.
            _ => DataType::IntegerVector {
                kind: IntegerVectorType::Bit,
                signing: None,
                dimensions: vec![PackedDimension::Range {
                    left: Box::new(e.clone()),
                    right: Box::new(int_expr(0)),
                    span: e.span,
                }],
                span: e.span,
            },
        },
    };
    let DataType::IntegerVector { dimensions, .. } = &mut dt else {
        return None;
    };
    for d in dimensions {
        let PackedDimension::Range { left, right, .. } = d else {
            return None;
        };
        for e in [left, right] {
            crate::elaborate::for_each_sub_expr_mut(e, &mut |x| {
                if let Some(t) = queried_type(x) {
                    *x = super::vpi_model::ident_expr(&format!("$bits({t})"));
                }
            });
        }
    }
    let text = crate::elaborate::data_type_to_spec_fragment(&dt)?;
    match arg {
        ParamValue::Expr(e) if !matches!(e.kind, ExprKind::TypeLiteral(_)) => {
            let value = text.strip_prefix("bit[")?.strip_suffix(":0]")?;
            Some(value.to_string())
        }
        _ => Some(text),
    }
}

/// The integer literal `n`.
pub(super) fn int_expr(n: i64) -> Expression {
    use crate::ast::expr::{NumberBase, NumberLiteral};
    Expression::new(
        ExprKind::Number(Box::new(NumberLiteral::Integer {
            size: None,
            signed: true,
            base: NumberBase::Decimal,
            value: n.to_string(),
            cached_val: Default::default(),
        })),
        crate::ast::Span::dummy(),
    )
}

/// The literal that has the value `v` of a parameter, a string one's if
/// `text`.
pub(super) fn value_expr(v: &Value, text: bool) -> Expression {
    use crate::ast::expr::{NumberBase, NumberLiteral};
    let literal = |n| {
        let span = crate::ast::Span::dummy();
        Expression::new(ExprKind::Number(Box::new(n)), span)
    };
    if v.is_real {
        return literal(NumberLiteral::Real(v.to_f64()));
    }
    let chars = if text || v.width == 0 {
        v.to_sv_string()
    } else {
        String::new()
    };
    let plain = |c: char| (' '..='~').contains(&c) && c != '"' && c != '\\';
    if (text || v.width == 0) && chars.chars().all(plain) {
        let span = crate::ast::Span::dummy();
        return Expression::new(ExprKind::StringLiteral(chars), span);
    }
    match v.to_i64() {
        Some(n) if v.is_signed && v.width == 32 => int_expr(n),
        _ => {
            let (base, value) = if v.has_xz() {
                (NumberBase::Binary, v.to_bin())
            } else {
                (NumberBase::Hex, v.to_hex())
            };
            literal(NumberLiteral::Integer {
                size: Some(v.width),
                signed: v.is_signed,
                base,
                value,
                cached_val: Default::default(),
            })
        }
    }
}

/// Whether the value parameter `param` of `class` is a `string`.
pub(super) fn is_string_param(class: &super::elaborate::ElaboratedClass, param: &str) -> bool {
    use crate::ast::types::SimpleType;
    matches!(
        class.property_types.get(param),
        Some(DataType::Simple {
            kind: SimpleType::String,
            ..
        })
    )
}

/// Whether the value parameter `param` of `class` is a real one.
pub(super) fn is_real_param(class: &super::elaborate::ElaboratedClass, param: &str) -> bool {
    matches!(class.property_types.get(param), Some(DataType::Real { .. }))
}

/// The system function call `name(args)`.
fn system_call(name: &str, args: Vec<Expression>) -> Expression {
    let name = name.to_string();
    Expression::new(
        ExprKind::SystemCall(Box::new(SystemCallData { name, args })),
        crate::ast::Span::dummy(),
    )
}

/// The argument `a` of a specialization without the name in front of it.
pub(super) fn arg_expr_mut(a: &mut Expression) -> &mut Expression {
    if !matches!(&a.kind, ExprKind::NamedArg(d) if d.expr.is_some()) {
        return a;
    }
    let ExprKind::NamedArg(d) = &mut a.kind else {
        unreachable!()
    };
    d.expr.as_deref_mut().unwrap()
}

/// The expression `l <op> r`.
fn binary(op: BinaryOp, l: Expression, r: Expression) -> Expression {
    Expression::new(
        ExprKind::Binary {
            op,
            left: Box::new(l),
            right: Box::new(r),
        },
        crate::ast::Span::dummy(),
    )
}

/// The expression `c ? t : e`.
fn choose(c: Expression, t: Expression, e: Expression) -> Expression {
    Expression::new(
        ExprKind::Conditional {
            condition: Box::new(c),
            then_expr: Box::new(t),
            else_expr: Box::new(e),
        },
        crate::ast::Span::dummy(),
    )
}

/// §20.6.2: the width of the packed type `dt` as an expression over the
/// bounds and type names it is written with (`$bits(T) + 3` for
/// `struct packed { T a; logic [2:0] b; }`). None for any other type.
fn width_expr(dt: &DataType) -> Option<Expression> {
    let (base, dims) = match dt {
        DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
            (None, dimensions)
        }
        DataType::TypeReference {
            name,
            dimensions,
            type_args,
            ..
        } if !name.has_scope() && type_args.is_empty() => {
            let of = super::vpi_model::ident_expr(&name.name.name);
            (Some(system_call("$bits", vec![of])), dimensions)
        }
        DataType::IntegerAtom { .. } => {
            let w = super::elaborate::resolve_type_width(dt, None, None);
            return Some(int_expr(i64::from(w)));
        }
        DataType::Struct(su) if su.packed && !su.tagged => {
            let mut w: Option<Expression> = None;
            for m in &su.members {
                let mw = width_expr(&m.data_type)?;
                for d in &m.declarators {
                    if !d.dimensions.is_empty() {
                        return None;
                    }
                    w = Some(match (w, su.kind) {
                        (None, _) => mw.clone(),
                        (Some(w), crate::ast::types::StructUnionKind::Struct) => {
                            binary(BinaryOp::Add, w, mw.clone())
                        }
                        // The members of a packed union have one width.
                        (Some(w), crate::ast::types::StructUnionKind::Union) => w,
                    });
                }
            }
            (Some(w?), &su.dimensions)
        }
        DataType::Enum(et) => {
            let w = match &et.base_type {
                Some(b) => width_expr(b)?,
                None => int_expr(32),
            };
            (Some(w), &et.dimensions)
        }
        _ => return None,
    };
    let mut w = base;
    for d in dims {
        let PackedDimension::Range { left, right, .. } = d else {
            return None;
        };
        let size = |hi: &Expression, lo: &Expression| {
            let span = binary(BinaryOp::Sub, hi.clone(), lo.clone());
            binary(BinaryOp::Add, span, int_expr(1))
        };
        let n = choose(
            binary(BinaryOp::Geq, (**left).clone(), (**right).clone()),
            size(left, right),
            size(right, left),
        );
        w = Some(match w {
            Some(w) => binary(BinaryOp::Mul, w, n),
            None => n,
        });
    }
    Some(w.unwrap_or_else(|| int_expr(1)))
}

/// The class typedefs whose ranges query a type, each with its target.
type SizedTypedefs = Vec<(String, DataType)>;

/// The rewrite itself: each `$bits(<name>)` in a range becomes a read of the
/// constant `names` gives for it.
struct Rewrite<'n> {
    names: &'n QueryNames,
    typedefs: &'n SizedTypedefs,
    /// The constants read, for `declare`.
    used: HashSet<String>,
    /// Whether anything was replaced.
    changed: bool,
}

impl Rewrite<'_> {
    /// Rewrite the queries in `e`, those in its operands included.
    fn expr(&mut self, e: &mut Expression) {
        crate::elaborate::for_each_sub_expr_mut(e, &mut |x| {
            if queried_type(x).is_none()
                && let Some(w) = queried_literal(x)
                    .filter(|dt| !width_is_literal(dt))
                    .and_then(width_expr)
            {
                *x = w;
                self.changed = true;
                self.expr(x);
            } else if let Some(n) = queried_type(x) {
                if let Some((_, c)) = self.names.iter().find(|(t, _)| t == n) {
                    self.used.insert(c.clone());
                    self.changed = true;
                    *x = super::vpi_model::ident_expr(c);
                }
            } else if let ExprKind::TypeLiteral(dt) = &mut x.kind {
                self.data_type(dt);
            }
        });
    }

    /// Rewrite the queries in a constraint item and the items it holds.
    fn constraint(&mut self, item: &mut ConstraintItem) {
        match item {
            ConstraintItem::Expr(e) | ConstraintItem::DisableSoft { expr: e, .. } => self.expr(e),
            ConstraintItem::Inside { expr, range, .. } => {
                self.expr(expr);
                for r in range {
                    r.for_each_expr_mut(&mut |e| self.expr(e));
                }
            }
            ConstraintItem::Implication {
                condition,
                constraint,
                ..
            } => {
                self.expr(condition);
                self.constraint(constraint);
            }
            ConstraintItem::IfElse {
                condition,
                then_item,
                else_item,
                ..
            } => {
                self.expr(condition);
                self.constraint(then_item);
                if let Some(e) = else_item {
                    self.constraint(e);
                }
            }
            ConstraintItem::Foreach { item, .. } | ConstraintItem::Soft(item) => {
                self.constraint(item);
            }
            ConstraintItem::Block(items) => items.iter_mut().for_each(|i| self.constraint(i)),
            ConstraintItem::Unique { exprs, .. } => exprs.iter_mut().for_each(|e| self.expr(e)),
            ConstraintItem::Solve { .. } => {}
        }
    }

    /// Rewrite the queries in the bounds of packed dimensions.
    fn packed(&mut self, dims: &mut [PackedDimension]) {
        for d in dims {
            if let PackedDimension::Range { left, right, .. } = d {
                self.expr(left);
                self.expr(right);
            }
        }
    }

    /// Rewrite the queries in unpacked dimensions: bounds, sizes, key types.
    fn unpacked(&mut self, dims: &mut [UnpackedDimension]) {
        for d in dims {
            match d {
                UnpackedDimension::Range { left, right, .. } => {
                    self.expr(left);
                    self.expr(right);
                }
                UnpackedDimension::Expression { expr, .. } => self.expr(expr),
                UnpackedDimension::Queue {
                    max_size: Some(e), ..
                } => self.expr(e),
                UnpackedDimension::Associative {
                    data_type: Some(k), ..
                } => self.data_type(k),
                _ => {}
            }
        }
    }

    /// The type a struct member of the class typedef `dt` has. A struct
    /// that names a type parameter is written out at each use, and the
    /// design's typedef table holds one width for the names left in it.
    fn member_target(&self, dt: &DataType) -> Option<DataType> {
        let mut outer = Vec::new();
        let mut dt = dt;
        for _ in 0..16 {
            match dt {
                DataType::TypeReference {
                    name,
                    dimensions,
                    type_args,
                    ..
                } if !name.has_scope() && type_args.is_empty() => {
                    let n = &name.name.name;
                    if !self.names.iter().any(|(t, _)| t == n) {
                        return None;
                    }
                    outer.extend(dimensions.iter().cloned());
                    dt = &self.typedefs.iter().find(|(t, _)| t == n)?.1;
                }
                DataType::IntegerVector { .. } | DataType::Implicit { .. } => break,
                DataType::Struct(su) if su.packed => break,
                _ => return None,
            }
        }
        let mut out = dt.clone();
        match &mut out {
            DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
                dimensions.splice(0..0, outer);
            }
            DataType::Struct(su) => {
                su.dimensions.splice(0..0, outer);
            }
            _ => return None,
        }
        Some(out)
    }

    /// Rewrite the queries in every range `dt` declares, nested members
    /// included.
    fn data_type(&mut self, dt: &mut DataType) {
        match dt {
            DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
                self.packed(dimensions);
            }
            DataType::TypeReference {
                name, dimensions, ..
            } => {
                // `C#($bits(T))::t`.
                let args = name.scopes.iter_mut().flat_map(|s| &mut s.type_args);
                args.for_each(|arg| self.expr(arg));
                self.packed(dimensions);
            }
            DataType::Struct(su) => {
                self.packed(&mut su.dimensions);
                for m in &mut su.members {
                    if let Some(t) = self.member_target(&m.data_type) {
                        m.data_type = t;
                    }
                    self.data_type(&mut m.data_type);
                    for d in &mut m.declarators {
                        self.unpacked(&mut d.dimensions);
                    }
                }
            }
            DataType::Enum(et) => {
                self.packed(&mut et.dimensions);
                if let Some(b) = &mut et.base_type {
                    self.data_type(b);
                }
            }
            _ => {}
        }
    }

    /// The declarations of a statement list. A name declared in the list
    /// (`typedef byte T;`) hides the class's for the whole list.
    fn block(&mut self, stmts: &mut [Statement]) {
        let hides = |n: &str| {
            stmts.iter().any(|s| match &s.kind {
                StatementKind::Typedef(td) => td.name.name == n,
                StatementKind::VarDecl { declarators, .. }
                | StatementKind::ParamDecl { declarators, .. } => {
                    declarators.iter().any(|d| d.name.name == n)
                }
                _ => false,
            })
        };
        if !self.names.iter().any(|(t, _)| hides(t)) {
            stmts.iter_mut().for_each(|s| self.stmt(s));
            return;
        }
        let names: QueryNames = self
            .names
            .iter()
            .filter(|(t, _)| !hides(t))
            .cloned()
            .collect();
        let mut inner = Rewrite {
            names: &names,
            typedefs: self.typedefs,
            used: HashSet::default(),
            changed: false,
        };
        stmts.iter_mut().for_each(|s| inner.stmt(s));
        self.used.extend(inner.used);
    }

    /// Rewrite the queries in the declarations of `st` and of the statements
    /// it holds, the ones `stmt_queries` looks at.
    fn stmt(&mut self, st: &mut Statement) {
        use StatementKind as SK;
        match &mut st.kind {
            SK::VarDecl {
                data_type,
                declarators,
                ..
            }
            | SK::ParamDecl {
                data_type,
                declarators,
                ..
            } => {
                self.data_type(data_type);
                for d in declarators {
                    self.unpacked(&mut d.dimensions);
                }
            }
            SK::Typedef(td) => {
                self.data_type(&mut td.data_type);
                self.unpacked(&mut td.dimensions);
            }
            SK::For { init, body, .. } => {
                for i in init {
                    if let crate::ast::stmt::ForInit::VarDecl { data_type, .. } = i {
                        self.data_type(data_type);
                    }
                }
                self.stmt(body);
            }
            SK::SeqBlock { stmts, .. } | SK::ParBlock { stmts, .. } => self.block(stmts),
            SK::If {
                then_stmt,
                else_stmt,
                ..
            } => {
                self.stmt(then_stmt);
                if let Some(e) = else_stmt {
                    self.stmt(e);
                }
            }
            SK::Case { items, .. } => items.iter_mut().for_each(|i| self.stmt(&mut i.stmt)),
            SK::RandCase { items } => items.iter_mut().for_each(|(_, s)| self.stmt(s)),
            SK::Foreach { body, .. }
            | SK::While { body, .. }
            | SK::DoWhile { body, .. }
            | SK::Repeat { body, .. }
            | SK::Forever { body }
            | SK::RsAction { body }
            | SK::TimingControl { stmt: body, .. }
            | SK::Wait { stmt: body, .. } => self.stmt(body),
            SK::WaitOrder { pass, fail, .. } => {
                for s in [pass, fail].into_iter().flatten() {
                    self.stmt(s);
                }
            }
            SK::Assertion(a) => {
                for s in [&mut a.action, &mut a.else_action].into_iter().flatten() {
                    self.stmt(s);
                }
            }
            _ => {}
        }
    }

    /// Rewrite the queries in a method's prototype and body declarations.
    fn method(&mut self, kind: &mut ClassMethodKind) {
        let (ret, ports, items) = match kind {
            ClassMethodKind::Function(f)
            | ClassMethodKind::PureVirtual(f)
            | ClassMethodKind::Extern(f) => (Some(&mut f.return_type), &mut f.ports, &mut f.items),
            ClassMethodKind::Task(t) => (None, &mut t.ports, &mut t.items),
        };
        if let Some(rt) = ret {
            self.data_type(rt);
        }
        for p in ports {
            self.data_type(&mut p.data_type);
            self.unpacked(&mut p.dimensions);
        }
        self.block(items);
    }
}

/// Whether a declaration in `st`, or in a statement it holds, queries the
/// width of a type name (`logic [$bits(T)-1:0] x;`). Only declared types,
/// typedefs and `for` variables count: a query in an ordinary expression is
/// evaluated where it runs and needs no hidden constant.
fn stmt_queries(st: &Statement) -> bool {
    use StatementKind as SK;
    let mut hit = false;
    let mut on = |e: &Expression| hit |= queries_type(e);
    match &st.kind {
        SK::VarDecl {
            data_type,
            declarators,
            ..
        }
        | SK::ParamDecl {
            data_type,
            declarators,
            ..
        } => {
            for_each_range_expr(data_type, &mut on);
            for d in declarators {
                for_each_dim_expr(&d.dimensions, &mut on);
            }
        }
        SK::Typedef(td) => {
            for_each_range_expr(&td.data_type, &mut on);
            for_each_dim_expr(&td.dimensions, &mut on);
        }
        SK::For { init, .. } => {
            for i in init {
                if let crate::ast::stmt::ForInit::VarDecl { data_type, .. } = i {
                    for_each_range_expr(data_type, &mut on);
                }
            }
        }
        SK::RandCase { items } => return items.iter().any(|(_, s)| stmt_queries(s)),
        SK::RsAction { body } => return stmt_queries(body),
        SK::WaitOrder { pass, fail, .. } => {
            return [pass, fail].into_iter().flatten().any(|s| stmt_queries(s));
        }
        SK::Assertion(a) => {
            return [&a.action, &a.else_action]
                .into_iter()
                .flatten()
                .any(|s| stmt_queries(s));
        }
        _ => {}
    }
    hit || Simulator::sub_stmts(st).into_iter().any(stmt_queries)
}

/// Whether a method's return type, formals or body declarations query the
/// width of a type name (see `stmt_queries`): the methods that
/// `rewrite_type_queries` has to change.
fn method_queries(kind: &ClassMethodKind) -> bool {
    let (ret, ports, items) = match kind {
        ClassMethodKind::Function(f)
        | ClassMethodKind::PureVirtual(f)
        | ClassMethodKind::Extern(f) => (Some(&f.return_type), &f.ports, &f.items),
        ClassMethodKind::Task(t) => (None, &t.ports, &t.items),
    };
    let mut hit = false;
    let mut on = |e: &Expression| hit |= queries_type(e);
    if let Some(rt) = ret {
        for_each_range_expr(rt, &mut on);
    }
    for p in ports {
        for_each_range_expr(&p.data_type, &mut on);
        for_each_dim_expr(&p.dimensions, &mut on);
    }
    hit || items.iter().any(stmt_queries)
}

impl Simulator {
    /// Give every class whose ranges query the width of a parameterized type
    /// the hidden constants described above. Runs once the class hierarchy
    /// is final.
    pub(super) fn declare_type_width_consts(&mut self) {
        let mut names: Vec<String> = self
            .module
            .classes
            .iter()
            .filter(|(_, cd)| !cd.param_order.is_empty() || cd.extends.is_some())
            .map(|(n, _)| n.clone())
            .collect();
        // The constants are numbered in class order, not in table order.
        names.sort_unstable();
        for cname in &names {
            self.spell_extends_queries(cname);
        }
        // `(class, type name)` of each constant, by its number.
        let mut consts: Vec<(String, String)> = Vec::new();
        let mut used: HashSet<String> = HashSet::default();
        // For every class before the first is rewritten: a derived class
        // reads the declarations of its base.
        let visible: Vec<_> = names
            .iter()
            .map(|cname| {
                let types = self.param_sized_type_names(cname);
                let typedefs = self.querying_typedefs(cname, &types);
                (types, typedefs)
            })
            .collect();
        for (cname, (visible, typedefs)) in names.iter().zip(visible) {
            if visible.is_empty()
                && self
                    .class_up(cname, |cd| !cd.param_order.is_empty())
                    .is_none()
            {
                continue;
            }
            let queries: QueryNames = visible
                .into_iter()
                .map(|(t, decl)| {
                    let key = (decl, t);
                    let i = consts.iter().position(|c| *c == key).unwrap_or_else(|| {
                        consts.push(key.clone());
                        consts.len() - 1
                    });
                    let c = format!("{TYPE_WIDTH_PREFIX}{i}");
                    (key.1, c)
                })
                .collect();
            self.rewrite_type_queries(cname, &queries, &typedefs, &mut used);
        }
        for (i, (decl, t)) in consts.iter().enumerate() {
            let c = format!("{TYPE_WIDTH_PREFIX}{i}");
            if !used.contains(&c) {
                continue;
            }
            for cname in &names {
                if self.class_entity(cname) != decl {
                    continue;
                }
                let Some(cd) = self
                    .module
                    .classes
                    .get_mut(cname)
                    .map(std::sync::Arc::make_mut)
                else {
                    continue;
                };
                let of = [t, decl].map(|n| super::vpi_model::ident_expr(n));
                let init = system_call(CLASS_TYPE_BITS, of.into());
                // Before the class's own constants, which may read it.
                cd.param_defaults.insert(0, (c.clone(), Some(init)));
                self.has_type_width_consts = true;
            }
        }
        if self.has_type_width_consts {
            self.class_member_names_cell = std::cell::OnceCell::new();
        }
    }

    /// §8.13, §8.25: elaboration has no text for an argument of `cname`'s
    /// `extends` clause that queries a type's width
    /// (`extends box #(logic [$bits(T)-1:0])`). Spell it as `ancestor_spec`
    /// reads it.
    fn spell_extends_queries(&mut self, cname: &str) {
        let Some(cd) = self.module.classes.get_mut(cname) else {
            return;
        };
        let unspelled = |a: &String| a.contains("<unknown>");
        if !cd.extends_type_args.iter().any(unspelled) {
            return;
        }
        let cd = std::sync::Arc::make_mut(cd);
        for (text, arg) in cd
            .extends_type_args
            .iter_mut()
            .zip(&cd.extends_param_values)
            .filter(|(text, _)| unspelled(text))
        {
            if let Some(spelled) = query_arg_text(arg) {
                *text = spelled;
            }
        }
    }

    /// The type names visible in class `cname` whose width a parameter of
    /// the class or of an ancestor can change, each with the class declaring
    /// it: the type parameters and the class typedefs built from a parameter.
    fn param_sized_type_names(&self, cname: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let mut hidden: HashSet<&str> = HashSet::default();
        let mut cur = Some(cname);
        let mut guard = 0;
        while let Some(cn) = cur {
            guard += 1;
            if guard > 64 {
                break;
            }
            let Some(cd) = self.module.classes.get(cn) else {
                break;
            };
            let decl = self.class_entity(cn);
            for t in &cd.type_param_names {
                if hidden.insert(t) {
                    out.push((t.clone(), decl.to_string()));
                }
            }
            // The table has no order: number the constants by name.
            let mut tds: Vec<&String> = cd
                .typedef_targets
                .keys()
                .filter(|t| hidden.insert(t))
                .collect();
            tds.sort_unstable();
            for t in tds {
                if cd.typedef_unpacked_dims.get(t).is_none_or(Vec::is_empty)
                    && self.class_type_is_param_sized(cn, &cd.typedef_targets[t], 0)
                {
                    out.push((t.clone(), decl.to_string()));
                }
            }
            // A property or constant of a derived class hides the name too.
            hidden.extend(cd.property_types.keys().map(String::as_str));
            hidden.extend(cd.param_defaults.iter().map(|(n, _)| n.as_str()));
            cur = cd.extends.as_deref();
        }
        out
    }

    /// The class typedefs among `types`, visible in class `cname`, that query
    /// the width of a type, directly or through one another.
    fn querying_typedefs(&self, cname: &str, types: &[(String, String)]) -> SizedTypedefs {
        let mut out = Vec::new();
        for (n, _) in types {
            let Some(target) = self.class_typedef_target(cname, n) else {
                continue;
            };
            let (mut dt, mut hit) = (target, false);
            for _ in 0..16 {
                for_each_range_expr(dt, &mut |e| hit |= queries_type(e));
                match bare_type_name(dt).and_then(|t| self.class_typedef_target(cname, t)) {
                    Some(t) if !hit => dt = t,
                    _ => break,
                }
            }
            if hit {
                out.push((n.clone(), target.clone()));
            }
        }
        out
    }

    /// The target of the class typedef `name` visible in class `cname`.
    fn class_typedef_target(&self, cname: &str, name: &str) -> Option<&DataType> {
        let cd = self.class_type_owner(cname, name)?;
        let is_param = cd.type_param_names.iter().any(|t| t == name);
        cd.typedef_targets.get(name).filter(|_| !is_param)
    }

    /// Whether the width of `dt`, written in class `cname`, depends on a
    /// parameter of the class or of a class it extends.
    pub(super) fn class_type_is_param_sized(&self, cname: &str, dt: &DataType, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        let mut hit = false;
        for_each_range_expr(dt, &mut |e| hit |= self.expr_reads_param(cname, e, depth));
        if hit {
            return true;
        }
        match dt {
            DataType::TypeReference {
                name, type_args, ..
            } if !name.has_scope() && type_args.is_empty() => {
                self.class_type_name_is_param_sized(cname, &name.name.name, depth)
            }
            // `C#(W)::t`.
            DataType::TypeReference { name, .. } => (name.scopes.iter())
                .flat_map(|scope| &scope.type_args)
                .any(|arg| self.expr_reads_param(cname, arg, depth + 1)),
            DataType::Struct(su) => su
                .members
                .iter()
                .any(|m| self.class_type_is_param_sized(cname, &m.data_type, depth + 1)),
            DataType::Enum(et) => et
                .base_type
                .as_ref()
                .is_some_and(|b| self.class_type_is_param_sized(cname, b, depth + 1)),
            _ => false,
        }
    }

    /// `class_type_is_param_sized` of the type `name`: a type parameter, or a
    /// class typedef by its target.
    fn class_type_name_is_param_sized(&self, cname: &str, name: &str, depth: u32) -> bool {
        match self.class_type_owner(cname, name) {
            Some(cd) if cd.type_param_names.iter().any(|t| t == name) => true,
            Some(cd) => {
                let reads = |e: &Expression| self.expr_reads_param(&cd.name, e, depth + 1);
                let dims = cd.typedef_unpacked_dims.get(name).into_iter().flatten();
                self.class_type_is_param_sized(&cd.name, &cd.typedef_targets[name], depth + 1)
                    || dims.into_iter().any(|d| match d {
                        UnpackedDimension::Range { left, right, .. } => reads(left) || reads(right),
                        UnpackedDimension::Expression { expr, .. } => reads(expr),
                        // `[N]`, which the parser takes for an index type.
                        _ => true,
                    })
            }
            None => false,
        }
    }

    /// Whether the constant expression `e` of class `cname` reads a
    /// parameter, directly or through a body constant or a queried type.
    fn expr_reads_param(&self, cname: &str, e: &Expression, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        let mut hit = false;
        crate::elaborate::for_each_sub_expr(e, &mut |x| match &x.kind {
            _ if hit => {}
            ExprKind::Ident(h) if h.path.len() == 1 => {
                let n = &h.path[0].name.name;
                hit = match self.class_up(cname, |cd| {
                    cd.param_order.contains(n) || cd.param_defaults.iter().any(|(p, _)| p == n)
                }) {
                    Some(cd) if cd.param_order.contains(n) => true,
                    Some(cd) => cd
                        .param_defaults
                        .iter()
                        .find(|(p, _)| p == n)
                        .and_then(|(_, init)| init.as_ref())
                        .is_some_and(|init| self.expr_reads_param(&cd.name, init, depth + 1)),
                    // `$bits(word_t)`.
                    None => self.class_type_name_is_param_sized(cname, n, depth + 1),
                };
            }
            ExprKind::TypeLiteral(dt) => hit = self.class_type_is_param_sized(cname, dt, depth + 1),
            _ => {}
        });
        hit
    }

    /// The nearest class from `cname` up that `f` holds for.
    pub(super) fn class_up(
        &self,
        cname: &str,
        f: impl Fn(&super::elaborate::ElaboratedClass) -> bool,
    ) -> Option<&super::elaborate::ElaboratedClass> {
        let mut cur = self.module.classes.get(cname);
        for _ in 0..64 {
            let cd = cur?;
            if f(cd) {
                return Some(cd);
            }
            cur = cd
                .extends
                .as_deref()
                .and_then(|e| self.module.classes.get(e));
        }
        None
    }

    /// The declared class the table key `key` stands for. A package class has
    /// a second key (`pkg::C`), and a base type bound to a type parameter
    /// gives the class a copy per binding.
    pub(super) fn class_entity<'a>(&'a self, key: &'a str) -> &'a str {
        let name = self.module.classes.get(key).map_or(key, |cd| &cd.name);
        self.class_origin(name)
    }

    /// The class, `cname` or one it extends, that declares the type `name`:
    /// a type parameter or a typedef.
    pub(super) fn class_type_owner(
        &self,
        cname: &str,
        name: &str,
    ) -> Option<&super::elaborate::ElaboratedClass> {
        self.class_up(cname, |cd| {
            cd.type_param_names.iter().any(|t| t == name) || cd.typedef_targets.contains_key(name)
        })
    }

    /// Rewrite the declarations of class `cname`: its properties, typedefs,
    /// body constants, formals, return types and method locals.
    fn rewrite_type_queries(
        &mut self,
        cname: &str,
        names: &QueryNames,
        typedefs: &SizedTypedefs,
        used: &mut HashSet<String>,
    ) {
        let Some(cd) = self.module.classes.get(cname) else {
            return;
        };
        // Any struct may have a member of such a typedef.
        let all = !typedefs.is_empty();
        let mut hit = all;
        {
            let mut on = |e: &Expression| hit |= queries_type(e);
            cd.property_types
                .values()
                .chain(cd.typedef_targets.values())
                .chain(cd.assoc_key_decl_types.values())
                .chain(cd.assoc_key_struct_props.values())
                .chain(cd.static_assoc_key_struct_props.values())
                .for_each(|dt| for_each_range_expr(dt, &mut on));
            cd.typedef_unpacked_dims
                .values()
                .chain(cd.param_sized_props.values())
                .chain(cd.dynamic_assoc_properties.values())
                .chain(cd.dynamic_tail_properties.values())
                .for_each(|d| for_each_dim_expr(d, &mut on));
            cd.queue_property_bounds.values().for_each(&mut on);
            cd.param_defaults
                .iter()
                .filter(|(n, _)| !cd.param_order.contains(n))
                .filter_map(|(_, e)| e.as_ref())
                .for_each(&mut on);
        }
        let in_methods = all || cd.methods.values().any(|m| method_queries(&m.kind));
        let mut rw = Rewrite {
            names,
            typedefs,
            used: HashSet::default(),
            changed: false,
        };
        let mut constraints = Vec::new();
        for (n, c) in &cd.constraints {
            let mut c = crate::ast::decl::ClassConstraint::clone(c);
            rw.changed = false;
            c.items.iter_mut().for_each(|i| rw.constraint(i));
            if rw.changed {
                constraints.push((n.clone(), std::sync::Arc::new(c)));
            }
        }
        if !hit && !in_methods && constraints.is_empty() {
            return;
        }
        // §23.9: a formal of the type's name hides it in that method.
        let hides = |k: &ClassMethodKind, t: &str| {
            let ports = match k {
                ClassMethodKind::Function(f)
                | ClassMethodKind::PureVirtual(f)
                | ClassMethodKind::Extern(f) => &f.ports,
                ClassMethodKind::Task(t) => &t.ports,
            };
            ports.iter().any(|p| p.name.name == t)
        };
        let Some(cd) = self
            .module
            .classes
            .get_mut(cname)
            .map(std::sync::Arc::make_mut)
        else {
            return;
        };
        cd.constraints.extend(constraints);
        if in_methods {
            for m in std::sync::Arc::make_mut(&mut cd.methods).values_mut() {
                if !all && !method_queries(&m.kind) {
                    continue;
                }
                if names.iter().any(|(t, _)| hides(&m.kind, t)) {
                    let names: QueryNames = names
                        .iter()
                        .filter(|(t, _)| !hides(&m.kind, t))
                        .cloned()
                        .collect();
                    let mut inner = Rewrite {
                        names: &names,
                        typedefs,
                        used: HashSet::default(),
                        changed: false,
                    };
                    inner.method(&mut m.kind);
                    rw.used.extend(inner.used);
                } else {
                    rw.method(&mut m.kind);
                }
            }
        }
        if hit {
            cd.property_types
                .values_mut()
                .chain(cd.typedef_targets.values_mut())
                .chain(cd.assoc_key_decl_types.values_mut())
                .chain(cd.assoc_key_struct_props.values_mut())
                .chain(cd.static_assoc_key_struct_props.values_mut())
                .for_each(|dt| rw.data_type(dt));
            cd.typedef_unpacked_dims
                .values_mut()
                .chain(cd.param_sized_props.values_mut())
                .chain(cd.dynamic_assoc_properties.values_mut())
                .chain(cd.dynamic_tail_properties.values_mut())
                .for_each(|d| rw.unpacked(d));
            cd.queue_property_bounds
                .values_mut()
                .for_each(|e| rw.expr(e));
            let order = &cd.param_order;
            cd.param_defaults
                .iter_mut()
                .filter(|(n, _)| !order.contains(n))
                .filter_map(|(_, e)| e.as_mut())
                .for_each(|e| rw.expr(e));
        }
        used.extend(rw.used);
    }

    /// Bind in `top` the hidden constants of `start` and of the classes it
    /// extends. With `object`, the running object's own values come first:
    /// they were taken from its specialization when it was built.
    pub(super) fn bind_type_width_consts(
        &mut self,
        start: &str,
        object: bool,
        top: &mut HashMap<String, Value>,
    ) {
        // Nothing sized while a constant is evaluated reads this table.
        if !self.has_type_width_consts || self.sizing_class_type {
            return;
        }
        let mut todo: Vec<(String, Expression)> = Vec::new();
        {
            let inst = object
                .then(|| self.this_stack.last().copied().flatten())
                .flatten()
                .and_then(|h| self.heap.get(h)?.as_ref());
            let mut cur = self.module.classes.get(start);
            for _ in 0..64 {
                let Some(cd) = cur else {
                    break;
                };
                for (n, init) in cd
                    .param_defaults
                    .iter()
                    .take_while(|(n, _)| is_type_width_const(n))
                {
                    if let Some(v) = inst.and_then(|i| i.get_unslotted_prop(n)) {
                        top.insert(n.clone(), v.clone());
                    } else if !top.contains_key(n)
                        && let Some(init) = init
                    {
                        todo.push((n.clone(), init.clone()));
                    }
                }
                cur = cd
                    .extends
                    .as_deref()
                    .and_then(|e| self.module.classes.get(e));
            }
        }
        for (n, init) in todo {
            let v = self.eval_expr(&init);
            top.insert(n, v);
        }
    }

    /// The declared width and sign of the static property cell `key`
    /// (`C#<sig>::prop`) of a class with hidden constants, in the
    /// specialization the key names. None for any other cell.
    pub(super) fn type_sized_static_width(&mut self, key: &str, prop: &str) -> Option<(u32, bool)> {
        if self.sizing_class_type {
            return None;
        }
        let head = key.rsplit_once("::").map_or(key, |(h, _)| h);
        let decl = head.split_once('#').map_or(head, |(d, _)| d);
        let cd = self.module.classes.get(decl)?;
        let ps = cd.properties.get(prop)?;
        let dt = self.class_prop_decl_type(cd, prop)?;
        // `T [1:0]`, whose element no constant stands for.
        let array = matches!(dt, DataType::TypeReference { dimensions, .. }
            if !dimensions.is_empty());
        if ps.is_real
            || !array
                && cd.type_param_names.is_empty()
                && !cd
                    .param_defaults
                    .first()
                    .is_some_and(|(n, _)| is_type_width_const(n))
            || !self.class_type_is_param_sized(decl, dt, 0)
        {
            return None;
        }
        let (dt, signed) = (dt.clone(), ps.is_signed);
        self.in_cell_spec(key, |sim| {
            // `struct packed { T a; }`, with the width of `T`.
            if matches!(dt, DataType::Struct(_)) {
                let class = sim.class_context_stack.last()?.clone()?;
                return u32::try_from(sim.class_decl_bits(&class, &dt, 0)?).ok();
            }
            sim.class_param_sized_width(&dt)
                .or_else(|| sim.bound_type_param_width(&dt).filter(|_| array))
        })
        .map(|w| (w, signed))
    }

    /// §23.9: whether a range of `dt`, the type of a formal of class `cname`, has
    /// the width of a type of the class and also a name that the design's tables
    /// don't answer for there. The constant evaluator reads 0 for one that it
    /// doesn't find, and another module's constant of the same name.
    pub(super) fn misreads_sized_range(&self, cname: &str, dt: &DataType) -> bool {
        let of_class = bare_type_name(dt).and_then(|n| self.class_typedef_target_chain(cname, n));
        let (cname, dt) = of_class.unwrap_or((cname, dt));
        let mut found = false;
        for_each_range_expr(dt, &mut |e| {
            let mut is_sized = false;
            crate::elaborate::for_each_sub_expr(e, &mut |x| {
                is_sized |= Self::plain_ident_name(x).is_some_and(|n| is_type_width_const(&n));
            });
            found |= is_sized
                && (selects_number(e)
                    || !self.reads_are_known(self.writing_class(), e)
                    || !self.class_bound_is_known(cname, e));
        });
        found
    }

    /// Whether the names in the bound `e`, written in class `cname`, mean the
    /// parameters of the class or what the design's tables have under them.
    fn class_bound_is_known(&self, cname: &str, e: &Expression) -> bool {
        let known = |e: &Expression| self.class_bound_is_known(cname, e);
        match &e.kind {
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => known(x),
            ExprKind::Binary { left, right, .. } => known(left) && known(right),
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => known(condition) && known(then_expr) && known(else_expr),
            ExprKind::Index { expr, index } => known(expr) && known(index),
            ExprKind::RangeSelect(d) => known(&d.expr) && known(&d.left) && known(&d.right),
            ExprKind::SystemCall(d) if !is_query(e) => d.args.iter().all(known),
            _ => {
                let is_own = Self::plain_ident_name(e).is_some_and(|n| {
                    let has = |cd: &super::elaborate::ElaboratedClass| {
                        cd.param_defaults.iter().any(|(p, _)| *p == n)
                    };
                    // 64 bits don't have the value of a string.
                    (self.class_up(cname, has)).is_some_and(|cd| {
                        !cd.property_types
                            .get(&n)
                            .is_some_and(|dt| is_wide(&self.module, dt))
                    })
                });
                is_own || self.class_site_reads_design(cname, e)
            }
        }
    }

    /// Run `f` in the class and specialization that the static cell `key`
    /// (`C#<sig>::prop`) belongs to, as one of its static methods would.
    pub(super) fn in_cell_spec<R>(&mut self, key: &str, f: impl FnOnce(&mut Self) -> R) -> R {
        let head = key.rsplit_once("::").map_or(key, |(h, _)| h);
        let (decl, sig) = head.split_once('#').unwrap_or((head, ""));
        let spec = (decl.to_string(), self.canonicalize_spec_sig(decl, sig));
        let saved = self.current_spec.replace(spec);
        self.class_context_stack.push(Some(decl.to_string()));
        self.this_stack.push(None);
        let r = f(self);
        self.this_stack.pop();
        self.class_context_stack.pop();
        self.current_spec = saved;
        r
    }

    /// §20.6.2: `$bits` of the class type `name` in the running method, when
    /// a parameter of the class sizes it.
    pub(super) fn class_type_name_bits_here(&mut self, name: &str) -> Option<Value> {
        let ctx = self.type_width_class_here()?;
        if !self.class_type_name_is_param_sized(&ctx, name, 0) {
            return None;
        }
        self.param_sized_type_bits(&ctx, name)
    }

    /// `class_type_name_bits_here` for a type of class `ctx` that a parameter
    /// sizes. None when it has no fixed width.
    fn param_sized_type_bits(&mut self, ctx: &str, name: &str) -> Option<Value> {
        self.sized_in_running_class(ctx, |sim, cls| sim.named_class_type_bits(cls, name, 0))
    }

    /// The same for a type written out whose ranges query a class type
    /// (`$bits(logic [$bits(T):0])`).
    pub(super) fn class_type_literal_bits_here(&mut self, dt: &DataType) -> Option<Value> {
        let ctx = self.type_width_class_here()?;
        let mut queries = false;
        for_each_range_expr(dt, &mut |e| queries |= queries_type(e));
        if !queries || !self.class_type_is_param_sized(&ctx, dt, 0) {
            return None;
        }
        self.sized_in_running_class(&ctx, |sim, cls| sim.class_decl_bits(cls, dt, 0))
    }

    /// The class whose method is running, in a design with hidden constants.
    fn type_width_class_here(&self) -> Option<String> {
        if !self.has_type_width_consts {
            return None;
        }
        self.class_context_stack.last()?.clone()
    }

    /// The width `f` finds in class `ctx`, whose method is running, under the
    /// specialization in force there.
    fn sized_in_running_class(
        &mut self,
        ctx: &str,
        f: impl FnOnce(&mut Self, &str) -> Option<u64>,
    ) -> Option<Value> {
        let cls = self.class_entity(ctx).to_string();
        // No specialization is active in a method of a class without
        // parameters that extends one: the object's own names it.
        let spec = match &self.current_spec {
            Some((b, _)) if self.class_is_a(self.class_entity(b), &cls) => None,
            _ => self.object_class_spec(&cls),
        };
        let spec = spec.unwrap_or_else(|| self.spec_of_class(&cls));
        self.sized_in_spec(&cls, spec, f)
            .map(|w| Value::from_u64(w, 32))
    }

    /// Run `f` in class `cls` under `spec`, with no object and no locals.
    fn sized_in_spec<R>(
        &mut self,
        cls: &str,
        spec: (String, String),
        f: impl FnOnce(&mut Self, &str) -> R,
    ) -> R {
        let sizing = std::mem::replace(&mut self.sizing_class_type, true);
        let saved = self.current_spec.replace(spec);
        let frame = self.take_pooled_frame();
        self.class_context_stack.push(Some(cls.to_string()));
        self.this_stack.push(None);
        self.push_local_frame(frame);
        let r = f(self, cls);
        self.pop_local_frame();
        self.this_stack.pop();
        self.class_context_stack.pop();
        self.current_spec = saved;
        self.sizing_class_type = sizing;
        r
    }

    /// The specialization of `cls` that the running object is built from.
    pub(super) fn object_class_spec(&self, cls: &str) -> Option<(String, String)> {
        let this = self.this_stack.last().copied().flatten()?;
        let inst = self.heap.get(this)?.as_ref()?;
        let leaf = inst.class_name.as_str();
        let sig = match inst.spec() {
            Some((b, sig)) => self.ancestor_spec(self.class_entity(b), sig, cls)?,
            None => match self.bound_instance_spec(inst) {
                Some((b, sig)) => self.ancestor_spec(&b, &sig, cls)?,
                None => self.static_receiver_spec(leaf, cls)?.1,
            },
        };
        Some((cls.to_string(), self.canonicalize_spec_sig(cls, &sig)))
    }

    /// The width of the type parameter `dt` names when it is bound to such a
    /// type as `spec_scoped_type_bits` sizes.
    pub(super) fn scoped_binding_width(&mut self, dt: &DataType) -> Option<u32> {
        if !self.has_type_width_consts {
            return None;
        }
        let b = self.resolve_type_param_binding(bare_type_name(dt)?)?;
        self.spec_scoped_type_bits(b.trim())
    }

    /// The width of a type written `C#(<args>)::<name>`, where a parameter of
    /// `C` sizes the class typedef `name` through a hidden constant.
    pub(super) fn spec_scoped_type_bits(&mut self, text: &str) -> Option<u32> {
        if !self.has_type_width_consts {
            return None;
        }
        let (head, td) = text.rsplit_once("::")?;
        let (base, args) = head.split_once("#(")?;
        let (base, args) = (base.trim(), args.trim().strip_suffix(')')?);
        // A class of a package is under its bare name unless that is taken.
        let base = if self.module.classes.contains_key(base) {
            base
        } else {
            base.rsplit("::").next()?
        };
        // A name several classes declare is qualified in their tables.
        let own = format!("::{td}");
        let named = |cd: &super::elaborate::ElaboratedClass| {
            let mut keys = cd.typedef_targets.keys();
            keys.find(|k| *k == td || k.ends_with(&own)).cloned()
        };
        let td = named(self.class_up(base, |cd| named(cd).is_some())?)?;
        if !self.class_type_name_is_param_sized(base, &td, 0) {
            return None;
        }
        let cls = self.class_entity(base).to_string();
        let spec = (cls.clone(), self.canonicalize_spec_sig(&cls, args));
        let w = self.sized_in_spec(&cls, spec, |sim, cls| {
            sim.named_class_type_bits(cls, &td, 0)
        })?;
        u32::try_from(w).ok()
    }

    /// The value of a hidden constant: the width of the type name `ty` in
    /// class `cls`, under the specialization of `cls` the active one implies.
    pub(super) fn class_type_bits(&mut self, args: &[Expression]) -> Value {
        let name = |i: usize| match args.get(i).map(|a| &a.kind) {
            Some(ExprKind::Ident(h)) => h.path.first().map(|s| s.name.name.clone()),
            _ => None,
        };
        let (Some(ty), Some(cls)) = (name(0), name(1)) else {
            return Value::from_u64(1, 32);
        };
        let spec = self.spec_of_class(&cls);
        let mut v = self.sized_in_spec(&cls, spec, |sim, cls| {
            match sim.named_class_type_bits(cls, &ty, 0) {
                Some(w) => Value::from_u64(w, 32),
                None => {
                    let of = vec![super::vpi_model::ident_expr(&ty)];
                    sim.eval_expr(&system_call("$bits", of))
                }
            }
        });
        // An `int` constant: `[$bits(T)-9:0]` may have a negative bound.
        v.is_signed = true;
        v
    }

    /// Whether `dt` is the bare name of some class's type parameter.
    pub(super) fn names_type_param(&self, dt: &DataType) -> bool {
        matches!(dt, DataType::TypeReference { name, dimensions, .. }
            if dimensions.is_empty()
                && !name.has_scope()
                && self.class_member_names().params.contains(&name.name.name))
    }

    /// Whether an unsigned actual of `width` bits needs one more to stay
    /// positive in a signed formal of the running method of `cname`: its type
    /// parameter `dt` is bound to a wider vector, or one of unknown bounds.
    pub(super) fn needs_sign_bit(&self, cname: &str, dt: &DataType, width: u32) -> bool {
        let Some(name) = bare_type_name(dt) else {
            return false;
        };
        self.type_param_concrete_in(dt, cname).is_some_and(|b| {
            let b = b.trim();
            let kind = b.split([' ', '[']).next();
            // A nested class can write the bounds as `['d8:'d0]`.
            matches!(kind, Some("bit" | "logic" | "reg"))
                && b.contains('[')
                && (self.type_arg_is_unplaced(cname, name, b)
                    || vector_fragment_width(&b.replace("'d", "")).is_none_or(|w| width < w))
        })
    }

    /// §8.25: the width, sign and value set of the integral type that the type
    /// parameter `dt` names, directly or through a typedef of the class, is
    /// bound to in the running code.
    pub(super) fn type_param_shape_here(&mut self, dt: &DataType) -> Option<(u32, bool, bool)> {
        if self.runs_open() {
            return None;
        }
        let ctx = self.class_context_stack.last()?.as_deref()?;
        let (owner, target) = if self.names_type_param(dt) {
            (ctx, dt)
        } else {
            self.class_typedef_target_chain(ctx, bare_type_name(dt)?)?
        };
        let b = self.type_param_concrete_in(target, owner)?;
        let b = b.trim();
        if self.type_arg_is_unplaced(owner, bare_type_name(target)?, b) {
            return None;
        }
        if let Some(dt) = self.bound_typedef_dt(b) {
            let types = &self.module.typedef_types;
            let resolved = super::elaborate::resolve_typedef_chain(&dt, types);
            let (w, signed) = match resolved {
                // An unpacked one is bound member by member.
                DataType::Struct(s) if s.packed => (
                    self.concrete_type_width(b)?,
                    s.signing == Some(Signing::Signed),
                ),
                _ => self.scalar_formal_integral(&dt)?,
            };
            let two_state = super::elaborate::is_type_two_state_resolved(&dt, types);
            return Some((w, signed, two_state));
        }
        if matches!(b, "string" | "real" | "realtime" | "shortreal") {
            return None;
        }
        let w = atom_type_keyword_width(b)
            .or_else(|| self.spec_scoped_type_bits(b))
            .or_else(|| self.concrete_type_width(b))?;
        let signed = self.concrete_type_signed(b).unwrap_or(false);
        Some((w, signed, self.concrete_type_two_state(b)))
    }

    /// The width of the type that the running object binds to the type
    /// parameter `dt` names. The active specialization of an `inner #(X)`
    /// being built by an `outer #(type X)` still says `X`.
    pub(super) fn object_type_param_width(&self, dt: &DataType) -> Option<u32> {
        let DataType::TypeReference { name, .. } = dt else {
            return None;
        };
        let this = self.this_stack.last().copied().flatten()?;
        let inst = self.heap.get(this)?.as_ref()?;
        let bound = inst.type_bindings().get(&name.name.name)?.trim();
        atom_type_keyword_width(bound).or_else(|| self.concrete_type_width(bound))
    }

    /// Whether class `cname` or one it extends has a hidden constant.
    pub(super) fn class_has_type_width_const(&self, cname: &str) -> bool {
        self.has_type_width_consts
            && self
                .class_up(cname, |cd| {
                    cd.param_defaults
                        .first()
                        .is_some_and(|(n, _)| is_type_width_const(n))
                })
                .is_some()
    }

    /// `expr_to_spec_fragment` that also spells a type named in a package or
    /// class scope (`pk::word_t`).
    pub(super) fn scoped_type_arg_fragment(&self, e: &Expression) -> Option<String> {
        if let ExprKind::NamedArg(d) = &e.kind
            && let Some(x) = &d.expr
        {
            let x = self.scoped_type_arg_fragment(x)?;
            return Some(format!(".{}({x})", d.name.name));
        }
        self.expr_to_spec_fragment(e)
            .or_else(|| self.fold_enclosing_param_expr(e))
            .or_else(|| Self::expr_scoped_chain_key(e))
    }

    /// §8.25: the parameter that `e`, the argument number `at` of `class`, sets and a
    /// literal for its value. None for a type and for an unknown value.
    pub(super) fn constant_arg_at(
        &mut self,
        class: &super::elaborate::ElaboratedClass,
        at: usize,
        e: &Expression,
    ) -> Option<(String, Expression)> {
        let (param, value) = match &e.kind {
            ExprKind::NamedArg(d) => (&d.name.name, d.expr.as_deref()?),
            _ => (class.param_order.get(at)?, e),
        };
        if class.type_param_names.contains(param) {
            return None;
        }
        Some((param.clone(), self.constant_arg(class, param, value)?))
    }

    /// `text` with each `$bits(T)` of a type parameter of the running code, or
    /// of a type written out, replaced by its width; None when it has none.
    pub(super) fn subst_type_param_bits(&self, text: &str) -> Option<String> {
        if text.contains(TYPE_WIDTH_PREFIX) {
            return self.subst_hidden_bits(text);
        }
        if !text.contains("$bits(") {
            return None;
        }
        let mut parts = text.split("$bits(");
        let mut out = parts.next()?.to_string();
        for part in parts {
            let (name, rest) = part.split_once(')')?;
            let bound = self.resolve_type_param_binding(name.trim());
            let array = bound.as_deref().unwrap_or(name).trim().to_string();
            let class = self.writing_class().filter(|_| bound.is_none());
            let elements = self.typedef_elements(class, &array)?;
            let instance = class.and_then(|class| self.typedef_bits(class, &array));
            let bound = match self.writing_class() {
                // The design has one width of a typedef that a parameter sizes.
                Some(class)
                    if bound.is_none()
                        && self.class_type_name_is_param_sized(class, name.trim(), 0) =>
                {
                    let (_, dt) = self.class_typedef_target_chain(class, name.trim())?;
                    let text = crate::elaborate::data_type_to_spec_fragment(dt)?;
                    let bits = self.fold_vector_frag_ranges(&text);
                    let bits = bits.or_else(|| self.resolve_type_param_binding(&text));
                    Some(bits.or_else(|| atom_type_keyword_width(&text).map(|_| text))?)
                }
                _ => bound,
            };
            let b = bound.as_deref().unwrap_or(name).trim();
            let bits = match instance {
                Some(bits) => u64::try_from(bits?).ok(),
                None => {
                    let w = atom_type_keyword_width(b).or_else(|| self.concrete_type_width(b))?;
                    elements.checked_mul(w.into())
                }
            };
            out.push_str(&bits?.to_string());
            out.push_str(rest);
        }
        Some(out)
    }

    /// §7.4.2: how many elements the unpacked dimensions of the typedef `name`
    /// give it, 1 without any. `class`: whose typedefs come before the design's.
    /// None when a size isn't known.
    fn typedef_elements(&self, class: Option<&str>, name: &str) -> Option<u64> {
        let owner = class.and_then(|class| self.class_type_owner(class, name));
        let tables = owner.map_or(&self.module.typedef_unpacked_dims, |cd| {
            &cd.typedef_unpacked_dims
        });
        let folded = |text: String| -> Option<i64> {
            let text = self.fold_const_spec_text(&text).unwrap_or(text);
            text.trim().parse().ok()
        };
        let number = |e: &Expression| {
            let text = self.fold_enclosing_param_expr(e);
            folded(text.or_else(|| self.scoped_type_arg_fragment(e))?)
        };
        let mut sizes = tables.get(name).into_iter().flatten().map(|d| match d {
            UnpackedDimension::Range { left, right, .. } => {
                number(left)?.abs_diff(number(right)?).checked_add(1)
            }
            UnpackedDimension::Expression { expr, .. } => u64::try_from(number(expr)?).ok(),
            // `[N]`, which the parser takes for an index type.
            UnpackedDimension::Associative {
                data_type: Some(dt),
                ..
            } => {
                let value = folded(self.substitute_spec_params(bare_type_name(dt)?));
                u64::try_from(value?).ok()
            }
            _ => None,
        });
        sizes.try_fold(1u64, |n, size| n.checked_mul(size?))
    }

    /// `text`, from a typedef of the running class, with each hidden constant
    /// that stands for the width of a type parameter (`$bits_3`) as a number.
    fn subst_hidden_bits(&self, text: &str) -> Option<String> {
        let class = self.class_context_stack.last()?.as_deref()?;
        let mut parts = text.split(TYPE_WIDTH_PREFIX);
        let mut out = parts.next()?.to_string();
        for part in parts {
            let end = part.find(|c: char| !c.is_ascii_digit());
            let (number, rest) = part.split_at(end.unwrap_or(part.len()));
            let name = format!("{TYPE_WIDTH_PREFIX}{number}");
            let init = |cd: &super::elaborate::ElaboratedClass| {
                let row = cd.param_defaults.iter().find(|(n, _)| *n == name);
                row.and_then(|(_, init)| init.clone())
            };
            let init = init(self.class_up(class, |cd| init(cd).is_some())?)?;
            let ExprKind::SystemCall(call) = &init.kind else {
                return None;
            };
            let [ty, decl] = call.args.as_slice() else {
                return None;
            };
            let (ty, decl) = (Self::plain_ident_name(ty)?, Self::plain_ident_name(decl)?);
            let owner = self.class_type_owner(class, &ty)?;
            if self.class_entity(&owner.name) != decl || !owner.type_param_names.contains(&ty) {
                return None;
            }
            let bound = self.resolve_type_param_binding(&ty)?;
            let b = bound.trim();
            let w = atom_type_keyword_width(b).or_else(|| self.width_here(b))?;
            out.push_str(&w.to_string());
            out.push_str(rest);
        }
        Some(out)
    }

    /// §8.13, §8.25: argument `i` of the base class `parent`, written `text`
    /// with a `$bits(T)` (`extends box #(T, $bits(T))`), for an object of the
    /// class and specialization `leaf`.
    pub(super) fn extends_bits_arg(
        &self,
        leaf: (&str, Option<&(String, String)>),
        parent: &str,
        i: usize,
        text: &str,
    ) -> Option<i64> {
        if !text.contains("$bits(") {
            return None;
        }
        let sig = match leaf.1 {
            Some((base, sig)) => self.ancestor_spec(base, sig, parent)?,
            None => self.static_receiver_spec(leaf.0, parent)?.1,
        };
        Self::spec_arg_at(&sig, i)?.trim().parse().ok()
    }

    /// §8.13, §23.9: the value parameters of the class whose method runs, when
    /// a class derived from it, which the object is, has one of the same name:
    /// the object has the value of that one only. It has the others.
    pub(super) fn hidden_value_params(&mut self) -> Option<HashMap<String, Value>> {
        let class = self.class_context_stack.last()?.as_ref()?;
        let object = self.this_stack.last().copied().flatten()?;
        let object = self.heap.get(object)?.as_ref()?.class_name.as_str();
        if object == class.as_str() {
            return None;
        }
        let own = &self.module.classes.get(class)?.param_order;
        let mut hidden: Vec<String> = Vec::new();
        let mut below = self.module.classes.get(object)?;
        for _ in 0..64 {
            if below.name == *class {
                break;
            }
            let same = below.param_order.iter().filter(|p| own.contains(p));
            hidden.extend(same.cloned());
            below = self.module.classes.get(below.extends.as_deref()?)?;
        }
        if hidden.is_empty() {
            return None;
        }
        let mut values = self.enclosing_value_params()?;
        values.retain(|p, _| hidden.contains(p));
        Some(values)
    }

    /// §8.25, §6.20: the arguments `args` of a class that class code builds,
    /// with the bounds of a vector type among them (`box #(logic [W-1:0])`)
    /// and a `$bits(T)` as the running specialization makes them. None when
    /// none changes. An argument that is a parameter alone stays: it names a
    /// specialization as it is, see `put_hidden_values`. Outside a class, only
    /// bounds without a name are made: a name can be another module's.
    pub(super) fn folded_type_args(&mut self, args: &[Expression]) -> Option<Vec<Expression>> {
        let in_class = self.class_context_stack.last().is_some_and(Option::is_some);
        let hidden = self.hidden_value_params().unwrap_or_default();
        let mut out: Option<Vec<Expression>> = None;
        for (i, a) in args.iter().enumerate() {
            let written = match &a.kind {
                ExprKind::NamedArg(d) => d.expr.as_deref().unwrap_or(a),
                _ => a,
            };
            if let ExprKind::Specialization(d) = &written.kind
                && let Some(base) =
                    Self::flatten_member_path(&d.base).and_then(|p| p.last().cloned())
                && let Some(text) = self.settled_spec_text(&base, &d.type_args_text)
            {
                let mut folded = a.clone();
                if let ExprKind::Specialization(d) = &mut arg_expr_mut(&mut folded).kind {
                    d.type_args_text = text;
                }
                out.get_or_insert_with(|| args.to_vec())[i] = folded;
                continue;
            }
            let open_vector = matches!(&written.kind, ExprKind::TypeLiteral(dt)
                if matches!(**dt, DataType::IntegerVector { .. }) && !width_is_literal(dt));
            if !in_class {
                let mut names = Vec::new();
                Self::arg_names(written, &mut names);
                // §20.6.2: the type in a `$bits` can have one as well.
                let mut has_query = false;
                if let ExprKind::TypeLiteral(dt) = &written.kind {
                    for_each_range_expr(dt, &mut |e| has_query |= queries_type(e));
                }
                if !names.is_empty() || has_query {
                    continue;
                }
            }
            if !open_vector && !queries_type(written) {
                if hidden.is_empty() || matches!(written.kind, ExprKind::Ident(_)) {
                    continue;
                }
                let mut folded = a.clone();
                if Self::put_constants(arg_expr_mut(&mut folded), &hidden) {
                    out.get_or_insert_with(|| args.to_vec())[i] = folded;
                }
                continue;
            }
            let mut folded = a.clone();
            let arg = arg_expr_mut(&mut folded);
            if queries_type(arg)
                && let v = self.eval_expr(arg)
                && (v.is_signed && v.width == 32)
                && let Some(n) = v.to_i64()
            {
                *arg = int_expr(n);
                out.get_or_insert_with(|| args.to_vec())[i] = folded;
                continue;
            }
            let ExprKind::TypeLiteral(dt) = &mut arg.kind else {
                continue;
            };
            let DataType::IntegerVector { dimensions, .. } = &mut **dt else {
                continue;
            };
            let known = dimensions.iter_mut().all(|d| {
                let PackedDimension::Range { left, right, .. } = d else {
                    return false;
                };
                for e in [left, right] {
                    Self::put_constants(e, &hidden);
                    let Some(n) = self.bound_value(e) else {
                        return false;
                    };
                    **e = int_expr(n);
                }
                true
            });
            if known {
                out.get_or_insert_with(|| args.to_vec())[i] = folded;
            }
        }
        out
    }

    /// §8.25: the arguments `text` of `class` within a type argument, with the value of
    /// each call and concatenation for it (`box #(f(W))`): another class, which takes
    /// the type, has another `W`. None when there is none.
    fn settled_spec_text(&mut self, class: &str, text: &str) -> Option<String> {
        if !text.contains(['(', '{']) {
            return None;
        }
        let class = self.module.classes.get(class)?.clone();
        let mut is_settled = false;
        let mut args = Vec::new();
        for (at, arg) in Self::split_spec_args(text).into_iter().enumerate() {
            let (param, value) = match Self::named_spec_arg(&arg) {
                Some((param, value)) => (param.to_string(), value.to_string()),
                None => (class.param_order.get(at)?.clone(), arg.trim().to_string()),
            };
            let settled = if class.type_param_names.contains(&param) {
                self.extract_spec_from_string(&value)
                    .and_then(|(base, sig)| {
                        let sig = self.settled_spec_text(&base, &sig)?;
                        Some(format!("{base}#({sig})"))
                    })
            } else {
                self.settled_value_text(&class, &param, &value)
            };
            is_settled |= settled.is_some();
            args.push(format!(".{param}({})", settled.unwrap_or(value)));
        }
        is_settled.then(|| args.join(","))
    }

    /// The value, as text, of the call or concatenation `text` for `param` of `class`.
    fn settled_value_text(
        &mut self,
        class: &super::elaborate::ElaboratedClass,
        param: &str,
        text: &str,
    ) -> Option<String> {
        if !text.contains(['(', '{']) || self.fold_const_spec_frag(text, true).is_some() {
            return None;
        }
        let parsed = self
            .spec_expr_parse_cache
            .borrow()
            .get(text)
            .cloned()
            .flatten();
        let e = parsed.or_else(|| {
            let e = Self::parse_spec_arg_expr(text);
            self.spec_expr_parse_cache
                .borrow_mut()
                .insert(text.to_string(), e.clone());
            e
        })?;
        let value = self.constant_arg(class, param, &e)?;
        self.expr_to_spec_fragment(&value)
    }

    /// The value of the bound `e` for the running code. None when it is not
    /// certain.
    fn bound_value(&mut self, e: &Expression) -> Option<i64> {
        let class = self.writing_class().map(str::to_string);
        let mut e = e.clone();
        if !self.put_text_order(class.as_deref(), &mut e) {
            return None;
        }
        let outer = self.bound_depth.replace(self.in_function_depth);
        let value = value_of(e, &mut |e| {
            if self.loses_argument(e, true) || !self.reads_are_known(class.as_deref(), e) {
                return None;
            }
            if let Some(class) = &class
                && !self.types_are_bare(class, e)
            {
                return None;
            }
            if let Some(name) = queried_in_scope(e)
                && let Some(bits) = self.typedef_bits(class.as_deref().unwrap_or_default(), &name)
            {
                return bits.map(integer);
            }
            if let (Some(class), Some(name)) = (&class, queried_type(e)) {
                if self.class_type_name_is_param_sized(class, name, 0) {
                    let bits = self.param_sized_type_bits(class, name)?;
                    return bits.to_i64().map(integer);
                }
                if let Some(bits) = self.typedef_bits(class, name) {
                    return bits.map(integer);
                }
            }
            Some(self.eval_expr(e))
        });
        self.bound_depth = outer;
        value
    }

    /// Whether a run reads the types that `e`, written in `class`, names in a cast,
    /// a query or a type written out: the evaluator has only their bare names.
    pub(super) fn types_are_bare(&self, class: &str, e: &Expression) -> bool {
        !names_type(e, &|name| {
            let key = (class.to_string(), name.to_string());
            let mut known = self.bare_typedefs.borrow_mut();
            !*known.entry(key).or_insert_with(|| {
                self.class_type_owner(class, name).is_some()
                    || typedef_is_bare(&self.module, self.typedef_keys(), class, name)
            })
        })
    }

    /// The typedefs of the design by name, collected at the first use.
    fn typedef_keys(&self) -> &TypedefKeys {
        let keys = || TypedefKeys::new(&self.module);
        self.typedef_keys_of.get_or_init(keys)
    }

    /// The function of the same name. Also for a typedef that `class` declares, but
    /// for none that a parameter sizes.
    pub(super) fn typedef_bits(&self, class: &str, name: &str) -> Option<Option<i64>> {
        let key = (class.to_string(), name.to_string());
        if let Some(bits) = self.typedef_bits_of.borrow().get(&key) {
            return *bits;
        }
        let bits = match self.class_type_owner(class, name) {
            None => typedef_bits(&self.module, self.typedef_keys(), class, name),
            Some(cd) => {
                let is_open = cd.type_param_names.iter().any(|t| t == name)
                    || self.class_type_name_is_param_sized(class, name, 0);
                let own = format!("{}::{name}", cd.name);
                (!is_open).then(|| typedef_bits(&self.module, self.typedef_keys(), class, &own))?
            }
        };
        self.typedef_bits_of.borrow_mut().insert(key, bits);
        bits
    }

    /// The function of the same name, for the bound `e` written in `class`.
    pub(super) fn put_text_order(&self, class: Option<&str>, e: &mut Expression) -> bool {
        put_text_order(e, &|name| {
            let mut classes: Vec<&super::elaborate::ElaboratedClass> = Vec::new();
            let mut cur = class.and_then(|class| self.module.classes.get(class));
            while let Some(cd) = cur.filter(|_| classes.len() < 64) {
                classes.push(cd);
                cur = (cd.extends.as_ref()).and_then(|base| self.module.classes.get(base));
            }
            text_of(&self.module, &classes, name)
        })
    }

    /// §13.4.3: whether elaboration evaluates the functions that `e` calls, written in
    /// `at`, a class or a declaration.
    pub(super) fn calls_are_known(&self, at: &str, e: &Expression) -> bool {
        !self.unread().is_called_in(&|| self.scopes_at(at), e)
    }

    /// The names that elaboration doesn't read as they are declared.
    fn unread(&self) -> &Unread {
        (self.unread_names).get_or_init(|| Unread::new(&self.module))
    }

    /// Whether a run reads what the bound `e` of an argument selects and calls as its scope
    /// has it, which is `at`, a class or a declaration.
    pub(super) fn reads_are_known(&self, at: Option<&str>, e: &Expression) -> bool {
        self.selects_are_known(e) && !self.has_misread_name(at, e)
    }

    /// Whether a run knows the ranges of what the bound `e` selects from.
    pub(super) fn selects_are_known(&self, e: &Expression) -> bool {
        let ranges = || SelectRanges::new(&self.module);
        let ranges = self.select_ranges.get_or_init(ranges);
        ranges.are_known(e)
            && !ranges.reads_struct(e)
            && (self.known_calls).are_known(&self.module, ranges, self.typedef_keys(), e)
    }

    /// Whether elaboration has another value for a name in `e`, written in `at`.
    pub(super) fn has_misread_name(&self, at: Option<&str>, e: &Expression) -> bool {
        let scopes = || at.map(|at| self.scopes_at(at)).unwrap_or_default();
        self.unread().is_in(&scopes, e)
    }

    /// The same for the bound `e` of a type parameter's default in `class`, apart from the
    /// class's parameters: each object has its own values of those.
    pub(super) fn default_has_misread_name(&self, class: &str, e: &Expression) -> bool {
        let is_param = |name: &str| {
            let cd = self.module.classes.get(class);
            let classes = cd.map_or(Vec::new(), |cd| classes_seen(&self.module, cd));
            let mut params = classes.iter().flat_map(|cd| &cd.param_order);
            params.any(|param| param == name)
        };
        let scopes = || self.scopes_at(class);
        self.unread().is_in_apart_from(&is_param, &scopes, e)
    }

    /// §8.13, §23.9: in the arguments `args` that class code gives the
    /// parameters of `class`, the value of each `hidden_value_params` for its
    /// name.
    pub(super) fn put_hidden_values(
        &mut self,
        class: &super::elaborate::ElaboratedClass,
        args: &mut HashMap<String, Expression>,
    ) {
        let names = |e: &Expression| matches!(e.kind, ExprKind::Ident(_));
        if !args.values().any(names) {
            return;
        }
        let Some(hidden) = self.hidden_value_params() else {
            return;
        };
        for (param, e) in args {
            if !class.type_param_names.contains(param) {
                Self::put_values(e, &hidden, is_string_param(class, param));
            }
        }
    }

    /// The class argument `.param(value)`.
    pub(super) fn named_arg(param: String, value: Expression) -> Expression {
        let span = value.span;
        let name = crate::ast::Identifier { name: param, span };
        let expr = Some(Box::new(value));
        let arg = Box::new(NamedArgData { name, expr });
        Expression::new(ExprKind::NamedArg(arg), span)
    }

    /// The specialization arguments `sig` with each one that names a type
    /// parameter of the running code replaced by its binding: `box #(U)` in
    /// a method of `holder #(type U)`.
    pub(super) fn bind_type_args_here(&self, sig: &str) -> String {
        let args = Self::split_spec_args(sig);
        let bound: Vec<Option<String>> = args
            .iter()
            .map(|a| match Self::named_spec_arg(a.trim()) {
                Some((n, v)) => self.bind_type_here(v.trim()).map(|b| format!(".{n}({b})")),
                None => self.bind_type_here(a.trim()),
            })
            .collect();
        if bound.iter().all(Option::is_none) {
            return sig.to_string();
        }
        args.iter()
            .zip(bound)
            .map(|(a, b)| b.unwrap_or_else(|| a.trim().to_string()))
            .collect::<Vec<_>>()
            .join(",")
    }

    /// The type parameter `text` of the running code as it is bound, or the type `virtual
    /// bus_if #(U)` with the arguments that are one (§25.9). None for another type.
    fn bind_type_here(&self, text: &str) -> Option<String> {
        if let Some(bound) = self.resolve_type_param_binding(text) {
            return Some(bound);
        }
        let (name, args, modport) = self.parse_vif_frag(text)?;
        let args = args.join(",");
        let bound = self.bind_type_args_here(&args);
        let modport = modport.map(|m| format!(".{m}")).unwrap_or_default();
        (bound != args).then(|| format!("virtual {name}#({bound}){modport}"))
    }

    /// The specialization of `cls` in force: the active one, the one the
    /// active one or the executing class binds `cls` to through `extends`,
    /// else the default.
    pub(super) fn spec_of_class(&self, cls: &str) -> (String, String) {
        let canon = |sig: &str| (cls.to_string(), self.canonicalize_spec_sig(cls, sig));
        if let Some((b, sig)) = &self.current_spec {
            if self.class_entity(b) == cls {
                return (cls.to_string(), sig.clone());
            }
            if self.class_extends(b, cls)
                && let Some(s) = self.ancestor_spec(b, sig, cls)
            {
                return canon(&s);
            }
        }
        if let Some(Some(ctx)) = self.class_context_stack.last()
            && ctx != cls
            && self.class_extends(ctx, cls)
            && let Some(s) = self.static_receiver_spec(ctx, cls)
        {
            return s;
        }
        canon("")
    }

    /// The width of the type `ty` names in class `cls`, whose specialization
    /// is active: a type parameter's binding, or a class typedef's target.
    fn named_class_type_bits(&mut self, cls: &str, ty: &str, depth: u32) -> Option<u64> {
        let cd = self.class_type_owner(cls, ty)?;
        let is_param = cd.type_param_names.iter().any(|t| t == ty);
        let owner = self.class_entity(&cd.name).to_string();
        let target = cd.typedef_targets.get(ty).filter(|_| !is_param).cloned();
        let dims = cd.typedef_unpacked_dims.get(ty).filter(|_| !is_param);
        let dims = dims.cloned().unwrap_or_default();
        // An inherited type is sized in the class that declares it.
        let inherited = (owner != cls).then(|| self.spec_of_class(&owner));
        let entered = inherited.is_some();
        let saved = if entered {
            self.class_context_stack.push(Some(owner.clone()));
            std::mem::replace(&mut self.current_spec, inherited)
        } else {
            None
        };
        let mut w = match target {
            Some(t) => self.class_decl_bits(&owner, &t, depth + 1),
            None => self.type_param_bits(&owner, ty, depth),
        };
        for d in &dims {
            // §7.4.2: `[4]` has as many elements as `[0:3]`.
            let size = match d {
                UnpackedDimension::Range { left, right, .. } => {
                    let bounds = [left, right].map(|e| self.eval_expr(e).to_i64());
                    match bounds {
                        [Some(l), Some(r)] => l.abs_diff(r).checked_add(1),
                        _ => None,
                    }
                }
                UnpackedDimension::Expression { expr, .. } => self.eval_expr(expr).to_u64(),
                _ => None,
            };
            w = w.zip(size).and_then(|(w, size)| w.checked_mul(size));
        }
        if entered {
            self.current_spec = saved;
            self.class_context_stack.pop();
        }
        w
    }

    /// The width of the type bound to the type parameter `tp` of `cls`.
    fn type_param_bits(&mut self, cls: &str, tp: &str, depth: u32) -> Option<u64> {
        let span = crate::ast::Span::dummy();
        let as_ref = DataType::TypeReference {
            name: Box::new(crate::ast::types::TypeName {
                scopes: Vec::new(),
                name: crate::ast::Identifier {
                    name: tp.to_string(),
                    span,
                },
                span,
                bound: Default::default(),
            }),
            dimensions: Vec::new(),
            type_args: Vec::new(),
            span,
        };
        // §6.20.2: a default type reads the parameters before it.
        if let Some(d) = self.class_type_param_default(&as_ref) {
            return self.class_decl_bits(cls, &d, depth + 1);
        }
        let b = self.resolve_type_param_binding(tp)?;
        let b = b.trim();
        atom_type_keyword_width(b)
            .or_else(|| self.spec_scoped_type_bits(b))
            .or_else(|| self.width_here(b))
            .map(u64::from)
    }

    /// The width of the declared type `dt` written in class `cls`, whose
    /// specialization is active. None for a type with no fixed width.
    fn class_decl_bits(&mut self, cls: &str, dt: &DataType, depth: u32) -> Option<u64> {
        if depth > 32 {
            return None;
        }
        let (base, dims) = match dt {
            DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
                (1, dimensions)
            }
            DataType::TypeReference {
                name,
                dimensions,
                type_args,
                ..
            } if !name.has_scope() && type_args.is_empty() => {
                let n = &name.name.name;
                let w = if self.class_type_owner(cls, n).is_some() {
                    self.named_class_type_bits(cls, n, depth)?
                } else {
                    u64::from(self.concrete_type_width(n)?)
                };
                (w, dimensions)
            }
            DataType::Struct(su) if su.packed && !su.tagged => {
                let mut w = 0u64;
                for m in &su.members {
                    let mw = self.class_decl_bits(cls, &m.data_type, depth + 1)?;
                    for d in &m.declarators {
                        if !d.dimensions.is_empty() {
                            return None;
                        }
                        w = match su.kind {
                            crate::ast::types::StructUnionKind::Struct => w.checked_add(mw)?,
                            crate::ast::types::StructUnionKind::Union => w.max(mw),
                        };
                    }
                }
                (w, &su.dimensions)
            }
            DataType::Enum(et) => {
                let w = match &et.base_type {
                    Some(b) => self.class_decl_bits(cls, b, depth + 1)?,
                    None => 32,
                };
                (w, &et.dimensions)
            }
            _ => {
                let w = super::elaborate::resolve_type_width(
                    dt,
                    Some(&self.module.parameters),
                    Some(&self.module.typedefs),
                );
                return (w > 0).then_some(u64::from(w));
            }
        };
        let mut w = base;
        for d in dims {
            let PackedDimension::Range { left, right, .. } = d else {
                return None;
            };
            let l = self.eval_expr(left).to_i64()?;
            let r = self.eval_expr(right).to_i64()?;
            w = w.checked_mul(l.abs_diff(r) + 1)?;
        }
        (w > 0 && u32::try_from(w).is_ok()).then_some(w)
    }
}
