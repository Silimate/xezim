//! §6.19, §6.20, §6.23, §7.4.1, §23.9: the constants, types and functions that
//! elaboration gives a value or a type of its own. It counts the bits that a constant
//! expression selects from 0, and orders strings as numbers. Only the source tells, so
//! their names are kept for a run, with the scopes that declare them.

use super::reader::{For, Reader, Uses, parsed_type};
use super::{SelectRanges, classes_seen, declared_name, each_range, vector_arg};
use crate::type_lint::visit_expr;
use std::borrow::Cow;
use std::cell::OnceCell;
use xezim_core::SourceDefinition;
use xezim_core::ast::Span;
use xezim_core::ast::decl::{
    ClassDeclaration, ClassItem, ClassMethodKind, FunctionDeclaration, FunctionPort, ModuleItem,
    PackageItem, ParamAssignment, ParamConnection, ParamValue, ParameterDeclaration, ParameterKind,
    TypedefDeclaration,
};
use xezim_core::ast::expr::{ExprKind, Expression, HierarchicalIdentifier};
use xezim_core::ast::module::PortList;
use xezim_core::ast::stmt::{Statement, StatementKind};
use xezim_core::ast::types::{DataType, TypeName, UnpackedDimension};
use xezim_core::elaborate::{
    ElaboratedClass, ElaboratedModule, for_each_stmt_expr, for_each_sub_expr,
};
use xezim_core::hasher::{HashMap, HashSet};

/// The entry of `func_decl_scope` with the names. No function has this one.
const UNREAD: &str = "$unread";

/// What stands after the name of a function that elaboration doesn't evaluate.
const CALL: &str = "()";

/// The scope of the compilation unit.
const UNIT: &str = "$unit";

/// The names that elaboration gives another value or type in one scope or another.
#[derive(Default)]
pub(crate) struct Unread {
    /// Whether it reads the one that a class, module or package declares, for each.
    names: HashMap<String, HashMap<String, bool>>,
}

impl Unread {
    /// The names that `record` left in `elab`.
    pub(crate) fn new(elab: &ElaboratedModule) -> Self {
        let lines = elab.func_decl_scope.get(UNREAD);
        let lines = lines.into_iter().flat_map(|names| names.lines());
        let names = lines.filter_map(|line| {
            let (name, scopes) = line.split_once(' ')?;
            let scopes = scopes.split(' ').filter_map(|scope| {
                let is_read = scope.ends_with('+');
                let scope = scope.strip_suffix(['+', '-'])?;
                Some((scope.to_string(), is_read))
            });
            Some((name.to_string(), scopes.collect()))
        });
        let names = names.collect();
        Self { names }
    }

    /// Write the names into `elab`, from where `new` reads them, also in a restored
    /// design: a line for each name, with its scopes and a `+` after those whose
    /// declaration elaboration reads.
    fn keep(&self, elab: &mut ElaboratedModule) {
        if self.names.is_empty() {
            return;
        }
        let mut lines: Vec<String> = Vec::new();
        for (name, scopes) in &self.names {
            let mut scopes: Vec<String> = (scopes.iter())
                .map(|(scope, is_read)| format!("{scope}{}", if *is_read { '+' } else { '-' }))
                .collect();
            scopes.sort_unstable();
            lines.push(format!("{name} {}", scopes.join(" ")));
        }
        lines.sort_unstable();
        elab.func_decl_scope
            .insert(UNREAD.to_string(), lines.join("\n"));
    }

    /// Whether `e`, written in the `scopes`, has a name with another value or type.
    pub(crate) fn is_in<'n>(&self, scopes: &dyn Fn() -> Vec<&'n str>, e: &Expression) -> bool {
        self.finds(scopes, e, &|name| self.names.get(name.itself()))
    }

    /// The same without the names that `is_param` finds and that have no scope before them.
    pub(crate) fn is_in_apart_from<'n>(
        &self,
        is_param: &dyn Fn(&str) -> bool,
        scopes: &dyn Fn() -> Vec<&'n str>,
        e: &Expression,
    ) -> bool {
        self.finds(scopes, e, &|name| match name {
            Name::Plain(name) if is_param(name) => None,
            _ => self.names.get(name.itself()),
        })
    }

    /// Whether `e` calls a function that elaboration doesn't evaluate.
    pub(crate) fn is_called_in<'n>(
        &self,
        scopes: &dyn Fn() -> Vec<&'n str>,
        e: &Expression,
    ) -> bool {
        self.finds(scopes, e, &|name| {
            self.names.get(&format!("{}{CALL}", name.itself()))
        })
    }

    /// Whether `e` has a name that `scopes_of_name` gives scopes for, and that isn't one
    /// that elaboration reads there. A name without a scope is that of the innermost of
    /// `scopes_around` that declares it. One that none of them declares counts as not
    /// read.
    fn finds<'s, 'n>(
        &'s self,
        scopes_around: &dyn Fn() -> Vec<&'n str>,
        e: &Expression,
        scopes_of_name: &dyn Fn(Name<'_>) -> Option<&'s HashMap<String, bool>>,
    ) -> bool {
        if self.names.is_empty() {
            return false;
        }
        let mut found = false;
        each_name(e, &mut |name| {
            let Some(scopes) = scopes_of_name(name) else {
                return;
            };
            let is_read = match name {
                Name::Plain(_) => (scopes_around().into_iter()).find_map(|scope| scopes.get(scope)),
                Name::Scoped(scope, _) | Name::Member(scope, _) => scopes.get(scope),
                Name::Part(_) => None,
            };
            found |= is_read != Some(&true);
        });
        found
    }
}

/// §8.13, §23.9: the scopes in which a name of the class `cd` is, inner ones first.
pub(crate) fn scopes_of<'e>(elab: &'e ElaboratedModule, cd: &'e ElaboratedClass) -> Vec<&'e str> {
    let mut scopes: Vec<&str> = (classes_seen(elab, cd).into_iter())
        .map(declared_name)
        .collect();
    let package = || elab.class_decl_pkg.get(declared_name(cd));
    let around = cd.declaring_module.as_ref().or_else(package);
    scopes.push(around.map_or(UNIT, |around| around));
    scopes
}

/// A name in an expression or a type.
#[derive(Clone, Copy)]
pub(super) enum Name<'a> {
    Plain(&'a str),
    /// §8.23, §26.3: with the class or the package before it.
    Scoped(&'a str, &'a str),
    /// §8.25: one of a class with arguments.
    Member(&'a str, &'a str),
    /// A member, or a name in an instance or a generate block.
    Part(&'a str),
}

impl<'a> Name<'a> {
    /// The name of a type, with the scope right before it.
    pub(super) fn of_type(name: &'a TypeName) -> Self {
        match name.scopes.last() {
            Some(scope) => Name::Scoped(&scope.name.name, &name.name.name),
            None => Name::of_text(&name.name.name),
        }
    }

    /// Several scopes can have a typedef of a name: elaboration puts its scope before it.
    pub(super) fn of_text(name: &'a str) -> Self {
        match name.rsplit_once("::") {
            Some((scope, name)) => Name::Scoped(scope, name),
            None => Name::Plain(name),
        }
    }

    /// The part `at` of `h`: elaboration makes `pk::N` of the imported name `N`.
    pub(super) fn of_part(h: &'a HierarchicalIdentifier, at: usize) -> Self {
        let name = &h.path[at].name.name;
        match at.checked_sub(1) {
            None => Name::of_text(name),
            Some(before) if h.path[at].scoped => Name::Scoped(&h.path[before].name.name, name),
            Some(_) => Name::Part(name),
        }
    }

    /// The name without its scope.
    fn itself(&self) -> &'a str {
        let (Name::Plain(name) | Name::Scoped(_, name) | Name::Member(_, name) | Name::Part(name)) =
            self;
        name
    }

    /// The use of the name for `what` it is read.
    pub(super) fn used(&self, what: As) -> Use {
        let scope = match self {
            Name::Plain(_) => Some(String::new()),
            Name::Scoped(scope, _) | Name::Member(scope, _) => Some(scope.to_string()),
            Name::Part(_) => None,
        };
        let what = match self {
            Name::Member(..) => As::Member,
            _ => what,
        };
        let name = self.itself().to_string();
        Use { scope, name, what }
    }
}

