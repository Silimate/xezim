//! §6.20.2, §13.4.3: which constant expressions elaboration gives their value. It
//! knows fewer kinds in the range of a type or for an object than for a constant of a
//! module, so each kind of operand counts only where it is known to be read.

use super::bounds::{Named, Text, is_order, operand_text};
use super::unread::{As, Name, Use, each_name, each_type_name};
use super::{
    SelectRanges, TYPE_OPERATOR, TYPE_QUERIES, each_range, leaf, own_value, result_text,
    type_operand, type_text_with, value_text,
};
use std::cell::OnceCell;
use xezim_core::ast::decl::{FunctionDeclaration, ModuleItem, ParameterDeclaration, ParameterKind};
use xezim_core::ast::expr::{ExprKind, Expression, NumberLiteral};
use xezim_core::ast::stmt::{ForInit, Statement, StatementKind};
use xezim_core::ast::types::{DataType, PackedDimension, UnpackedDimension};
use xezim_core::elaborate::{ElaboratedModule, for_each_sub_expr};
use xezim_core::hasher::{HashMap, HashSet};

/// What an expression is evaluated for.
#[derive(Clone, Copy)]
pub(super) enum For<'l> {
    /// A constant of a module or package.
    Constant,
    /// A label of an enum there.
    Label,
    /// A parameter of a module instance.
    Instance,
    /// A range of a type in a package or in a module that another one instantiates.
    Range,
    /// A range of a type in a top module, where the constants after it aren't known.
    TopRange,
    /// The same, or a label, in the compilation unit, which knows no functions then.
    UnitRange,
    /// A parameter or a constant of a class.
    Class,
    /// The argument of a parameter of a class.
    Argument,
    /// A range of a type that a type parameter of a class has. A run reads it, if it
    /// knows what all in it is, and has what elaboration made of it otherwise.
    ArgumentRange,
    /// A range of a type in a class.
    ClassRange,
    /// A label of an enum in a class.
    ClassLabel,
    /// The body of a function with these formals and variables.
    Function(&'l HashSet<&'l str>),
}

/// The names in a declaration.
pub(super) type Uses = HashSet<Use>;

/// What the constants of a name are.
struct Number {
    text: Text,
    /// Whether all have up to 64 bits and aren't negative.
    is_plain: bool,
    /// Whether all have an integer type that is written out.
    is_integer: bool,
}

pub(super) struct Reader<'a> {
    pub(super) elab: &'a ElaboratedModule,
    selects: &'a OnceCell<SelectRanges>,
    numbers: OnceCell<HashMap<&'a str, Number>>,
    instantiated: OnceCell<HashSet<&'a str>>,
    several_widths: OnceCell<HashSet<&'a str>>,
}

/// The functions of bits, which elaboration doesn't call in a function.
const BIT_FUNCTIONS: [&str; 5] = [
    "$countones",
    "$onehot",
    "$onehot0",
    "$isunknown",
    "$countbits",
];

/// The functions of real numbers.
const REAL_FUNCTIONS: [&str; 6] = ["$rtoi", "$itor", "$ceil", "$floor", "$pow", "$sqrt"];

impl<'a> Reader<'a> {
    /// A reader of the constants of `elab`. It collects each set when it first needs it.
    pub(super) fn new(elab: &'a ElaboratedModule, selects: &'a OnceCell<SelectRanges>) -> Self {
        Self {
            elab,
            selects,
            numbers: OnceCell::new(),
            instantiated: OnceCell::new(),
            several_widths: OnceCell::new(),
        }
    }

    /// What the selects in constant expressions are from.
    fn selects(&self) -> &SelectRanges {
        self.selects.get_or_init(|| SelectRanges::new(self.elab))
    }

    /// Whether another module has an instance of `module`.
    pub(super) fn is_instantiated(&self, module: &str) -> bool {
        let modules = || {
            let modules = self.elab.instances.iter();
            modules.map(|i| i.def_name.as_ref()).collect()
        };
        self.instantiated.get_or_init(modules).contains(module)
    }

