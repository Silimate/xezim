//! §7.4.1, §6.16, §6.23: the constants, typedefs and functions that elaboration gives a
//! value or a type of its own. It counts the bits that a constant expression selects
//! from 0, orders strings as numbers, and doesn't read the arguments of a class in
//! `$bits(cc #(W)::t)`. Only the source tells, so their names are kept for a run.

use super::bounds::{Named, Text, is_order, operand_text};
use super::{
    SelectRanges, constant_text, each_range, leaf, names_in_arguments, result_text, type_names,
    type_text,
};
use std::cell::RefCell;
use xezim_core::SourceDefinition;
use xezim_core::ast::decl::{
    ClassItem, ClassMethodKind, FunctionDeclaration, ModuleItem, PackageItem, ParameterDeclaration,
    ParameterKind, TypedefDeclaration,
};
use xezim_core::ast::expr::{ExprKind, Expression};
use xezim_core::ast::stmt::{Statement, StatementKind};
use xezim_core::ast::types::{DataType, UnpackedDimension};
use xezim_core::elaborate::{ElaboratedModule, for_each_stmt_expr, for_each_sub_expr};
use xezim_core::hasher::{HashMap, HashSet};

/// The entry of `func_decl_scope` with the names. No function has this one.
const UNREAD: &str = "$unread";

/// What is read of the declarations of the design.
struct Declarations<'a> {
    elab: &'a ElaboratedModule,
    selects: &'a SelectRanges,
    /// The names in each declaration, by the name that it declares.
    uses: Vec<(&'a str, HashSet<String>)>,
    unread: HashSet<String>,
}

/// Keep in `elab` the names of the declarations in `definitions` that elaboration
/// doesn't read as they are written, and of those that use one.
pub(super) fn record(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
    selects: &SelectRanges,
) -> HashSet<String> {
    let mut found = Declarations {
        elab,
        selects,
        uses: Vec::new(),
        unread: HashSet::default(),
    };
    for def in definitions.values() {
        match def {
            SourceDefinition::Module(m) => found.module(&m.params, &m.items),
            SourceDefinition::Interface(i) => found.module(&i.params, &i.items),
            SourceDefinition::Program(p) => found.module(&p.params, &p.items),
            SourceDefinition::Package(p) => {
                for item in &p.items {
                    match item {
                        PackageItem::Parameter(p) => found.parameter(p),
                        PackageItem::Typedef(td) => found.typedef(td),
                        PackageItem::Function(f) => found.function(f),
                        _ => {}
                    }
                }
            }
            SourceDefinition::Typedef(td) => found.typedef(td),
            _ => {}
        }
    }
    crate::static_array_bounds::for_each_class(definitions, &mut |_, c, _| {
        for item in &c.items {
            match item {
                ClassItem::Parameter(p) => found.parameter(p),
                ClassItem::Typedef(td) => found.typedef(td),
                ClassItem::Method(m) => match &m.kind {
                    ClassMethodKind::Function(f) => found.function(f),
                    _ => {}
                },
                _ => {}
            }
        }
    });
    let Declarations {
        uses, mut unread, ..
    } = found;
    loop {
        let more = uses.iter().filter(|(name, uses)| {
            !unread.contains(*name) && uses.iter().any(|used| unread.contains(used))
        });
        let more: Vec<String> = more.map(|(name, _)| name.to_string()).collect();
        if more.is_empty() {
            break;
        }
        unread.extend(more);
    }
    if !unread.is_empty() {
        let mut names: Vec<&str> = unread.iter().map(String::as_str).collect();
        names.sort_unstable();
        let names = names.join(" ");
        elab.func_decl_scope.insert(UNREAD.to_string(), names);
    }
    unread
}

/// The names that `record` left in `elab`.
pub(crate) fn unread_names(elab: &ElaboratedModule) -> HashSet<String> {
    let names = elab.func_decl_scope.get(UNREAD);
    let names = names.into_iter().flat_map(|names| names.split(' '));
    names.map(str::to_string).collect()
}

/// Whether `e` has a name that `is_unread` accepts.
pub(crate) fn reads_unread(e: &Expression, is_unread: &dyn Fn(&str) -> bool) -> bool {
    let mut found = false;
    each_name(e, &mut |name| found |= is_unread(name));
    found
}

