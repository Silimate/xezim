//! §13.4.3: the functions that a class argument can call. A run reads some names
//! in the body of a function as another scope has them, and bits of constants
//! counted from 0, so a call counts as known only when nothing of that is in it.

use super::bounds::{Named, Text, is_order, operand_text};
use super::{
    SelectRanges, TYPE_OPERATOR, TypedefKeys, constant_text, each_range, is_named_cast, is_query,
    leaf, selects_number, type_operand, type_text, typedef_sizes, written_name,
};
use std::cell::RefCell;
use xezim_core::ast::decl::{ClassMethodKind, FunctionDeclaration};
use xezim_core::ast::expr::{ExprKind, Expression};
use xezim_core::ast::stmt::{ForInit, Statement, StatementKind};
use xezim_core::ast::types::{DataType, SimpleType, UnpackedDimension};
use xezim_core::elaborate::{
    ElaboratedModule, data_type_to_spec_fragment, for_each_stmt_expr, for_each_sub_expr,
};
use xezim_core::hasher::HashMap;

/// Whether the functions of a name are known, by that.
#[derive(Default)]
pub(crate) struct KnownCalls(RefCell<HashMap<String, bool>>);

/// What a body reads the design with.
struct Body<'a> {
    calls: &'a KnownCalls,
    elab: &'a ElaboratedModule,
    selects: &'a SelectRanges,
    typedefs: &'a TypedefKeys,
    /// The type and the number of unpacked dimensions of each formal and variable.
    /// None for one of two with a name.
    locals: HashMap<&'a str, Option<(&'a DataType, usize)>>,
}

impl KnownCalls {
    /// Whether all functions that `e` calls are known.
    pub(crate) fn are_known(
        &self,
        elab: &ElaboratedModule,
        selects: &SelectRanges,
        typedefs: &TypedefKeys,
        e: &Expression,
    ) -> bool {
        let mut is_known = true;
        for_each_sub_expr(e, &mut |e| {
            if let ExprKind::Call(call) = &e.kind {
                let name = written_name(&call.func).unwrap_or_default();
                is_known &= match name.rsplit_once('.') {
                    // §6.16.1: the length of a string parameter.
                    Some((of, "len")) => {
                        let classes = elab.classes.values();
                        let mut types = classes.filter_map(|cd| cd.param_types.get(of)).peekable();
                        let open = Text::Open(None);
                        types.peek().is_some()
                            && types.all(|dt| type_text(elab, dt, open) == Text::Is)
                    }
                    _ => self.is_known(elab, selects, typedefs, leaf(&name)),
                };
            }
        });
        is_known
    }

    /// Whether a run evaluates every function of the name `name` as it is written. A
    /// call gives only the name, so all functions and methods that have it count: those
    /// of the packages, of each module instance and of the classes. A name without a
    /// function isn't known. The result is kept for the next call. While the bodies are
    /// read, it is false, so that one that calls itself, also through others, ends and
    /// stays unknown.
    fn is_known(
        &self,
        elab: &ElaboratedModule,
        selects: &SelectRanges,
        typedefs: &TypedefKeys,
        name: &str,
    ) -> bool {
        if let Some(is_known) = self.0.borrow().get(name) {
            return *is_known;
        }
        self.0.borrow_mut().insert(name.to_string(), false);
        let of_name = || elab.functions.iter().filter(|(key, _)| leaf(key) == name);
        // Each module instance has its own copy, with the constants of the instance,
        // beside the function of its module. The copies are read in its place.
        let is_module = |f: &FunctionDeclaration| {
            let mut copies = of_name().filter(|(key, _)| key.contains('.'));
            copies.any(|(_, copy)| copy.span.start == f.span.start && copy.span.end == f.span.end)
        };
        let functions = of_name().filter(|(key, f)| key.contains('.') || !is_module(f));
        let methods = elab.classes.values().filter_map(|cd| cd.methods.get(name));
        let methods = methods.map(|method| match &method.kind {
            ClassMethodKind::Function(f) => Some(f),
            _ => None,
        });
        let mut bodies = functions.map(|(_, f)| Some(f)).chain(methods).peekable();
        let is_known = bodies.peek().is_some()
            && bodies.all(|f| {
                f.is_some_and(|f| {
                    let mut body = Body {
                        calls: self,
                        elab,
                        selects,
                        typedefs,
                        locals: HashMap::default(),
                    };
                    body.is_known(f)
                })
            });
        self.0.borrow_mut().insert(name.to_string(), is_known);
        is_known
    }
}