    /// Whether the types `name` of the module instances, the packages and the compilation
    /// unit differ in width.
    pub(super) fn has_several_widths(&self, name: &str) -> bool {
        let names = || {
            let mut first: HashMap<&str, _> = HashMap::default();
            let mut names = HashSet::default();
            for (key, width) in self.elab.typedefs.iter() {
                let scope = key.rsplit_once("::").map(|(scope, _)| scope);
                let is_around = |scope| scope == "$unit" || self.elab.packages.contains(scope);
                if scope.is_none_or(is_around) && *first.entry(leaf(key)).or_insert(width) != width
                {
                    names.insert(leaf(key));
                }
            }
            names
        };
        self.several_widths.get_or_init(names).contains(name)
    }

    /// Whether elaboration gives `e`, written in a file with `text`, its value for
    /// `by`, if it does so for the names in it, which are added to `uses`.
    pub(super) fn reads(
        &self,
        e: &Expression,
        (by, text): (For<'_>, Option<&str>),
        uses: &mut Uses,
    ) -> bool {
        let mut is_read = true;
        each_name(e, &mut |name| {
            is_read &= !matches!(by, For::ClassLabel);
            uses.insert(name.used(As::Itself));
        });
        for_each_sub_expr(e, &mut |e| {
            is_read &= match source_of(e, text) {
                Some(source) => self.reads_text(source, by, uses),
                None => self.reads_operand(e, by, uses),
            };
        });
        is_read
    }

    /// `reads` for the source `text` of an expression.
    fn reads_text(&self, text: &str, by: For<'_>, uses: &mut Uses) -> bool {
        match parsed(&format!("x = {text}")) {
            Some((_, Some(e))) => self.reads(&e, (by, None), uses),
            _ => false,
        }
    }

    /// `reads` for `e` without the operands in it.
    fn reads_operand(&self, e: &Expression, by: For<'_>, uses: &mut Uses) -> bool {
        let is_constant = matches!(by, For::Constant | For::Label | For::Instance);
        let is_range = matches!(by, For::Range | For::TopRange | For::UnitRange);
        let is_argument = matches!(by, For::ArgumentRange);
        let in_class = is_argument || matches!(by, For::ClassRange | For::ClassLabel);
        let in_unit = matches!(by, For::UnitRange);
        let is_number = |name: &str| {
            let is_plain = |n: &Number| n.is_plain && (n.is_integer || !in_unit);
            is_constant || self.number(name).is_none_or(is_plain)
        };
        match &e.kind {
            ExprKind::Number(_)
            | ExprKind::Paren(_)
            | ExprKind::Unary { .. }
            | ExprKind::Conditional { .. }
            | ExprKind::NamedArg(_) => true,
            ExprKind::Binary { left, right, .. } => {
                let text_of = |name: Named<'_>| match (by, name) {
                    (For::Function(locals), Named::Value(name)) if locals.contains(name) => {
                        Text::Not
                    }
                    _ => self.text_of(name),
                };
                !is_order(e)
                    || [left, right]
                        .map(|e| operand_text(e, &text_of))
                        .contains(&Text::Not)
            }
            // See `As::Member`.
            ExprKind::MemberAccess(_) if matches!(name_of(e), Some(Name::Member(..))) => true,
            ExprKind::Ident(_)
            | ExprKind::MemberAccess(_)
            | ExprKind::Index { .. }
            | ExprKind::RangeSelect(_) => {
                let name = last_name(e);
                let is_own = matches!(by, For::Function(locals)
                    if first_name(e).is_some_and(|name| locals.contains(name)));
                if depth(e) > 0
                    && let Some(name) = first_name(e)
                {
                    uses.insert(Name::Plain(name).used(As::Array));
                }
                let is_deep = match depth(e) {
                    0 => false,
                    1 => in_class || in_unit || matches!(by, For::TopRange | For::Argument),
                    _ => !is_constant,
                };
                !is_deep
                    && (is_own || depth(e) == 0 || self.selects().is_known(e))
                    && name.is_none_or(is_number)
            }
            ExprKind::Concatenation(_) | ExprKind::Replication(_) => !is_range && !in_class,
            ExprKind::StringLiteral(_) => is_constant || matches!(by, For::Class | For::Argument),
            ExprKind::AssignmentPattern(_) | ExprKind::TypedPattern { .. } => is_constant,
            ExprKind::Inside(_) | ExprKind::Range(..) => {
                !is_argument && !in_unit && !matches!(by, For::Function(_))
            }
            // §8.23: a member of a class with arguments, which are there as a text.
            ExprKind::Specialization(d) => {
                !in_class
                    && !in_unit
                    && !matches!(by, For::Function(_))
                    && self.reads_arguments(&d.type_args_text, uses)
            }
            ExprKind::TypeLiteral(dt) if is_constant || is_range => {
                self.reads_type(dt, (For::Range, None), uses)
            }
            ExprKind::TypeLiteral(dt) => {
                let mut is_plain = !matches!(**dt, DataType::TypeReference { .. });
                each_range(dt, &mut |left, right| {
                    is_plain &= [left, right].into_iter().all(is_sized_number);
                });
                is_plain
            }
            ExprKind::Call(call) => {
                let name = name_of(&call.func);
                uses.extend(name.map(|name| name.used(As::Call)));
                !in_class
                    && !in_unit
                    && match name {
                        Some(Name::Plain(_)) => true,
                        // §8.10: a function of a class.
                        Some(Name::Scoped(scope, _)) => {
                            matches!(by, For::Constant | For::Instance)
                                || self.elab.packages.contains(scope)
                        }
                        _ => false,
                    }
            }
            ExprKind::SystemCall(call) => match call.name.as_str() {
                "$clog2" | "$signed" | "$unsigned" | "$__xz_size_cast" | "$__xz_type_cast" => true,
                "$__xz_named_cast" => is_range || matches!(by, For::Constant | For::Label),
                "$bits" => {
                    let operand = call.args.first().map(type_operand);
                    // Elaboration looks in fewer places for the `v` of `(v)` or `type(v)`.
                    let inner = operand.and_then(last_name);
                    let inner = inner.filter(|_| call.args.iter().all(|e| name_of(e).is_none()));
                    if let Some(name) = inner {
                        let sizes = [As::Variable, As::Number];
                        uses.extend(sizes.map(|what| Name::Part(name).used(what)));
                    }
                    // §23.9: a class has the type of a module by its bare name.
                    let name = operand.and_then(|e| match &e.kind {
                        ExprKind::TypeLiteral(dt) => match &**dt {
                            DataType::TypeReference { name, .. } => Some(Name::of_type(name)),
                            _ => None,
                        },
                        _ => name_of(e),
                    });
                    let is_other = matches!(by, For::Class | For::Argument)
                        && matches!(name, Some(Name::Plain(name)) if self.has_several_widths(name));
                    !matches!(by, For::Function(_))
                        && !(inner.is_some() && matches!(by, For::Instance))
                        && !is_other
                        && operand.is_some_and(|e| {
                            let is_name = !matches!(&e.kind, ExprKind::TypeLiteral(dt)
                                if !matches!(**dt, DataType::TypeReference { .. }));
                            (is_name || !in_unit) && self.reads_size(e, is_constant, uses)
                        })
                }
                TYPE_OPERATOR => is_constant,
                name if BIT_FUNCTIONS.contains(&name) => {
                    !is_argument && !matches!(by, For::Function(_))
                }
                name if REAL_FUNCTIONS.contains(&name) => {
                    !in_class && !in_unit && !matches!(by, For::TopRange)
                }
                // Only of an array: a vector has none in a package.
                name if TYPE_QUERIES.contains(&name) => {
                    let array = call.args.first();
                    uses.extend(array.and_then(name_of).map(|name| name.used(As::Array)));
                    matches!(by, For::Constant | For::Label)
                        && (array.and_then(last_name))
                            .is_some_and(|name| self.selects().arrays.contains_key(name))
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Whether elaboration knows the `$bits` of `e`. It gives that of an element for an
    /// array type (`name[]`) of an instance.
    fn reads_size(&self, e: &Expression, is_constant: bool, uses: &mut Uses) -> bool {
        let of_size = |name: Name<'_>| {
            let sizes = [As::Array, As::Variable, As::Number];
            sizes.map(|what| name.used(what))
        };
        match &e.kind {
            ExprKind::TypeLiteral(dt) => {
                if let DataType::TypeReference { name, .. } = &**dt {
                    uses.extend(of_size(Name::of_type(name)));
                }
                true
            }
            ExprKind::MemberAccess(m) if matches!(m.expr.kind, ExprKind::Specialization(_)) => true,
            _ if depth(e) > 0 => false,
            _ => name_of(e).is_some_and(|name| {
                uses.extend(of_size(name));
                if !is_constant {
                    uses.insert(name.used(As::Size));
                }
                true
            }),
        }
    }

    /// Whether elaboration knows what the arguments `text` give a class.
    fn reads_arguments(&self, text: &str, uses: &mut Uses) -> bool {
        let Some(DataType::TypeReference { type_args, .. }) = parsed_type(&format!("c #({text})"))
        else {
            return false;
        };
        (type_args.iter()).fold(true, |all, e| self.reads(e, (For::Class, None), uses) & all)
    }

    /// `reads` for the ranges in `dt`.
    pub(super) fn reads_type(
        &self,
        dt: &DataType,
        by: (For<'_>, Option<&str>),
        uses: &mut Uses,
    ) -> bool {
        each_type_name(dt, &mut |name| {
            uses.insert(name.used(As::Itself));
        });
        let mut is_read = !self.has_type_of(dt);
        each_range(dt, &mut |left, right| {
            is_read &= self.reads(left, by, uses) & self.reads(right, by, uses);
        });
        is_read
    }

    /// §6.23: whether `dt` or a member of it is the type of a value (`type(v)`), of which
    /// the parser keeps only the place.
    fn has_type_of(&self, dt: &DataType) -> bool {
        match dt {
            // Its place doesn't say in which file it is.
            DataType::Implicit {
                dimensions, span, ..
            } => {
                let range = span.start as usize..span.end as usize;
                let is_operator = |text: &String| {
                    let rest = text.get(range.clone()).and_then(|t| t.strip_prefix("type"));
                    rest.is_some_and(|t| t.trim_start().starts_with('(') && t.ends_with(')'))
                };
                dimensions.is_empty() && self.elab.source_texts.iter().any(is_operator)
            }
            DataType::Struct(su) => su.members.iter().any(|m| self.has_type_of(&m.data_type)),
            _ => false,
        }
    }

    /// Whether a constant of a class can have the size of `dt`, the default of a type
    /// parameter: elaboration knows no functions for that.
    pub(super) fn is_plain(&self, dt: &DataType) -> bool {
        let mut is_plain = true;
        each_range(dt, &mut |left, right| {
            for e in [left, right] {
                for_each_sub_expr(e, &mut |e| {
                    is_plain &= match &e.kind {
                        ExprKind::Call(_)
                        | ExprKind::SystemCall(_)
                        | ExprKind::Inside(_)
                        | ExprKind::Specialization(_) => false,
                        ExprKind::MemberAccess(_) => match name_of(e) {
                            Some(Name::Scoped(scope, _)) => self.elab.packages.contains(scope),
                            _ => true,
                        },
                        _ => true,
                    };
                });
            }
        });
        is_plain
    }

    /// Whether elaboration gives the bounds in `dims` their values. All are read, also
    /// after one that it doesn't, because `uses` gets the names in them.
    pub(super) fn reads_dimensions(
        &self,
        dims: &[UnpackedDimension],
        by: (For<'_>, Option<&str>),
        uses: &mut Uses,
    ) -> bool {
        dims.iter().fold(true, |all, d| {
            let is_read = match d {
                UnpackedDimension::Range { left, right, .. } => {
                    self.reads(left, by, uses) & self.reads(right, by, uses)
                }
                UnpackedDimension::Expression { expr, .. } => self.reads(expr, by, uses),
                // The parser takes `[N]` and `[K[2:1]]` for an index type.
                UnpackedDimension::Associative {
                    data_type: Some(dt),
                    ..
                } => {
                    let is_select = matches!(&**dt, DataType::TypeReference { dimensions, .. }
                        if !dimensions.is_empty());
                    self.reads_type(dt, by, uses) && !is_select
                }
                _ => true,
            };
            is_read && all
        })
    }

    /// Whether elaboration evaluates a call of `f`, if it does so for the functions and
    /// names in it: one of integers that count from 0, with plain statements.
    pub(super) fn calls(&self, f: &FunctionDeclaration, uses: &mut Uses) -> bool {
        let mut locals: HashSet<&str> = HashSet::default();
        locals.insert(&f.name.name.name);
        locals.extend(f.ports.iter().map(|port| port.name.name.as_str()));
        let mut is_read =
            is_vector(&f.return_type) && self.reads_type(&f.return_type, (For::Range, None), uses);
        for port in &f.ports {
            is_read &= is_vector(&port.data_type)
                && port.dimensions.is_empty()
                && self.reads_type(&port.data_type, (For::Range, None), uses)
                && (port.default.iter()).all(|e| self.reads(e, (For::Range, None), uses));
        }
        is_read
            && f.items
                .iter()
                .all(|s| self.add_locals(s, &mut locals, uses))
            && f.items.iter().all(|s| self.runs(s, &locals, uses))
    }

    /// Add the variables of `s` to `locals`. False when elaboration doesn't know one.
    fn add_locals<'s>(
        &self,
        s: &'s Statement,
        locals: &mut HashSet<&'s str>,
        uses: &mut Uses,
    ) -> bool {
        match &s.kind {
            StatementKind::VarDecl {
                data_type,
                declarators,
                ..
            } => {
                locals.extend(declarators.iter().map(|d| d.name.name.as_str()));
                is_vector(data_type)
                    && declarators.iter().all(|d| d.dimensions.is_empty())
                    && self.reads_type(data_type, (For::Range, None), uses)
            }
            StatementKind::For { init, body, .. } => {
                init.iter().all(|init| match init {
                    ForInit::VarDecl {
                        data_type, name, ..
                    } => {
                        locals.insert(&name.name);
                        matches!(data_type, DataType::IntegerAtom { .. })
                    }
                    ForInit::Assign { .. } => true,
                }) && self.add_locals(body, locals, uses)
            }
            StatementKind::If {
                then_stmt,
                else_stmt,
                ..
            } => {
                self.add_locals(then_stmt, locals, uses)
                    && (else_stmt.iter()).all(|s| self.add_locals(s, locals, uses))
            }
            StatementKind::Case { items, .. } => {
                (items.iter()).all(|item| self.add_locals(&item.stmt, locals, uses))
            }
            StatementKind::While { body, .. } => self.add_locals(body, locals, uses),
            StatementKind::SeqBlock { stmts, .. } => {
                stmts.iter().all(|s| self.add_locals(s, locals, uses))
            }
            _ => true,
        }
    }

    /// Whether elaboration runs the statement `s` of a function with `locals`.
    fn runs(&self, s: &Statement, locals: &HashSet<&str>, uses: &mut Uses) -> bool {
        let by = (For::Function(locals), None);
        match &s.kind {
            StatementKind::Null => true,
            StatementKind::Expr(e) | StatementKind::Return(Some(e)) => self.reads(e, by, uses),
            StatementKind::BlockingAssign { lvalue, rvalue } => {
                depth(lvalue) == 0
                    && first_name(lvalue).is_some_and(|name| locals.contains(name))
                    && self.reads(rvalue, by, uses)
            }
            StatementKind::If {
                condition,
                then_stmt,
                else_stmt,
                ..
            } => {
                self.reads(condition, by, uses)
                    && self.runs(then_stmt, locals, uses)
                    && else_stmt.iter().all(|s| self.runs(s, locals, uses))
            }
            StatementKind::Case { expr, items, .. } => {
                self.reads(expr, by, uses)
                    && items.iter().all(|item| {
                        item.pattern.is_none()
                            && item.guard.is_none()
                            && item.patterns.iter().all(|e| self.reads(e, by, uses))
                            && self.runs(&item.stmt, locals, uses)
                    })
            }
            StatementKind::For {
                init,
                condition,
                step,
                body,
            } => {
                init.iter().all(|init| match init {
                    ForInit::VarDecl { init, .. } => self.reads(init, by, uses),
                    ForInit::Assign { rvalue, .. } => self.reads(rvalue, by, uses),
                }) && condition.iter().all(|e| self.reads(e, by, uses))
                    && step.iter().all(|e| self.steps(e, by, uses))
                    && self.runs(body, locals, uses)
            }
            StatementKind::While { condition, body } => {
                self.reads(condition, by, uses) && self.runs(body, locals, uses)
            }
            StatementKind::SeqBlock { stmts, .. } => {
                stmts.iter().all(|s| self.runs(s, locals, uses))
            }
            StatementKind::VarDecl { declarators, .. } => declarators
                .iter()
                .all(|d| (d.init.iter()).all(|e| self.reads(e, by, uses))),
            _ => false,
        }
    }

    /// Whether elaboration evaluates the step `e` of a loop: what it assigns, or `e`.
    fn steps(&self, e: &Expression, by: (For<'_>, Option<&str>), uses: &mut Uses) -> bool {
        match &e.kind {
            ExprKind::AssignExpr { rvalue, .. } => self.reads(rvalue, by, uses),
            _ => self.reads(e, by, uses),
        }
    }

    /// What the constants of the name `name` have in common.
    fn number(&self, name: &str) -> Option<&Number> {
        self.numbers.get_or_init(|| self.all_numbers()).get(name)
    }

    /// Whether what `name` is in one scope or another is a string.
    fn text_of(&self, name: Named<'_>) -> Text {
        match name {
            Named::Result(name) => result_text(self.elab, name),
            Named::Value(name) | Named::Type(name) | Named::Wide(name) => self
                .number(leaf(name))
                .map_or(Text::Open(None), |number| number.text),
        }
    }

    /// The constants of the design and of its classes, by their names without a scope.
    fn all_numbers(&self) -> HashMap<&'a str, Number> {
        let elab = self.elab;
        let open = Text::Open(None);
        let mut types: HashMap<&str, Vec<&DataType>> = HashMap::default();
        for (key, dt) in elab.typedef_types.iter() {
            types.entry(leaf(key)).or_default().push(dt);
        }
        let mut texts: HashMap<&str, Text> = HashMap::default();
        let mut text_of = |dt: &'a DataType| match dt {
            DataType::TypeReference { name, .. } => {
                *(texts.entry(&name.name.name)).or_insert_with(|| {
                    type_text_with(dt, open, &|name| {
                        types.get(name).cloned().unwrap_or_default()
                    })
                })
            }
            _ => type_text_with(dt, open, &|_| Vec::new()),
        };
        let mut imported: HashMap<&str, Vec<&DataType>> = HashMap::default();
        for (key, dt) in elab.param_decl_types.iter() {
            if key.contains("::") {
                imported.entry(leaf(key)).or_default().push(dt);
            }
        }
        let mut found: HashMap<&'a str, Number> = HashMap::default();
        let mut add = |name: &'a str, number: Number| {
            let all = found.entry(name).or_insert(Number { ..number });
            if all.text != Text::Not || number.text != Text::Not {
                all.text = open;
            }
            all.is_plain &= number.is_plain && all.text == Text::Not;
            all.is_integer &= number.is_integer;
        };
        for (key, value) in &elab.parameters {
            // An array has its elements there too.
            if elab.unpacked_decl_dims.contains_key(key) {
                continue;
            }
            let name = leaf(key);
            let name = name.split('[').next().unwrap_or(name);
            let own = elab.param_decl_types.get(key);
            let others = match own {
                None if name == key => imported.get(name),
                _ => None,
            };
            let types = || own.into_iter().chain(others.into_iter().flatten().copied());
            let is_integer = !value.is_real
                && types().all(|dt| {
                    matches!(
                        dt,
                        DataType::IntegerVector { .. }
                            | DataType::IntegerAtom { .. }
                            | DataType::Implicit { .. }
                    )
                });
            let (mut is_open, mut is_number) = (true, true);
            for text in types().map(&mut text_of) {
                is_open &= matches!(text, Text::Open(_));
                is_number &= text == Text::Not;
            }
            if is_open {
                is_number = value_text(value) == Text::Not;
            }
            let text = if is_number { Text::Not } else { open };
            let is_plain = value.width <= 64 && !value.to_i64().is_some_and(|v| v < 0);
            let number = Number {
                text,
                is_plain,
                is_integer,
            };
            add(name, number);
        }
        for (name, dt) in elab.classes.values().flat_map(|cd| &cd.param_types) {
            let text = text_of(dt);
            add(
                name,
                Number {
                    text,
                    is_plain: true,
                    is_integer: true,
                },
            );
        }
        found
    }
}

/// How many members, elements and ranges `e` takes of what it names.
fn depth(e: &Expression) -> usize {
    match &e.kind {
        ExprKind::Ident(h) => {
            h.path.len() - 1 + h.path.iter().map(|part| part.selects.len()).sum::<usize>()
        }
        ExprKind::MemberAccess(m) if m.scoped => 0,
        ExprKind::MemberAccess(m) => depth(&m.expr) + 1,
        ExprKind::Index { expr, .. } => depth(expr) + 1,
        ExprKind::RangeSelect(d) => depth(&d.expr) + 1,
        ExprKind::Paren(inner) => depth(inner),
        _ => 0,
    }
}

/// The name that `e` takes a part of, without its scope.
fn first_name(e: &Expression) -> Option<&str> {
    match &e.kind {
        ExprKind::Ident(h) => Some(&h.path.first()?.name.name),
        ExprKind::MemberAccess(m) if m.scoped => Some(&m.member.name),
        ExprKind::MemberAccess(m) => first_name(&m.expr),
        ExprKind::Index { expr, .. } | ExprKind::Paren(expr) => first_name(expr),
        ExprKind::RangeSelect(d) => first_name(&d.expr),
        _ => None,
    }
}

/// The name that `e` is, without its scope.
fn last_name(e: &Expression) -> Option<&str> {
    (depth(e) == 0).then(|| first_name(e)).flatten()
}

/// `e` when it is a name.
pub(super) fn name_of(e: &Expression) -> Option<Name<'_>> {
    match &e.kind {
        ExprKind::Ident(h) => Some(Name::of_part(h, h.path.len().checked_sub(1)?)),
        ExprKind::MemberAccess(m) => {
            let name = m.member.name.as_str();
            Some(match scope_of(&m.expr).filter(|_| m.scoped) {
                Some(class) if matches!(m.expr.kind, ExprKind::Specialization(_)) => {
                    Name::Member(class, name)
                }
                Some(scope) => Name::Scoped(scope, name),
                None => Name::Part(name),
            })
        }
        _ => None,
    }
}

/// The class or package that `e` is before a `::`.
fn scope_of(e: &Expression) -> Option<&str> {
    match &e.kind {
        ExprKind::Specialization(d) => scope_of(&d.base),
        _ => last_name(e),
    }
}

/// Whether `dt` is an integer without a name in its type that counts from 0.
fn is_vector(dt: &DataType) -> bool {
    match dt {
        DataType::IntegerAtom { .. } => true,
        DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
            match &dimensions[..] {
                [] => true,
                [PackedDimension::Range { right, .. }] => is_zero(right),
                _ => false,
            }
        }
        _ => false,
    }
}