/// Call `f` with the names of the constants, types and functions in `e`.
fn each_name(e: &Expression, f: &mut dyn FnMut(&str)) {
    for_each_sub_expr(e, &mut |e| match &e.kind {
        ExprKind::TypeLiteral(dt) => each_type_name(dt, f),
        ExprKind::Ident(h) => h.path.iter().for_each(|part| f(&part.name.name)),
        ExprKind::MemberAccess(m) => f(&m.member.name),
        _ => {}
    });
}

fn each_type_name(dt: &DataType, f: &mut dyn FnMut(&str)) {
    let names = RefCell::new(f);
    type_names(dt, &|name| {
        (names.borrow_mut())(name);
        false
    });
}

impl<'a> Declarations<'a> {
    fn module(&mut self, params: &'a [ParameterDeclaration], items: &'a [ModuleItem]) {
        params.iter().for_each(|p| self.parameter(p));
        for item in items {
            match item {
                ModuleItem::ParameterDeclaration(p) | ModuleItem::LocalparamDeclaration(p) => {
                    self.parameter(p)
                }
                ModuleItem::TypedefDeclaration(td) => self.typedef(td),
                ModuleItem::FunctionDeclaration(f) => self.function(f),
                ModuleItem::GenerateRegion(g) => self.module(&[], &g.items),
                ModuleItem::GenerateFor(g) => self.module(&[], &g.items),
                ModuleItem::GenerateIf(g) => {
                    (g.branches.iter()).for_each(|(_, items)| self.module(&[], items))
                }
                ModuleItem::GenerateCase(g) => {
                    (g.arms.iter()).for_each(|arm| self.module(&[], &arm.items))
                }
                _ => {}
            }
        }
    }

    fn parameter(&mut self, p: &'a ParameterDeclaration) {
        let ParameterKind::Data {
            data_type,
            assignments,
        } = &p.kind
        else {
            return;
        };
        for a in assignments {
            let mut uses = HashSet::default();
            let is_read = self.reads_type(data_type, &mut uses)
                & self.reads_dimensions(&a.dimensions, &mut uses)
                & (a.init.iter()).all(|e| self.reads(e, &mut uses));
            self.add(&a.name.name, is_read, uses);
        }
    }

    fn typedef(&mut self, td: &'a TypedefDeclaration) {
        let mut uses = HashSet::default();
        let is_read = self.reads_type(&td.data_type, &mut uses)
            & self.reads_dimensions(&td.dimensions, &mut uses);
        let mut was_part = false;
        each_range(&td.data_type, &mut |left, right| {
            was_part |= self.was_part(left) || self.was_part(right);
        });
        was_part |= td.dimensions.iter().any(|d| match d {
            UnpackedDimension::Range { left, right, .. } => {
                self.was_part(left) || self.was_part(right)
            }
            UnpackedDimension::Expression { expr, .. } => self.was_part(expr),
            _ => false,
        });
        self.add(&td.name.name, is_read && !was_part, uses);
    }

    /// The types in a function. A run has the source of its other expressions.
    fn function(&mut self, f: &'a FunctionDeclaration) {
        let mut uses = HashSet::default();
        let mut is_read = self.reads_type(&f.return_type, &mut uses);
        for port in &f.ports {
            is_read &= self.reads_type(&port.data_type, &mut uses)
                & self.reads_dimensions(&port.dimensions, &mut uses);
            let default = port.default.iter();
            default.for_each(|e| each_name(e, &mut |name| add_name(&mut uses, name)));
        }
        for s in f.items.iter() {
            is_read &= self.reads_statement(s, &mut uses);
            for_each_stmt_expr(s, &mut |e| {
                each_name(e, &mut |name| add_name(&mut uses, name));
            });
        }
        self.add(&f.name.name.name, is_read, uses);
    }

    fn add(&mut self, name: &'a str, is_read: bool, uses: HashSet<String>) {
        if !is_read {
            self.unread.insert(name.to_string());
        }
        self.uses.push((name, uses));
    }