impl<'a> Body<'a> {
    /// Whether a run evaluates `f` as it is written: its types are known, and its
    /// statements and expressions are of kinds that are read right. Adds the names that
    /// it declares to `locals` first, because the expressions name them.
    fn is_known(&mut self, f: &'a FunctionDeclaration) -> bool {
        let is_void = matches!(f.return_type, DataType::Void(_));
        let mut is_known = !is_void && self.is_type(&f.return_type);
        self.locals
            .insert(&f.name.name.name, Some((&f.return_type, 0)));
        for port in &f.ports {
            is_known &= self.declare(&port.name.name, &port.data_type, &port.dimensions)
                && (port.default.iter()).all(|e| self.is_expression(e));
        }
        is_known && f.items.iter().all(|s| self.reads_locals(s)) && {
            let mut is_all = true;
            for s in f.items.iter() {
                for_each_stmt_expr(s, &mut |e| is_all &= self.is_expression(e));
            }
            is_all
        }
    }

    /// Add the formal or variable `name` to `locals`, and tell whether its type and its
    /// dimensions are known. None stands for two declarations of one name.
    fn declare(
        &mut self,
        name: &'a str,
        dt: &'a DataType,
        dimensions: &[UnpackedDimension],
    ) -> bool {
        let is_new = !self.locals.contains_key(name);
        self.locals
            .insert(name, Some((dt, dimensions.len())).filter(|_| is_new));
        let is_bound = |d: &UnpackedDimension| match d {
            UnpackedDimension::Range { left, right, .. } => {
                self.is_expression(left) && self.is_expression(right)
            }
            UnpackedDimension::Expression { expr, .. } => self.is_expression(expr),
            _ => true,
        };
        self.is_type(dt) && dimensions.iter().all(is_bound)
    }

    /// Add the variables that `s` declares. False when it is of a kind that isn't
    /// known.
    fn reads_locals(&mut self, s: &'a Statement) -> bool {
        match &s.kind {
            StatementKind::Null
            | StatementKind::Expr(_)
            | StatementKind::BlockingAssign { .. }
            | StatementKind::Return(_)
            | StatementKind::Break
            | StatementKind::Continue => true,
            StatementKind::If {
                then_stmt,
                else_stmt,
                ..
            } => {
                self.reads_locals(then_stmt)
                    && else_stmt.as_ref().is_none_or(|s| self.reads_locals(s))
            }
            StatementKind::Case { items, .. } => items
                .iter()
                .all(|item| item.pattern.is_none() && self.reads_locals(&item.stmt)),
            StatementKind::For { init, body, .. } => {
                init.iter().all(|init| match init {
                    ForInit::VarDecl {
                        data_type, name, ..
                    } => {
                        // Loops can use one name in turn.
                        self.locals.insert(&name.name, Some((data_type, 0)));
                        matches!(data_type, DataType::IntegerAtom { .. })
                    }
                    ForInit::Assign { .. } => true,
                }) && self.reads_locals(body)
            }
            StatementKind::Foreach { body, .. }
            | StatementKind::While { body, .. }
            | StatementKind::DoWhile { body, .. }
            | StatementKind::Repeat { body, .. } => self.reads_locals(body),
            StatementKind::SeqBlock { stmts, .. } => stmts.iter().all(|s| self.reads_locals(s)),
            StatementKind::VarDecl {
                data_type,
                declarators,
                ..
            } => declarators.iter().all(|d| {
                let init = d.init.as_ref();
                self.declare(&d.name.name, data_type, &d.dimensions)
                    && init.is_none_or(|e| self.is_expression(e))
            }),
            _ => false,
        }
    }

    /// Whether a run gives something of the type `dt` the width and sign it has.
    fn is_type(&self, dt: &DataType) -> bool {
        self.is_type_at(dt, 0)
    }

    /// `is_type` after `depth` typedefs of classes. Its ranges are known, and a named
    /// type is a class or one that all scopes with the name have in common.
    fn is_type_at(&self, dt: &DataType, depth: usize) -> bool {
        let mut has_ranges = true;
        each_range(dt, &mut |left, right| {
            has_ranges &= self.is_expression(left) && self.is_expression(right);
        });
        has_ranges
            && match dt {
                DataType::IntegerVector { .. }
                | DataType::IntegerAtom { .. }
                | DataType::Implicit { .. } => true,
                DataType::Simple { kind, .. } => *kind == SimpleType::String,
                DataType::TypeReference {
                    name, dimensions, ..
                } => {
                    let name = name.name.name.as_str();
                    let is_own = name.contains('.') && self.elab.typedefs.contains_key(name);
                    let classes = self.elab.classes.values();
                    let mut in_classes = classes.filter_map(|cd| cd.typedef_targets.get(name));
                    dimensions.is_empty()
                        && depth < 64
                        && in_classes.all(|dt| self.is_type_at(dt, depth + 1))
                        && (is_own
                            || self.elab.classes.contains_key(name)
                            || self.is_one_type(name))
                }
                _ => false,
            }
    }

    /// Whether all scopes have the same type under `name`, and no array.
    fn is_one_type(&self, name: &str) -> bool {
        let of_key = |key: &String| {
            let dt = self.elab.typedef_types.get(key);
            let sizes = typedef_sizes(self.elab, key).filter(|sizes| sizes.is_empty())?;
            let width = self.elab.typedefs.get(key).copied();
            Some((dt.map(data_type_to_spec_fragment), width, sizes))
        };
        let mut types = self.typedefs.of(name).map(of_key);
        let first = types.next().flatten();
        first.is_some() && types.all(|dt| dt == first)
    }