/// What a declaration reads of a name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum As {
    /// Its value or its type.
    Itself,
    /// The value that a function gives.
    Call,
    /// An element, or the size of a whole array.
    Array,
    /// The size in the range of a type, which isn't there for a constant.
    Size,
    /// The size of a variable that elaboration doesn't have there.
    Variable,
    /// The same for a constant or a label.
    Number,
    /// Its value in a class with the arguments that the name has.
    Member,
    /// Its type for a type parameter of a class.
    Argument,
}

/// A name that a declaration uses, with its scope: none for a `Name::Part`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Use {
    scope: Option<String>,
    name: String,
    what: As,
}

impl Use {
    /// The use of a value or a type as that of a member of a class with arguments.
    fn as_member(mut self) -> Self {
        if self.what == As::Itself {
            self.what = As::Member;
        }
        self
    }
}

/// Call `f` with the names of the constants, types and functions in `e`.
pub(super) fn each_name(e: &Expression, f: &mut dyn FnMut(Name<'_>)) {
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$');
    for_each_sub_expr(e, &mut |e| match &e.kind {
        ExprKind::TypeLiteral(dt) => each_type_name(dt, f),
        ExprKind::Ident(h) => {
            (0..h.path.len()).for_each(|at| f(Name::of_part(h, at)));
        }
        ExprKind::MemberAccess(_) => f(super::reader::name_of(e).unwrap_or(Name::Plain(""))),
        ExprKind::Specialization(d) => {
            let words = d.type_args_text.split(|c| !is_name(c));
            words.for_each(|word| f(Name::Plain(word)));
        }
        _ => {}
    });
}

/// `each_name` for the type `dt`.
pub(super) fn each_type_name(dt: &DataType, f: &mut dyn FnMut(Name<'_>)) {
    match dt {
        DataType::TypeReference {
            name, type_args, ..
        } => {
            f(Name::of_type(name));
            let args = name.scopes.iter().flat_map(|scope| &scope.type_args);
            args.chain(type_args).for_each(|e| each_name(e, f));
        }
        DataType::Struct(su) => (su.members.iter()).for_each(|m| each_type_name(&m.data_type, f)),
        DataType::Enum(et) => et.base_type.iter().for_each(|dt| each_type_name(dt, f)),
        _ => {}
    }
    each_range(dt, &mut |left, right| {
        each_name(left, f);
        each_name(right, f);
    });
}

/// The scope that has a declaration: a class with that name, or none, in a module, a
/// package or the compilation unit.
#[derive(Clone, Copy)]
struct Scope<'a> {
    class: Option<&'a str>,
    around: &'a str,
    in_block: bool,
    /// Whether it is a parameter in a header or a `defparam`, which a module has before the
    /// variables of packages are imported, or what a class gives its base.
    is_early: bool,
}

/// One declaration of a name.
struct Declaration<'a> {
    /// The class, module or package that has the name.
    of: &'a str,
    /// Where its value or its type is written.
    scope: Scope<'a>,
    what: What<'a>,
}