    /// Whether elaboration reads the types that `s` declares.
    fn reads_statement(&self, s: &Statement, uses: &mut HashSet<String>) -> bool {
        match &s.kind {
            StatementKind::VarDecl {
                data_type,
                declarators,
                ..
            } => {
                self.reads_type(data_type, uses)
                    & (declarators.iter()).all(|d| self.reads_dimensions(&d.dimensions, uses))
            }
            StatementKind::ParamDecl { .. } | StatementKind::Typedef(_) => false,
            StatementKind::If {
                then_stmt,
                else_stmt,
                ..
            } => {
                self.reads_statement(then_stmt, uses)
                    & (else_stmt.iter()).all(|s| self.reads_statement(s, uses))
            }
            StatementKind::Case { items, .. } => {
                (items.iter()).all(|item| self.reads_statement(&item.stmt, uses))
            }
            StatementKind::For { body, .. }
            | StatementKind::Foreach { body, .. }
            | StatementKind::While { body, .. }
            | StatementKind::DoWhile { body, .. }
            | StatementKind::Repeat { body, .. } => self.reads_statement(body, uses),
            StatementKind::SeqBlock { stmts, .. } => {
                stmts.iter().all(|s| self.reads_statement(s, uses))
            }
            _ => true,
        }
    }

    fn reads_type(&self, dt: &DataType, uses: &mut HashSet<String>) -> bool {
        each_type_name(dt, &mut |name| add_name(uses, name));
        let mut is_read = true;
        each_range(dt, &mut |left, right| {
            is_read &= self.reads(left, uses) & self.reads(right, uses);
        });
        is_read
    }

    fn reads_dimensions(&self, dims: &[UnpackedDimension], uses: &mut HashSet<String>) -> bool {
        dims.iter().all(|d| match d {
            UnpackedDimension::Range { left, right, .. } => {
                self.reads(left, uses) & self.reads(right, uses)
            }
            UnpackedDimension::Expression { expr, .. } => self.reads(expr, uses),
            // The parser takes `[N]` and `[K[2:1]]` for an index type.
            UnpackedDimension::Associative {
                data_type: Some(dt),
                ..
            } => {
                let is_select = matches!(&**dt, DataType::TypeReference { dimensions, .. }
                    if !dimensions.is_empty());
                self.reads_type(dt, uses) && !is_select
            }
            _ => true,
        })
    }

    /// Whether elaboration gives the constant expression `e` its value, if it does so
    /// for the names in it, which are added to `uses`.
    fn reads(&self, e: &Expression, uses: &mut HashSet<String>) -> bool {
        each_name(e, &mut |name| add_name(uses, name));
        let mut is_read = self.selects.are_known(e);
        for_each_sub_expr(e, &mut |e| {
            is_read &= !names_in_arguments(e, &|_| true);
            if let ExprKind::Binary { left, right, .. } = &e.kind
                && is_order(e)
            {
                let texts = [left, right].map(|e| operand_text(e, &|name| self.text_of(name)));
                is_read &= texts.contains(&Text::Not);
            }
        });
        is_read
    }

    /// Whether `e` is a number that elaboration put for a bound with a select or an
    /// order: it does so in a typedef of a package or the compilation unit before
    /// anything else reads it. Only the text at its place tells, and not in which
    /// file that is.
    fn was_part(&self, e: &Expression) -> bool {
        let (start, end) = (e.span.start as usize, e.span.end as usize);
        matches!(e.kind, ExprKind::Number(_))
            && self.elab.source_texts.iter().any(|text| {
                let parts = (text.get(..start), text.get(start..end), text.get(end..));
                let (Some(before), Some(bound), Some(after)) = parts else {
                    return false;
                };
                before.trim_end().ends_with(['[', ':'])
                    && after.trim_start().starts_with([':', ']'])
                    && bound.contains(['[', '<', '>'])
            })
    }

    /// Whether what `name` is in one scope or another is a string.
    fn text_of(&self, name: Named<'_>) -> Text {
        let name = match name {
            Named::Result(name) => return result_text(self.elab, name),
            Named::Value(name) | Named::Type(name) | Named::Wide(name) => name,
        };
        let open = Text::Open(None);
        let classes = self.elab.classes.values();
        let types = classes.filter_map(|cd| cd.param_types.get(name));
        let types = types.map(|dt| type_text(self.elab, dt, open));
        let keys = self.elab.parameters.keys();
        let keys = keys.filter(|key| leaf(key) == leaf(name));
        let keys = keys.map(|key| constant_text(self.elab, key));
        let mut texts = types.chain(keys).peekable();
        match texts.peek().is_some() && texts.all(|text| text == Text::Not) {
            true => Text::Not,
            false => open,
        }
    }
}

fn add_name(uses: &mut HashSet<String>, name: &str) {
    if !uses.contains(name) {
        uses.insert(name.to_string());
    }
}