/// Whether `e` is a number with the value 0.
fn is_zero(e: &Expression) -> bool {
    own_value(e).and_then(|v| v.to_i64()) == Some(0)
}

/// Whether `e` is a number, and no `'0` or `'1`.
fn is_sized_number(e: &Expression) -> bool {
    matches!(&e.kind, ExprKind::Number(n) if !matches!(**n, NumberLiteral::UnbasedUnsized(_)))
}

/// What the number `e` is in the file with `text`, when elaboration put it there for
/// something else: it does so in the typedefs of packages and of the compilation unit
/// before anything else reads them.
fn source_of<'t>(e: &Expression, text: Option<&'t str>) -> Option<&'t str> {
    let ExprKind::Number(_) = &e.kind else {
        return None;
    };
    let source = text?
        .get(e.span.start as usize..e.span.end as usize)?
        .trim();
    let is_literal = source.starts_with(|c: char| c.is_ascii_digit() || c == '\'')
        && source
            .chars()
            .all(|c| c.is_alphanumeric() || " '_.?".contains(c));
    (!is_literal).then_some(source)
}

/// The type that `text` writes.
pub(super) fn parsed_type(text: &str) -> Option<DataType> {
    parsed(&format!("{text} x = 0")).map(|(dt, _)| dt)
}

/// The type and the value of the parameter that `text` declares.
fn parsed(text: &str) -> Option<(DataType, Option<Expression>)> {
    let text = format!("module m; localparam {text}; endmodule");
    let tokens = crate::lexer::Lexer::new(&text).tokenize();
    let mut parser = sv_parser::parse::Parser::new(tokens);
    let parsed = parser.parse_source_text();
    if parser.has_errors() {
        return None;
    }
    let xezim_core::ast::Description::Module(m) = parsed.descriptions.into_iter().next()? else {
        return None;
    };
    m.items.into_iter().find_map(|item| match item {
        ModuleItem::LocalparamDeclaration(ParameterDeclaration {
            kind:
                ParameterKind::Data {
                    data_type,
                    assignments,
                },
            ..
        }) => Some((data_type, assignments.into_iter().next()?.init)),
        _ => None,
    })
}