/// What a name is declared as, with the source that gives its value or its type.
#[derive(Clone, Copy)]
enum What<'a> {
    Constant(&'a DataType, &'a ParamAssignment),
    Typedef(&'a TypedefDeclaration),
    Variable(&'a DataType, &'a [UnpackedDimension]),
    /// §6.20.3: the type of a type parameter.
    Type(&'a DataType),
    /// The type that one is given.
    Given(&'a DataType),
    Function(&'a FunctionDeclaration),
    Label(Label<'a>),
    /// §8.25: what a parameter of a class is given.
    Argument(&'a Expression),
    /// §23.10: the same for one of a module.
    Override(&'a Expression),
}

/// §6.19: a label of the enum `of` with the value `init`, or the one after `before`.
#[derive(Clone, Copy)]
struct Label<'a> {
    of: &'a xezim_core::ast::types::EnumType,
    init: Option<&'a Expression>,
    before: Option<&'a str>,
    span: Span,
}

/// A class and the class around it.
struct Class<'a> {
    declared: &'a ClassDeclaration,
    scope: Scope<'a>,
    outer: Option<&'a str>,
}

/// The declarations of the design, of which only those that a class argument uses are
/// read.
struct Declarations<'a> {
    definitions: &'a HashMap<String, SourceDefinition>,
    classes: HashMap<&'a str, Vec<Class<'a>>>,
    declared: HashMap<Cow<'a, str>, Vec<Declaration<'a>>>,
    /// §8.25: the class arguments in expressions, which are there as a text.
    texts: Vec<(&'a str, String, Scope<'a>)>,
    /// The names in class arguments and in the ranges of formals.
    wanted: Vec<String>,
}

/// Keep in `elab` the names of the declarations in `definitions` that elaboration
/// doesn't read as they are written, and of those that use one.
pub(super) fn record(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
    selects: &OnceCell<SelectRanges>,
) -> Unread {
    let texts = OnceCell::new();
    let mut found = Declarations {
        definitions,
        classes: HashMap::default(),
        declared: HashMap::default(),
        texts: Vec::new(),
        wanted: Vec::new(),
    };
    found.add_classes();
    if !found
        .classes
        .values()
        .flatten()
        .any(|c| has_type_param(c.declared))
    {
        return Unread::default();
    }
    for def in definitions.values() {
        found.definition(def);
    }
    found.binds(elab);
    let classes = found.classes.values().flatten();
    let classes: Vec<_> = classes.map(|c| (c.declared, c.scope)).collect();
    for (c, scope) in classes {
        found.class(c, scope);
    }
    // The arguments of a class can be the only place of a text.
    let of_texts = std::mem::take(&mut found.texts).into_iter();
    let of_texts = of_texts.filter_map(|(class, text, scope)| {
        let args = parsed_type(&format!("c #({text})"))?;
        Some((class, args, scope))
    });
    for (class, args, scope) in texts.get_or_init(|| of_texts.collect::<Vec<_>>()) {
        if let DataType::TypeReference { type_args, .. } = args {
            found.arguments(class, type_args.iter(), *scope);
        }
    }
    // The definitions have no functions of the compilation unit.
    let functions = elab
        .functions
        .iter()
        .filter(|(key, _)| !key.contains(['.', ':']));
    let functions: Vec<_> = functions
        .filter(|(key, _)| !found.declared.contains_key(key.as_str()))
        .collect();
    for (_, f) in functions {
        let scope = Scope {
            class: None,
            around: UNIT,
            in_block: false,
            is_early: false,
        };
        found.add(&*f.name.name.name, scope, What::Function(f));
    }
    let unread = found.unread(&Reader::new(elab, selects));
    unread.keep(elab);
    unread
}

/// Whether the class `c` has a type parameter. Without such a class no argument sizes
/// an object.
fn has_type_param(c: &ClassDeclaration) -> bool {
    (c.params.iter()).any(|p| matches!(p.kind, ParameterKind::Type { .. }))
}

impl<'a> Declarations<'a> {
    /// Find the classes of all definitions, each with its scope and the class around it.
    fn add_classes(&mut self) {
        let mut outer: HashMap<&str, &str> = HashMap::default();
        crate::static_array_bounds::for_each_class(self.definitions, &mut |around, c, in_block| {
            let name = c.name.name.as_str();
            for item in &c.items {
                if let ClassItem::Class(inner) = item {
                    outer.insert(&inner.name.name, name);
                }
            }
            let around = if around.is_empty() { UNIT } else { around };
            let class = Class {
                declared: c,
                scope: Scope {
                    class: Some(name),
                    around,
                    in_block,
                    is_early: false,
                },
                outer: outer.get(name).copied(),
            };
            self.classes.entry(name).or_default().push(class);
        });
    }

    /// Add what `def` declares, apart from its classes, which `class` adds. For a module,
    /// an interface or a program that is its parameters, the ports in its header and its
    /// items. A package has no ports, and its items are of a type of their own, so they
    /// are added in the `match`, which then returns. A typedef that isn't in one of these
    /// is in the compilation unit.
    fn definition(&mut self, def: &'a SourceDefinition) {
        let scope = |around| Scope {
            class: None,
            around,
            in_block: false,
            is_early: false,
        };
        let (name, params, ports, (items, span)) = match def {
            SourceDefinition::Module(m) => (&m.name.name, &m.params, &m.ports, (&m.items, m.span)),
            SourceDefinition::Interface(i) => {
                (&i.name.name, &i.params, &i.ports, (&i.items, i.span))
            }
            SourceDefinition::Program(p) => (&p.name.name, &p.params, &p.ports, (&p.items, p.span)),
            SourceDefinition::Package(p) => {
                let scope = scope(&p.name.name);
                for item in &p.items {
                    match item {
                        PackageItem::Parameter(p) => self.parameter(p, scope),
                        PackageItem::Typedef(td) => self.typedef(td, scope),
                        PackageItem::Function(f) => self.function(f, scope),
                        PackageItem::Task(t) => self.body(&t.ports, &t.items, scope),
                        PackageItem::Data(d) => {
                            self.types(&d.data_type, scope);
                            for v in &d.declarators {
                                self.variable(&v.name.name, &d.data_type, &v.dimensions, scope);
                            }
                        }
                        _ => {}
                    }
                }
                return;
            }
            SourceDefinition::Typedef(td) => return self.typedef(td, scope(UNIT)),
            _ => return,
        };
        let scope = scope(name);
        let in_header = Scope {
            is_early: true,
            ..scope
        };
        params.iter().for_each(|p| self.parameter(p, in_header));
        if let PortList::Ansi(ports) = ports {
            for port in ports {
                if let Some(dt) = &port.data_type {
                    self.types(dt, scope);
                    self.variable(&port.name.name, dt, &port.dimensions, scope);
                }
            }
        }
        self.items(items, span, scope);
    }

    /// Add the declarations among `items` of a definition with the span `own`.
    fn items(&mut self, items: &'a [ModuleItem], own: Span, scope: Scope<'a>) {
        let in_block = Scope {
            in_block: true,
            ..scope
        };
        for item in items {
            match item {
                ModuleItem::ParameterDeclaration(p) | ModuleItem::LocalparamDeclaration(p) => {
                    self.parameter(p, scope)
                }
                ModuleItem::TypedefDeclaration(td) => self.typedef(td, scope),
                ModuleItem::FunctionDeclaration(f) => self.function(f, scope),
                ModuleItem::TaskDeclaration(t) => self.body(&t.ports, &t.items, scope),
                ModuleItem::DataDeclaration(d) => {
                    // Elaboration puts the variables of the compilation unit there.
                    let is_own = own.start <= d.span.start && d.span.end <= own.end;
                    let scope = match is_own {
                        true => scope,
                        false => Scope {
                            around: UNIT,
                            ..scope
                        },
                    };
                    self.types(&d.data_type, scope);
                    for v in &d.declarators {
                        self.variable(&v.name.name, &d.data_type, &v.dimensions, scope);
                        v.init.iter().for_each(|e| self.expression(e, scope));
                    }
                }
                ModuleItem::PortDeclaration(d) => {
                    for v in &d.declarators {
                        self.variable(&v.name.name, &d.data_type, &v.dimensions, scope);
                    }
                }
                ModuleItem::NetDeclaration(d) => {
                    for v in &d.declarators {
                        self.variable(&v.name.name, &d.data_type, &v.dimensions, scope);
                    }
                }
                ModuleItem::ModuleInstantiation(i) => {
                    let params = i.params.as_deref().unwrap_or_default();
                    self.overrides(&i.module_name.name, params, scope);
                }
                ModuleItem::Defparam(params) => {
                    for (param, e) in params {
                        self.defparam(param, e, scope);
                    }
                }
                ModuleItem::InitialConstruct(p) => self.statement(&p.stmt, scope),
                ModuleItem::AlwaysConstruct(p) => self.statement(&p.stmt, scope),
                ModuleItem::FinalConstruct(p) => self.statement(&p.stmt, scope),
                ModuleItem::GenerateRegion(g) => self.items(&g.items, own, scope),
                ModuleItem::GenerateFor(g) => self.items(&g.items, own, in_block),
                ModuleItem::GenerateIf(g) => {
                    (g.branches.iter()).for_each(|(_, items)| self.items(items, own, in_block))
                }
                ModuleItem::GenerateCase(g) => {
                    (g.arms.iter()).for_each(|arm| self.items(&arm.items, own, in_block))
                }
                _ => {}
            }
        }
    }

    /// Add what the class `c` declares, and what it gives the parameters of its base. The
    /// names in the default types of its parameters are wanted, and those in the ranges of
    /// its typedefs and formals that `$bits` sizes.
    fn class(&mut self, c: &'a ClassDeclaration, scope: Scope<'a>) {
        let in_header = Scope {
            is_early: true,
            ..scope
        };
        for p in &c.params {
            self.parameter(p, in_header);
            if let ParameterKind::Type { assignments } = &p.kind {
                let defaults = assignments.iter().filter_map(|a| a.init.as_ref());
                defaults.for_each(|dt| self.wants_names_of(dt));
            }
        }
        if let Some(base) = &c.extends {
            self.values(
                &base.name.name,
                base.args.iter().map(|arg| (None, arg)),
                in_header,
            );
        }
        for item in &c.items {
            match item {
                ClassItem::Parameter(p) => self.parameter(p, scope),
                ClassItem::Typedef(td) => {
                    self.typedef(td, scope);
                    self.formal(&td.data_type);
                }
                ClassItem::Property(p) => {
                    self.types(&p.data_type, scope);
                    for v in &p.declarators {
                        self.variable(&v.name.name, &p.data_type, &v.dimensions, scope);
                        v.init.iter().for_each(|e| self.expression(e, scope));
                    }
                }
                ClassItem::Method(m) => match &m.kind {
                    ClassMethodKind::Function(f)
                    | ClassMethodKind::PureVirtual(f)
                    | ClassMethodKind::Extern(f) => {
                        self.function(f, scope);
                        f.ports.iter().for_each(|port| self.formal(&port.data_type));
                    }
                    ClassMethodKind::Task(t) => {
                        self.body(&t.ports, &t.items, scope);
                        t.ports.iter().for_each(|port| self.formal(&port.data_type));
                    }
                },
                _ => {}
            }
        }
    }

    /// The names in the type `dt` of a formal, if `$bits` sizes it.
    fn formal(&mut self, dt: &DataType) {
        each_range(dt, &mut |left, right| {
            for e in [left, right] {
                let mut is_sized = false;
                for_each_sub_expr(e, &mut |e| is_sized |= super::is_query(e));
                if is_sized {
                    each_name(e, &mut |name| self.wanted.push(name.itself().to_string()));
                }
            }
        });
    }

    /// Add a declaration of `name`, which the class of `scope` has, or else the module or
    /// package.
    fn add(&mut self, name: impl Into<Cow<'a, str>>, scope: Scope<'a>, what: What<'a>) {
        let of = scope.class.unwrap_or(scope.around);
        let declaration = Declaration { of, scope, what };
        let of_name = self.declared.entry(name.into()).or_default();
        of_name.push(declaration);
    }

    /// Add the constants or types that `p` declares, and what is in their types and values.
    fn parameter(&mut self, p: &'a ParameterDeclaration, scope: Scope<'a>) {
        match &p.kind {
            ParameterKind::Data {
                data_type,
                assignments,
            } => {
                self.types(data_type, scope);
                for a in assignments {
                    self.add(&*a.name.name, scope, What::Constant(data_type, a));
                    a.init.iter().for_each(|e| self.expression(e, scope));
                }
            }
            ParameterKind::Type { assignments } => {
                for a in assignments {
                    if let Some(dt) = &a.init {
                        self.types(dt, scope);
                        self.add(&*a.name.name, scope, What::Type(dt));
                    }
                }
            }
        }
    }

    /// Add the typedef `td` and what is in its type.
    fn typedef(&mut self, td: &'a TypedefDeclaration, scope: Scope<'a>) {
        self.types(&td.data_type, scope);
        self.add(
            Name::of_text(&td.name.name).itself(),
            scope,
            What::Typedef(td),
        );
    }

    /// Add a variable, a net or a port. `types` adds what is in its type.
    fn variable(
        &mut self,
        name: &'a str,
        dt: &'a DataType,
        dims: &'a [UnpackedDimension],
        scope: Scope<'a>,
    ) {
        self.add(name, scope, What::Variable(dt, dims));
    }

    /// Add the function `f` and what is in it.
    fn function(&mut self, f: &'a FunctionDeclaration, scope: Scope<'a>) {
        self.add(&*f.name.name.name, scope, What::Function(f));
        self.types(&f.return_type, scope);
        self.body(&f.ports, &f.items, scope);
    }

    /// Add what is in the formals and statements of a function or a task.
    fn body(&mut self, ports: &'a [FunctionPort], items: &'a [Statement], scope: Scope<'a>) {
        ports.iter().for_each(|p| self.types(&p.data_type, scope));
        items.iter().for_each(|s| self.statement(s, scope));
    }

    /// Add what is in the types that `s` declares, and the class arguments in its
    /// expressions.
    fn statement(&mut self, s: &'a Statement, scope: Scope<'a>) {
        // The labels of an enum are only in the block.
        let in_block = Scope {
            in_block: true,
            ..scope
        };
        each_declared_type(s, &mut |dt| self.types(dt, in_block));
        for_each_stmt_expr(s, &mut |e| {
            for_each_sub_expr(e, &mut |e| {
                if let ExprKind::Specialization(d) = &e.kind {
                    self.text(d, scope);
                }
            });
        });
    }

    /// Keep the arguments of the class that `d` names. An expression has them as a text,
    /// which `record` parses.
    fn text(&mut self, d: &xezim_core::ast::expr::SpecializationData, scope: Scope<'a>) {
        let class = super::reader::name_of(&d.base).map(|name| name.itself());
        let class = class.and_then(|name| self.classes.get_key_value(name));
        if let Some((class, _)) = class {
            self.texts.push((class, d.type_args_text.clone(), scope));
        }
    }

    /// The types and the class arguments in `e`.
    fn expression(&mut self, e: &'a Expression, scope: Scope<'a>) {
        visit_expr(e, &mut |e| match &e.kind {
            ExprKind::TypeLiteral(dt) => self.types(dt, scope),
            ExprKind::Specialization(d) => self.text(d, scope),
            _ => {}
        });
    }

    /// The labels and the class arguments in the type `dt`.
    fn types(&mut self, dt: &'a DataType, scope: Scope<'a>) {
        each_range(dt, &mut |left, right| {
            self.expression(left, scope);
            self.expression(right, scope);
        });
        match dt {
            DataType::Struct(su) => {
                (su.members.iter()).for_each(|m| self.types(&m.data_type, scope));
            }
            DataType::Enum(et) => {
                let mut before = None;
                for m in &et.members {
                    let label = Label {
                        of: et,
                        init: m.init.as_ref(),
                        before,
                        span: m.name.span,
                    };
                    let name = m.name.name.as_str();
                    before = Some(name);
                    let count = |e: &Expression| super::own_value(e).and_then(|v| v.to_i64());
                    // §6.19.2: `N[2]` and `N[3:4]` stand for the labels N0, N1, N3 and N4.
                    let Some((from, to)) = &m.range else {
                        self.add(name, scope, What::Label(label));
                        continue;
                    };
                    self.add(name, scope, What::Label(label));
                    let (from, to) = (count(from).unwrap_or(0), count(to).unwrap_or(0));
                    for at in from.min(to)..=from.max(to).min(from.min(to) + 4096) {
                        self.add(format!("{name}{at}"), scope, What::Label(label));
                    }
                }
            }
            DataType::TypeReference {
                name, type_args, ..
            } => {
                for class in &name.scopes {
                    self.arguments(&class.name.name, class.type_args.iter(), scope);
                }
                self.arguments(&name.name.name, type_args.iter(), scope);
            }
            _ => {}
        }
    }

    /// §8.25: `args` as the values of the parameters of `class`, which `scope` gives it.
    fn arguments(
        &mut self,
        class: &str,
        args: impl Iterator<Item = &'a Expression>,
        scope: Scope<'a>,
    ) {
        for (at, arg) in args.enumerate() {
            let (name, arg) = match &arg.kind {
                ExprKind::NamedArg(d) => match &d.expr {
                    Some(e) => (Some(d.name.name.as_str()), &**e),
                    None => continue,
                },
                _ => (None, arg),
            };
            self.expression(arg, scope);
            self.wants(arg);
            self.argument(class, (at, name), scope, What::Argument(arg));
        }
    }

    /// The names in the type `dt`.
    fn wants_names_of(&mut self, dt: &DataType) {
        each_type_name(dt, &mut |name| self.wanted.push(name.itself().to_string()));
    }

    /// The names in `arg`, when it is a vector type, or else its own.
    fn wants(&mut self, arg: &Expression) {
        if let Some(dt) = vector_arg(arg) {
            self.wants_names_of(dt);
        }
        let name = match &arg.kind {
            ExprKind::TypeLiteral(dt) => match &**dt {
                DataType::TypeReference { name, .. } => Some(Name::of_type(name)),
                _ => None,
            },
            _ => super::reader::name_of(arg),
        };
        self.wanted
            .extend(name.map(|name| name.itself().to_string()));
    }

    /// `arguments` for those of a base class or a module.
    fn values(
        &mut self,
        of: &str,
        args: impl Iterator<Item = (Option<&'a str>, &'a ParamValue)>,
        scope: Scope<'a>,
    ) {
        for (at, (name, arg)) in args.enumerate() {
            let is_class = self.classes.contains_key(of);
            let what = match arg {
                ParamValue::Expr(e) => {
                    let (name, e) = match &e.kind {
                        ExprKind::NamedArg(d) if d.expr.is_some() => {
                            (Some(d.name.name.as_str()), d.expr.as_deref().unwrap_or(e))
                        }
                        _ => (name, e),
                    };
                    self.expression(e, scope);
                    self.wants(e);
                    let what = match is_class {
                        true => What::Argument(e),
                        false => What::Override(e),
                    };
                    self.argument(of, (at, name), scope, what);
                    continue;
                }
                ParamValue::Type(dt) => {
                    self.types(dt, scope);
                    if matches!(dt, DataType::IntegerVector { .. }) {
                        self.wants_names_of(dt);
                    }
                    What::Given(dt)
                }
            };
            self.argument(of, (at, name), scope, what);
        }
    }

    /// §23.10.2: the values that an instance gives the parameters of `module`.
    fn overrides(&mut self, module: &str, params: &'a [ParamConnection], scope: Scope<'a>) {
        let mut args = Vec::new();
        for param in params {
            match param {
                ParamConnection::Named { name, value } => {
                    args.extend(value.iter().map(|v| (Some(name.name.as_str()), v)));
                }
                ParamConnection::Ordered(value) => args.extend(value.iter().map(|v| (None, v))),
            }
        }
        self.values(module, args.into_iter(), scope);
    }

    /// §23.11: the parameters that each `bind` gives, written in the scope of its target.
    fn binds(&mut self, elab: &'a ElaboratedModule) {
        if elab.resolved_binds.is_empty() {
            return;
        }
        let instances = elab.instances.iter();
        let mut modules: HashMap<&str, &str> = instances
            .map(|i| (i.path.as_ref(), i.def_name.as_ref()))
            .collect();
        modules.insert("", &elab.name);
        let mut seen = HashSet::default();
        for (path, binds) in &elab.resolved_binds {
            let around = modules.get(path.as_str()).copied().unwrap_or_default();
            for bound in binds.iter().map(|b| &b.instantiation) {
                let module = bound.module_name.name.as_str();
                if seen.insert((around, module, bound.span.start)) {
                    let scope = Scope {
                        class: None,
                        around,
                        in_block: false,
                        is_early: false,
                    };
                    self.overrides(module, bound.params.as_deref().unwrap_or_default(), scope);
                }
            }
        }
    }

    /// Add `what` for the parameter of the class or module `of` with the place or the
    /// name `at`.
    fn argument(
        &mut self,
        of: &str,
        (at, name): (usize, Option<&'a str>),
        scope: Scope<'a>,
        what: What<'a>,
    ) {
        let mut found: Vec<(&'a str, &'a str)> = Vec::new();
        let mut add = |of: &'a str, params: &mut dyn Iterator<Item = &'a ParameterDeclaration>| {
            let mut names = params.filter(|p| !p.local).flat_map(names_of);
            let param = match name {
                Some(name) => names.find(|n| *n == name),
                None => names.nth(at),
            };
            found.extend(param.map(|param| (of, param)));
        };
        for c in self.classes.get(of).into_iter().flatten() {
            add(&c.declared.name.name, &mut c.declared.params.iter());
        }
        let module = match self.definitions.get(of) {
            Some(SourceDefinition::Module(m)) => Some((&m.name.name, &m.params, &m.items)),
            Some(SourceDefinition::Interface(i)) => Some((&i.name.name, &i.params, &i.items)),
            Some(SourceDefinition::Program(p)) => Some((&p.name.name, &p.params, &p.items)),
            _ => None,
        };
        if let Some((module, params, items)) = module {
            let of_items = items.iter().filter_map(|item| match item {
                ModuleItem::ParameterDeclaration(p) => Some(p),
                _ => None,
            });
            add(module, &mut params.iter().chain(of_items));
        }
        for (of, param) in found {
            let declaration = Declaration { of, scope, what };
            let of_name = self.declared.entry(param.into()).or_default();
            of_name.push(declaration);
        }
    }

    /// §23.10.1: `defparam param = e`. A module with a parameter of the name can be it.
    fn defparam(&mut self, param: &'a Expression, e: &'a Expression, scope: Scope<'a>) {
        let Some(name) = super::reader::name_of(param).map(|name| name.itself()) else {
            return;
        };
        let scope = Scope {
            is_early: true,
            ..scope
        };
        for (of, def) in self.definitions {
            if !matches!(
                def,
                SourceDefinition::Package(_) | SourceDefinition::Class(_)
            ) {
                self.argument(of, (0, Some(name)), scope, What::Override(e));
            }
        }
    }

    /// The names that `reader` doesn't read, or that use one.
    fn unread(self, reader: &Reader<'_>) -> Unread {
        let wanted = self.wanted.iter();
        let mut todo: Vec<(String, As)> = wanted
            .flat_map(|name| [As::Itself, As::Call].map(|what| (name.clone(), what)))
            .collect();
        let mut seen: HashSet<(String, As)> = HashSet::default();
        let mut graph = Graph::default();
        let mut used = Vec::new();
        let mut unsure = Vec::new();
        while let Some((name, what)) = todo.pop() {
            if !seen.insert((name.clone(), what)) {
                continue;
            }
            for d in self.declared.get(name.as_str()).into_iter().flatten() {
                let mut uses = Uses::default();
                let Some(is_read) = self.reads((&name, d), what, reader, &mut uses) else {
                    continue;
                };
                uses.retain(|used| {
                    !matches!(used.what, As::Variable | As::Number)
                        || !self.has_size(used, (what, d), reader)
                });
                let is_read = is_read
                    && (matches!(what, As::Argument | As::Member)
                        || (uses.iter()).all(|used| self.has_value(used, (what, d), reader)));
                let is_sure = self.is_sure(d);
                let node = graph.add((name.clone(), what), is_sure.then_some(d.of), is_read);
                if !is_sure {
                    unsure.push(((name.clone(), what), d.of, node));
                }
                todo.extend(uses.iter().map(|used| (used.name.clone(), used.what)));
                used.push((node, d.scope, uses));
            }
        }
        // §27.6: a name in such a scope can be the one of a generate block there.
        for (key, scope, node) in unsure {
            let Some(of_name) = graph.names.get_mut(&key) else {
                continue;
            };
            match of_name.of.get(scope) {
                Some(of) => graph.nodes[node].users.push(*of),
                None => {
                    of_name.of.insert(scope, of_name.any);
                }
            }
        }
        self.add_imported(&mut graph, reader.elab);
        for (node, scope, uses) in used {
            let scopes = OnceCell::new();
            for used in uses {
                let key = (used.name, used.what);
                let Some(of_name) = graph.names.get(&key) else {
                    // A function of a library.
                    graph.nodes[node].is_read &= key.1 != As::Call;
                    continue;
                };
                let of = match used.scope.as_deref() {
                    None => None,
                    Some("") => (scopes.get_or_init(|| self.scopes_of(scope)).iter())
                        .find_map(|scope| of_name.of.get(scope)),
                    Some(scope) => of_name.of.get(scope),
                };
                let of = of.copied().unwrap_or(of_name.any);
                graph.nodes[of].users.push(node);
            }
        }
        graph.spread();
        let mut unread = Unread::default();
        for ((name, what), of_name) in &graph.names {
            let end = match what {
                As::Itself => "",
                As::Call => CALL,
                _ => continue,
            };
            if graph.nodes[of_name.any].is_read {
                continue;
            }
            let of = of_name.of.iter();
            let mut scopes: HashMap<String, bool> = of
                .map(|(scope, node)| (scope.to_string(), graph.nodes[*node].is_read))
                .collect();
            // §23.4: a nested module has the names of the one around it.
            for (inner, def) in self.definitions {
                let mut around = lexical_parent(def);
                while let Some(outer) = around.filter(|_| !scopes.contains_key(inner)) {
                    if let Some(is_read) = scopes.get(outer).copied() {
                        scopes.insert(inner.clone(), is_read);
                    }
                    around = self.definitions.get(outer).and_then(lexical_parent);
                }
            }
            unread.names.insert(format!("{name}{end}"), scopes);
        }
        unread
    }

    /// §26.3: give the modules and packages the nodes of the names that they import, and
    /// that they don't declare.
    fn add_imported(&self, graph: &mut Graph<'a>, elab: &ElaboratedModule) {
        let mut importers: HashMap<&str, Vec<(&'a str, Option<&String>)>> = HashMap::default();
        for (around, imports) in &elab.def_pkg_imports {
            let Some((around, _)) = self.definitions.get_key_value(around) else {
                continue;
            };
            for (package, item) in imports {
                let importers = importers.entry(package).or_default();
                importers.push((around, item.as_ref()));
            }
        }
        for ((name, _), of_name) in &mut graph.names {
            let packages = of_name.of.iter();
            let packages = packages.filter_map(|(of, node)| Some((importers.get(of)?, *node)));
            // An import of the name itself comes before the others.
            let mut found: HashMap<&str, (bool, usize)> = HashMap::default();
            for (importers, node) in packages {
                for (around, item) in importers {
                    if item.is_some_and(|item| item != name) {
                        continue;
                    }
                    let new = (item.is_some(), node);
                    let old = found.entry(around).or_insert(new);
                    if new.0 > old.0 {
                        *old = new;
                    } else if new.0 == old.0 && new.1 != old.1 {
                        old.1 = of_name.any;
                    }
                }
            }
            for (around, (_, node)) in found {
                of_name.of.entry(around).or_insert(node);
            }
        }
    }

    /// Whether a name in the scope of `d` is the one that it declares there.
    fn is_sure(&self, d: &Declaration<'a>) -> bool {
        let classes = self.classes.get(d.of).map_or(0, Vec::len);
        let others = usize::from(self.definitions.contains_key(d.of));
        let is_class = |def: &SourceDefinition| matches!(def, SourceDefinition::Class(_));
        let is_unit = self.definitions.get(d.of).is_some_and(is_class);
        let is_argument = matches!(d.what, What::Argument(_) | What::Override(_));
        (is_argument || !d.scope.in_block || d.scope.class.is_some())
            && classes + others - usize::from(is_unit) <= 1
    }

    /// §20.6.2, §26.3: whether elaboration has the size of `used` for what `d` declares, if
    /// that is a variable or, for an `As::Number`, a constant. A module that another one
    /// instantiates has only its own then, and a package its variables only for its
    /// typedefs.
    fn has_size(&self, used: &Use, (what, d): (As, &Declaration<'a>), reader: &Reader<'_>) -> bool {
        let (in_class, around) = (d.scope.class.is_some(), d.scope.around);
        let is_scoped = used.scope.as_deref().is_some_and(|scope| !scope.is_empty());
        let of_number = used.what == As::Number;
        let of_kind = || {
            let of_name = self.declared.get(used.name.as_str()).into_iter().flatten();
            of_name.filter(|d| match d.what {
                What::Constant(..) => of_number,
                What::Variable(..) => !of_number,
                _ => false,
            })
        };
        let is_in = |scope: &str| of_kind().any(|d| d.of == scope);
        let of_class = || {
            let of = self.scopes_of(d.scope).into_iter().find(|of| is_in(of));
            of.is_some_and(|of| self.classes.contains_key(of))
        };
        let elab = reader.elab;
        let of_top = elab.def_pkg_imports.get(&elab.name);
        let in_top = |d: &Declaration<'_>| {
            let mut imports = of_top.into_iter().flatten();
            d.of == UNIT
                || imports.any(|(package, item)| {
                    package == d.of && item.as_ref().is_none_or(|item| *item == used.name)
                })
        };
        // §6.19: it loses the size of a label only with the scope before it.
        if !is_scoped && of_kind().next().is_none() {
            return true;
        }
        // The uses of `(v)` and `type(v)` have no scope: no imported `v` is found for them.
        let is_early = d.scope.is_early || used.scope.is_none();
        let is_instantiated = reader.is_instantiated(around);
        match d.what {
            What::Given(_) if in_class => false,
            What::Argument(_) => true,
            // Elaboration reads it for all but the types of the properties.
            What::Constant(..)
                if in_class && !of_number && (!d.scope.is_early || what == As::Member) =>
            {
                false
            }
            // A run evaluates what else a class has.
            _ if in_class
                && what != As::Call
                && !matches!(d.what, What::Typedef(_) | What::Variable(..)) =>
            {
                true
            }
            _ if is_scoped => false,
            _ if in_class && of_class() => false,
            What::Typedef(_) if !in_class && is_in(around) => true,
            _ if elab.packages.contains(around) => of_number,
            _ if is_in(around) => true,
            What::Override(_) if !is_early => true,
            // It finds a constant that the top module imports there.
            _ if is_instantiated => of_number && !d.scope.is_early && of_kind().all(in_top),
            _ if is_in(UNIT) => true,
            What::Constant(..) | What::Label(_) | What::Override(_) => {
                !in_class && (of_number || !is_early)
            }
            What::Typedef(_) => !in_class && !is_early && around != UNIT,
            _ => false,
        }
    }

    /// §8.23, §13.4.3: whether elaboration has the value of `used` for what `d` declares. It
    /// has no classes of a module that another one instantiates, and none by the name of a
    /// typedef. For a constant or a function of a class it calls no function of a class, and
    /// for a constant it has neither the constants of such a module nor the arguments of
    /// another class.
    fn has_value(
        &self,
        used: &Use,
        (what, d): (As, &Declaration<'a>),
        reader: &Reader<'_>,
    ) -> bool {
        let (in_class, is_early) = (d.scope.class.is_some(), d.scope.is_early);
        let is_constant = in_class && matches!(d.what, What::Constant(..));
        let is_function = in_class && what == As::Call;
        // A run evaluates the others, also a parameter in its own class.
        let is_read = match d.what {
            What::Argument(_) => is_early,
            What::Constant(..) => !in_class || !is_early || what == As::Member,
            What::Variable(..) => true,
            _ => !in_class || is_function,
        };
        let Some(scope) = used.scope.as_deref().filter(|_| is_read) else {
            return true;
        };
        let has = |of: &str, is_it: fn(&Declaration<'_>) -> bool| {
            let mut of_name = self.declared.get(used.name.as_str()).into_iter().flatten();
            of_name.any(|d| d.of == of && is_it(d))
        };
        if scope.is_empty() {
            let of = |is_it| {
                self.scopes_of(d.scope)
                    .into_iter()
                    .find(|of| has(of, is_it))
            };
            return match used.what {
                As::Call if is_constant || is_function => {
                    of(|d| matches!(d.what, What::Function(_)))
                        .is_none_or(|of| !self.classes.contains_key(of))
                }
                As::Itself if is_constant => of(|d| matches!(d.what, What::Constant(..)))
                    .is_none_or(|of| !reader.is_instantiated(of)),
                _ => true,
            };
        }
        let classes = self.classes.get(scope);
        let is_type = |d: &Declaration<'_>| matches!(d.what, What::Typedef(_) | What::Type(_));
        // A class that several modules declare has the name of its module before it.
        let is_around = match self.definitions.get(scope) {
            Some(SourceDefinition::Typedef(_) | SourceDefinition::Class(_)) | None => false,
            Some(_) => classes.is_none(),
        };
        if is_around || scope == UNIT || in_class && classes.is_some() && has(scope, is_type) {
            return true;
        }
        let is_there = |c: &Class<'_>| !reader.is_instantiated(c.scope.around);
        // §8.25.1: only the class itself has its parameter without arguments.
        let is_param = |d: &Declaration<'_>| {
            d.scope.is_early && matches!(d.what, What::Constant(..) | What::Argument(_))
        };
        // §23.10.1, §27.3: a `defparam`, or what is in a generate block.
        let is_late = d.scope.in_block || is_early && matches!(d.what, What::Override(_));
        !(is_constant && used.what == As::Member)
            && !(is_late && used.what == As::Call)
            && (used.what == As::Member || !has(scope, is_param))
            && classes.is_some_and(|classes| classes.iter().all(is_there))
    }

    /// §8.13, §23.4, §23.9: the scopes in which a name in `scope` is, inner ones first.
    fn scopes_of(&self, scope: Scope<'a>) -> Vec<&'a str> {
        let mut scopes = Vec::new();
        let mut todo: Vec<&str> = scope.class.into_iter().collect();
        while let Some(class) = todo.pop() {
            if scopes.contains(&class) {
                continue;
            }
            scopes.push(class);
            for c in self.classes.get(class).into_iter().flatten() {
                let base = c.declared.extends.as_ref().map(|base| &*base.name.name);
                todo.extend(c.outer.into_iter().chain(base));
            }
        }
        let mut around = Some(scope.around);
        while let Some(scope) = around.filter(|scope| !scopes.contains(scope)) {
            scopes.push(scope);
            around = self.definitions.get(scope).and_then(lexical_parent);
        }
        scopes
    }

    /// Whether elaboration reads what `d` declares `name` for as `what`, if it does so for
    /// the names in it, which are added to `uses`. None when `d` is no such thing.
    fn reads(
        &self,
        (name, d): (&str, &Declaration<'a>),
        what: As,
        reader: &Reader<'_>,
        uses: &mut Uses,
    ) -> Option<bool> {
        let elab = reader.elab;
        let around = d.scope.around;
        let in_class = d.scope.class.is_some();
        let in_unit = !in_class && around == UNIT;
        let in_package = !in_class && elab.packages.contains(around);
        let is_folded = in_unit || in_package;
        // An instance of a module has its types made again when a class is given one.
        let in_instance = !in_class && !in_package && reader.is_instantiated(around);
        let for_range = || match in_class {
            true => For::ClassRange,
            false if in_unit => For::UnitRange,
            false if in_package || in_instance => For::Range,
            false => For::TopRange,
        };
        if what == As::Call {
            let What::Function(f) = d.what else {
                return None;
            };
            return Some(!in_unit && reader.calls(f, uses));
        }
        if what == As::Size {
            return Some(!matches!(d.what, What::Constant(..)));
        }
        if what == As::Variable {
            return Some(!matches!(d.what, What::Variable(..)));
        }
        if what == As::Number {
            return Some(!matches!(d.what, What::Constant(..) | What::Label(_)));
        }
        if what == As::Argument {
            return match d.what {
                What::Typedef(td) => {
                    if let DataType::TypeReference { name, .. } = &td.data_type {
                        uses.insert(Name::of_type(name).used(As::Argument));
                    }
                    // §23.9: it goes by the bare name of one of a module, and has no
                    // names of a class.
                    let by = (For::UnitRange, None);
                    Some(match in_class {
                        true => !self.uses_class(&td.data_type, d.scope),
                        false if in_package || in_unit => true,
                        false => {
                            !reader.has_several_widths(name)
                                && (!in_instance || reader.reads_type(&td.data_type, by, uses))
                        }
                    })
                }
                What::Type(_) if in_class || in_package => {
                    uses.insert(Name::Plain(name).used(As::Itself));
                    Some(true)
                }
                // A class has no name for it.
                What::Type(_) => Some(false),
                _ => None,
            };
        }
        if what == As::Member {
            // Elaboration has no labels of a class for that.
            if matches!(d.what, What::Label(_)) && in_class {
                return Some(false);
            }
            if matches!(d.what, What::Argument(_)) {
                return None;
            }
            let mut of_itself = Uses::default();
            let is_read = self.reads((name, d), As::Itself, reader, &mut of_itself)?;
            let is_read =
                is_read && (of_itself.iter()).all(|used| self.has_value(used, (what, d), reader));
            uses.extend(of_itself.into_iter().map(Use::as_member));
            return Some(is_read);
        }
        if what == As::Array {
            if let What::Type(dt) = d.what
                && in_class
                && !reader.is_plain(dt)
            {
                return Some(false);
            }
            // §26.3: it finds one of a package by its bare name.
            let is_elsewhere = |d: &Declaration<'_>| d.of != around && d.scope.class.is_none();
            if matches!(d.what, What::Constant(..))
                && in_package
                && self.declared[name].iter().any(is_elsewhere)
            {
                return Some(false);
            }
            let (dt, dims) = match d.what {
                What::Constant(dt, a) => (dt, a.dimensions.is_empty()),
                What::Typedef(td) => (&td.data_type, td.dimensions.is_empty()),
                What::Variable(dt, dims) => (dt, dims.is_empty()),
                What::Type(dt) | What::Given(dt) => (dt, true),
                What::Argument(e) | What::Override(e) => match &e.kind {
                    ExprKind::TypeLiteral(dt) => (&**dt, true),
                    _ => {
                        uses.extend(super::reader::name_of(e).map(|name| name.used(As::Array)));
                        return Some(true);
                    }
                },
                _ => return Some(true),
            };
            if let DataType::TypeReference { name, .. } = dt {
                uses.insert(Name::of_type(name).used(As::Array));
            }
            return Some(dims || matches!(d.what, What::Constant(..)));
        }
        Some(match d.what {
            What::Constant(dt, a) => {
                let of_value = if in_class { For::Class } else { For::Constant };
                if let DataType::TypeReference { name, .. } = dt
                    && in_package
                {
                    // §7.4.2: it has no elements of an array type there.
                    uses.insert(Name::of_type(name).used(As::Array));
                }
                reader.reads_type(dt, (for_range(), None), uses)
                    & reader.reads_dimensions(&a.dimensions, (for_range(), None), uses)
                    & (a.init.iter()).all(|e| reader.reads(e, (of_value, None), uses))
            }
            What::Typedef(td) => {
                let text = is_folded.then(|| source(elab, around, &td.name.name, td.name.span));
                let by = (for_range(), text.flatten());
                reader.reads_type(&td.data_type, by, uses)
                    & reader.reads_dimensions(&td.dimensions, by, uses)
                    & (text != Some(None))
            }
            What::Variable(dt, dims) => {
                let by = (for_range(), None);
                reader.reads_type(dt, by, uses) & reader.reads_dimensions(dims, by, uses)
            }
            What::Label(label) => {
                let text = is_folded.then(|| source(elab, around, "", label.span));
                let has_text = text != Some(None);
                let text = text.flatten();
                let of_value = match in_class {
                    true => For::ClassLabel,
                    false if in_unit => For::UnitRange,
                    false => For::Label,
                };
                uses.extend(label.before.map(|name| Name::Plain(name).used(As::Itself)));
                has_text
                    & (label.of.base_type.iter())
                        .all(|dt| reader.reads_type(dt, (for_range(), text), uses))
                    & (label.init.iter()).all(|e| reader.reads(e, (of_value, text), uses))
            }
            What::Type(dt) if in_class => {
                let mut used = Uses::default();
                let is_read = reader.reads_type(dt, (For::ArgumentRange, None), &mut used);
                if is_read {
                    uses.extend(used);
                }
                is_read || reader.reads_type(dt, (for_range(), None), uses)
            }
            What::Type(dt) => reader.reads_type(dt, (for_range(), None), uses),
            What::Given(dt) if in_class => {
                if let DataType::TypeReference { name, .. } = dt {
                    uses.insert(Name::of_type(name).used(As::Argument));
                }
                reader.reads_type(dt, (For::ArgumentRange, None), uses)
            }
            What::Given(dt) => reader.reads_type(dt, (For::UnitRange, None), uses),
            What::Function(f) => {
                let text = in_unit.then(|| source(elab, around, "", f.name.name.span));
                self.reads_types_of(f, (for_range(), text.flatten()), reader, uses)
                    & (text != Some(None))
            }
            What::Argument(e) => match &e.kind {
                ExprKind::TypeLiteral(dt) => match &**dt {
                    DataType::TypeReference {
                        dimensions, name, ..
                    } => {
                        uses.insert(Name::of_type(name).used(As::Argument));
                        reader.reads_type(dt, (For::Class, None), uses) && dimensions.is_empty()
                    }
                    // Only an object that a class builds has the sizes in it.
                    _ => {
                        reader.reads_type(dt, (For::ArgumentRange, None), uses)
                            && (in_class || !has_query(dt))
                    }
                },
                _ => {
                    uses.extend(super::reader::name_of(e).map(|name| name.used(As::Argument)));
                    reader.reads(e, (For::Argument, None), uses)
                }
            },
            What::Override(e) => match &e.kind {
                ExprKind::TypeLiteral(dt) => reader.reads_type(dt, (For::Range, None), uses),
                _ => reader.reads(e, (For::Instance, None), uses),
            },
        })
    }

    /// §8.23: whether the ranges of the type `dt`, written in the class `scope`, have a
    /// name that it or a class around it declares.
    fn uses_class(&self, dt: &DataType, scope: Scope<'a>) -> bool {
        let scopes = self.scopes_of(scope);
        let is_of_class = |name: &str| {
            let mut of_name = self.declared.get(name).into_iter().flatten();
            of_name.any(|d| scopes.contains(&d.of) && self.classes.contains_key(d.of))
        };
        let mut is_used = false;
        let mut find = |name: Name<'_>| is_used |= is_of_class(name.itself());
        match dt {
            DataType::TypeReference { .. } => each_range(dt, &mut |left, right| {
                each_name(left, &mut find);
                each_name(right, &mut find);
            }),
            _ => each_type_name(dt, &mut find),
        }
        is_used
    }

    /// Whether elaboration reads the types in `f`. A run has the source of its other
    /// expressions.
    fn reads_types_of(
        &self,
        f: &'a FunctionDeclaration,
        by: (For<'_>, Option<&str>),
        reader: &Reader<'_>,
        uses: &mut Uses,
    ) -> bool {
        let mut is_read = reader.reads_type(&f.return_type, by, uses);
        let used = |e: &Expression, uses: &mut Uses| {
            each_name(e, &mut |name| {
                uses.insert(name.used(As::Itself));
            });
        };
        for port in &f.ports {
            is_read &= reader.reads_type(&port.data_type, by, uses)
                & reader.reads_dimensions(&port.dimensions, by, uses);
            port.default.iter().for_each(|e| used(e, uses));
        }
        for s in f.items.iter() {
            is_read &= has_no_local_name(s);
            each_declaration(s, &mut |dt, dims| {
                is_read &=
                    reader.reads_type(dt, by, uses) & reader.reads_dimensions(dims, by, uses);
            });
            for_each_stmt_expr(s, &mut |e| used(e, uses));
        }
        is_read
    }
}

/// Whether a range in the type `dt` has a size of a type or a variable.
fn has_query(dt: &DataType) -> bool {
    let mut is_found = false;
    each_range(dt, &mut |left, right| {
        for e in [left, right] {
            for_each_sub_expr(e, &mut |e| is_found |= super::is_query(e));
        }
    });
    is_found
}

/// The parameters that `p` declares.
fn names_of(p: &ParameterDeclaration) -> Vec<&str> {
    match &p.kind {
        ParameterKind::Data { assignments, .. } => {
            assignments.iter().map(|a| a.name.name.as_str()).collect()
        }
        ParameterKind::Type { assignments } => {
            assignments.iter().map(|a| a.name.name.as_str()).collect()
        }
    }
}

/// §23.4: the module or interface around the nested one `def`.
fn lexical_parent(def: &SourceDefinition) -> Option<&str> {
    match def {
        SourceDefinition::Module(m) => m.lexical_parent.as_deref(),
        SourceDefinition::Interface(i) => i.lexical_parent.as_deref(),
        _ => None,
    }
}

/// The text of the file with a declaration of `name` at `span` in the package `around`
/// or the compilation unit.
fn source<'e>(elab: &'e ElaboratedModule, around: &str, name: &str, span: Span) -> Option<&'e str> {
    let is_here = |text: &&String| {
        let here = text.get(span.start as usize..span.end as usize);
        let name = Name::of_text(name).itself();
        here.is_some_and(|here| name.is_empty() || here.trim_start_matches('\\').trim() == name)
    };
    let at = elab.src_file_of_module.get(around);
    let own = at.and_then(|at| elab.source_texts.get(*at as usize));
    let text = own
        .filter(is_here)
        .or_else(|| elab.source_texts.iter().find(is_here));
    text.map(String::as_str)
}

/// Call `f` with the statements directly in `s`.
fn each_inner<'a>(s: &'a Statement, f: &mut dyn FnMut(&'a Statement)) {
    match &s.kind {
        StatementKind::If {
            then_stmt,
            else_stmt,
            ..
        } => {
            f(then_stmt);
            else_stmt.iter().for_each(|s| f(s));
        }
        StatementKind::Case { items, .. } => items.iter().for_each(|item| f(&item.stmt)),
        StatementKind::For { body, .. }
        | StatementKind::Foreach { body, .. }
        | StatementKind::While { body, .. }
        | StatementKind::DoWhile { body, .. }
        | StatementKind::Repeat { body, .. }
        | StatementKind::Forever { body } => f(body),
        StatementKind::TimingControl { stmt, .. } | StatementKind::Wait { stmt, .. } => f(stmt),
        StatementKind::SeqBlock { stmts, .. } | StatementKind::ParBlock { stmts, .. } => {
            stmts.iter().for_each(f)
        }
        StatementKind::RandCase { items } => items.iter().for_each(|(_, s)| f(s)),
        _ => {}
    }
}

/// Call `f` with the types that `s` declares variables and typedefs of.
fn each_declared_type<'a>(s: &'a Statement, f: &mut dyn FnMut(&'a DataType)) {
    match &s.kind {
        StatementKind::VarDecl { data_type, .. } => f(data_type),
        StatementKind::Typedef(td) => f(&td.data_type),
        _ => each_inner(s, &mut |s| each_declared_type(s, f)),
    }
}

/// Call `f` with the type and the dimensions of each variable of `s`.
fn each_declaration<'a>(
    s: &'a Statement,
    f: &mut dyn FnMut(&'a DataType, &'a [UnpackedDimension]),
) {
    match &s.kind {
        StatementKind::VarDecl {
            data_type,
            declarators,
            ..
        } => (declarators.iter()).for_each(|d| f(data_type, &d.dimensions)),
        _ => each_inner(s, &mut |s| each_declaration(s, f)),
    }
}

/// Whether `s` declares no constant or typedef.
fn has_no_local_name(s: &Statement) -> bool {
    let mut is_free = !matches!(
        s.kind,
        StatementKind::ParamDecl { .. } | StatementKind::Typedef(_)
    );
    each_inner(s, &mut |s| is_free &= has_no_local_name(s));
    is_free
}

/// The declarations that were read, by their names.
#[derive(Default)]
struct Graph<'a> {
    nodes: Vec<Node>,
    names: HashMap<(String, As), OfName<'a>>,
}

struct Node {
    is_read: bool,
    /// The nodes that aren't read if this one isn't.
    users: Vec<usize>,
}

struct OfName<'a> {
    /// The node of what each scope declares.
    of: HashMap<&'a str, usize>,
    /// The node for any of them.
    any: usize,
}

impl<'a> Graph<'a> {
    /// The node of a declaration `key` in the scope `of`, or in one that isn't known.
    fn add(&mut self, key: (String, As), of: Option<&'a str>, is_read: bool) -> usize {
        let nodes = &mut self.nodes;
        let mut new = |users| {
            nodes.push(Node {
                is_read: true,
                users,
            });
            nodes.len() - 1
        };
        let of_name = self.names.entry(key).or_insert_with(|| OfName {
            of: HashMap::default(),
            any: new(Vec::new()),
        });
        let any = of_name.any;
        let node = match of {
            Some(of) => *(of_name.of.entry(of)).or_insert_with(|| new(vec![any])),
            None => new(vec![any]),
        };
        self.nodes[node].is_read &= is_read;
        node
    }

    /// Mark the users of each node that isn't read.
    fn spread(&mut self) {
        let unread = |at: &usize| !self.nodes[*at].is_read;
        let mut todo: Vec<usize> = (0..self.nodes.len()).filter(unread).collect();
        while let Some(at) = todo.pop() {
            for user in std::mem::take(&mut self.nodes[at].users) {
                if std::mem::replace(&mut self.nodes[user].is_read, false) {
                    todo.push(user);
                }
            }
        }
    }
}