    /// The local that the operand `e` is or starts with, with the number of indices
    /// after it and whether that is all.
    fn local(&self, e: &Expression) -> Option<(Option<(&'a DataType, usize)>, usize, bool)> {
        let name = written_name(e)?;
        let (base, member) = name.split_once('.').unwrap_or((&name, ""));
        let (base, indices) = base.split_once('[').unwrap_or((base, ""));
        let local = *self.locals.get(base)?;
        Some((local, indices.matches(']').count(), member.is_empty()))
    }

    /// Whether `is_operand` accepts all parts of `e`.
    fn is_expression(&self, e: &Expression) -> bool {
        let mut is_known = true;
        for_each_sub_expr(e, &mut |e| is_known &= self.is_operand(e));
        is_known
    }

    /// Whether a run gives the operator or operand `e` its value, if it does so for the
    /// operands in it. An order must not be one of strings, a select must read the bits
    /// that it names, a call must be of a known function, and `$bits` and the like must
    /// be of a known type or a whole variable of the function. Any kind that isn't
    /// listed is unknown.
    fn is_operand(&self, e: &Expression) -> bool {
        match &e.kind {
            ExprKind::Binary { left, right, .. } if is_order(e) => [left, right]
                .into_iter()
                .any(|e| operand_text(e, &|name| self.text_of(name)) == Text::Not),
            ExprKind::Number(_)
            | ExprKind::StringLiteral(_)
            | ExprKind::Paren(_)
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Conditional { .. }
            | ExprKind::Concatenation(_)
            | ExprKind::Replication(_)
            | ExprKind::MemberAccess(_)
            | ExprKind::NamedArg(_)
            | ExprKind::Inside(_)
            | ExprKind::Range(..) => true,
            ExprKind::Ident(h) => {
                h.root.is_none() && h.path.iter().all(|part| part.selects.is_empty())
            }
            ExprKind::Index { expr, .. } => self.is_select(e, expr, true),
            ExprKind::RangeSelect(d) => self.is_select(e, &d.expr, false),
            ExprKind::TypeLiteral(dt) => self.is_type(dt),
            ExprKind::Call(call) => written_name(&call.func).is_some_and(|name| {
                let (selects, typedefs) = (self.selects, self.typedefs);
                match name.rsplit_once('.') {
                    // §6.16.1, §7.5: a string or an array of the function.
                    Some((of, "len" | "size" | "num")) => self.locals.contains_key(of),
                    _ => (self.calls).is_known(self.elab, selects, typedefs, leaf(&name)),
                }
            }),
            ExprKind::SystemCall(call) if is_query(e) || call.name == TYPE_OPERATOR => {
                let operand = call.args.first().map(type_operand);
                operand.is_some_and(|e| match &e.kind {
                    ExprKind::TypeLiteral(dt) => self.is_type(dt),
                    _ => self
                        .local(e)
                        .is_some_and(|(local, _, is_all)| local.is_some() && is_all),
                })
            }
            ExprKind::SystemCall(_) if is_named_cast(e) => false,
            ExprKind::SystemCall(call) => super::bounds::has_own_value(&call.name),
            _ => false,
        }
    }

    /// Whether the select `e` from `base` reads the bits or the element that it
    /// names.
    fn is_select(&self, e: &Expression, base: &Expression, is_index: bool) -> bool {
        match self.local(base) {
            Some((Some((dt, dimensions)), depth, true)) => match dimensions {
                0 => depth == 0 && type_text(self.elab, dt, Text::Open(None)) == Text::Not,
                _ => is_index && depth < dimensions,
            },
            Some(_) => false,
            // Elaboration puts numbers for the constants in a type.
            None => !selects_number(e) && self.selects.is_known(e),
        }
    }

    /// Whether `name` is a string: a variable of the function by its type, or else a
    /// constant, which must not be one in any scope.
    fn text_of(&self, name: Named<'_>) -> Text {
        let open = Text::Open(None);
        let name = match name {
            Named::Value(name) | Named::Type(name) | Named::Wide(name) => name,
            Named::Result(name) => return super::result_text(self.elab, name),
        };
        let base = name.split(['.', '[']).next().unwrap_or(name);
        match self.locals.get(base) {
            Some(Some((dt, _))) if !name.contains('.') => type_text(self.elab, dt, open),
            Some(_) => open,
            None => {
                let keys = self
                    .elab
                    .parameters
                    .keys()
                    .filter(|k| leaf(k) == leaf(name));
                let mut texts = keys.map(|key| constant_text(self.elab, key)).peekable();
                match texts.peek().is_some() && texts.all(|text| text == Text::Not) {
                    true => Text::Not,
                    false => open,
                }
            }
        }
    }
}
