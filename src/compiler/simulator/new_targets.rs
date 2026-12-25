//! §8.7, §23.9: the declaration that the target of a `new` names.

use super::elaborate::ElaboratedClass;
use super::*;
use crate::ast::decl::{ClassMethodKind, FunctionPort};
use crate::ast::stmt::ForInit;

/// What the text around `x = new` declares `x` as.
#[derive(Debug, Clone)]
pub(crate) enum TargetDecl {
    /// A local, a formal or a return variable of this type, or a collection of
    /// it for `x[i] = new`. `plain` is its class, when that has no parameters.
    Local { dt: DataType, plain: Option<String> },
    /// None of them: a property, or a variable of the module, of this type.
    Outside(Option<DataType>),
    /// Two bodies of a scope have the place.
    Unknown,
}

/// The target of each `new` of the design, by the place of its name, which is
/// one in its file: with the scope of the body, an instance or a class, where
/// two bodies have the place and declare it differently.
#[derive(Debug, Default)]
pub struct NewTargets(HashMap<(u32, u32), Vec<(String, TargetDecl)>>);

impl NewTargets {
    /// The target of the `new` whose name is `name`, in a body of `scope` where several
    /// have the place.
    pub(crate) fn get(
        &self,
        name: &crate::ast::Identifier,
        scope: Option<&str>,
    ) -> Option<&TargetDecl> {
        match self.0.get(&(name.span.start, name.span.end))?.as_slice() {
            [(_, only)] => Some(only),
            all => Some(&all.iter().find(|(s, _)| Some(s.as_str()) == scope)?.1),
        }
    }

    /// Keep one entry where all bodies declare the same.
    fn settle(&mut self) {
        for all in self.0.values_mut().filter(|all| all.len() > 1) {
            let texts: Vec<String> = all.iter().map(|(_, d)| format!("{d:?}")).collect();
            if texts.iter().all(|t| *t == texts[0]) {
                all.truncate(1);
                continue;
            }
            let mut first = HashMap::default();
            for i in 0..all.len() {
                let at = *first.entry(all[i].0.clone()).or_insert(i);
                if texts[at] != texts[i] {
                    all[at].1 = TargetDecl::Unknown;
                }
            }
        }
    }
}

/// The name that is the target of a `new`, and its type if it is a local.
type Found<'a> = (&'a crate::ast::Identifier, Option<&'a DataType>);

/// A walk over one body, with the declarations in scope.
#[derive(Default)]
struct Scopes<'a> {
    /// Name, type, and whether it is a collection of that type.
    names: Vec<(&'a str, &'a DataType, bool)>,
    found: Vec<Found<'a>>,
}

impl<'a> Scopes<'a> {
    /// The target of each `new` in the body `items` with these `ports`, and
    /// the return variable `result` of a function.
    fn found(
        result: Option<(&'a str, &'a DataType)>,
        ports: &'a [FunctionPort],
        items: &'a [Statement],
    ) -> Vec<Found<'a>> {
        let mut scopes = Self::default();
        let ports = ports
            .iter()
            .map(|p| (&*p.name.name, &p.data_type, !p.dimensions.is_empty()));
        let result = result.map(|(name, dt)| (name, dt, false));
        scopes.names.extend(result.into_iter().chain(ports));
        items.iter().for_each(|s| scopes.stmt(s));
        scopes.found
    }

    /// Note the target of `target = new` with its declaration: the innermost
    /// one so far of the name, or none, for a name from outside of the body.
    fn assign(&mut self, target: &'a Expression, value: &Expression) {
        let whole = Simulator::collection_of(target);
        if let ExprKind::Ident(h) = &whole.kind
            && h.root.is_none()
            && let [seg] = h.path.as_slice()
            && Simulator::static_new_args(value).is_some()
        {
            let element = !std::ptr::eq(whole, target) || !seg.selects.is_empty();
            let mut around = self.names.iter().rev();
            match around.find(|(n, ..)| *n == seg.name.name) {
                // A collection can be one by its typedef.
                Some(&(_, dt, is_coll)) if element || !is_coll => {
                    self.found.push((&seg.name, Some(dt)));
                }
                Some(_) => {}
                None => self.found.push((&seg.name, None)),
            }
        }
    }

    /// Add the targets of the `new`s in `s` to `found`, and the variables that
    /// it declares to `names`. Those of a block or a loop are in scope up to its
    /// end only, so `names` is cut back to its length at the start (`mark`); a
    /// declaration itself returns before, as it is for the statements after it.
    fn stmt(&mut self, s: &'a Statement) {
        let mark = self.names.len();
        let mut inner = Simulator::sub_stmts(s);
        match &s.kind {
            StatementKind::VarDecl {
                data_type,
                declarators,
                ..
            } => {
                for d in declarators {
                    let coll = !d.dimensions.is_empty();
                    self.names.push((&d.name.name, data_type, coll));
                    let init = d.init.as_deref().and_then(Simulator::static_new_args);
                    if init.is_some() && !coll {
                        self.found.push((&d.name, Some(data_type)));
                    }
                }
                return;
            }
            StatementKind::BlockingAssign { lvalue, rvalue } => self.assign(lvalue, rvalue),
            StatementKind::For { init, .. } => {
                for i in init {
                    match i {
                        ForInit::VarDecl {
                            data_type, name, ..
                        } => self.names.push((&name.name, data_type, false)),
                        ForInit::Assign { lvalue, rvalue } => self.assign(lvalue, rvalue),
                    }
                }
            }
            StatementKind::RandCase { items } => inner.extend(items.iter().map(|(_, s)| s)),
            StatementKind::RsAction { body } => inner.push(body),
            StatementKind::Assertion(a) => {
                inner.extend(a.action.iter().chain(&a.else_action).map(|s| &**s));
            }
            StatementKind::WaitOrder { pass, fail, .. } => {
                inner.extend(pass.iter().chain(fail).map(|s| &**s));
            }
            _ => {}
        }
        inner.into_iter().for_each(|s| self.stmt(s));
        self.names.truncate(mark);
    }
}

impl Simulator {
    /// Find the declaration that the target of each `new` names. At run time
    /// the tables of the names have one declaration of a name at a time, which
    /// a call, a block or another process changes.
    pub(super) fn collect_new_targets(&mut self) {
        let m = &self.module;
        if m.classes.is_empty() {
            return;
        }
        let mut targets = NewTargets::default();
        let mut add = |scope: &str, class: Option<&ElaboratedClass>, found: Vec<Found>| {
            for (name, dt) in found {
                let decl = match dt {
                    Some(dt) => {
                        let is_param = matches!(dt, DataType::TypeReference { name, .. }
                            if class.is_some_and(|c| c.type_param_names.contains(&name.name.name)));
                        let plain = self.typeref_class_name(dt).filter(|_| !is_param);
                        TargetDecl::Local {
                            dt: dt.clone(),
                            plain: plain.filter(|c| !self.class_is_parameterized(c)),
                        }
                    }
                    // Before a run gives the name a formal's type.
                    None => TargetDecl::Outside(m.var_decl_types.get(&name.name).cloned()),
                };
                // Text that the elaboration wrote has no place.
                if name.span.start < name.span.end {
                    let place = targets.0.entry((name.span.start, name.span.end));
                    place.or_default().push((scope.to_string(), decl));
                }
            }
        };
        // The scope that a call of `name` runs in, see `enter_free_task_scope`.
        let around = |name: &str| name.rsplit_once('.').map_or("", |(s, _)| s).to_string();
        // The body of an instance is made from the shared text only where the
        // text has a `new`.
        let builds = |s: &[Statement]| !Scopes::found(None, &[], s).is_empty();
        for (key, f) in m.functions.iter().filter(|(_, f)| builds(&f.items)) {
            let name = f.name.name.name.as_str();
            let items = m.resolved_function_items(key, f);
            let found = Scopes::found(Some((name, &f.return_type)), &f.ports, &items);
            add(&around(name), None, found);
        }
        for (key, t) in m.tasks.iter().filter(|(_, t)| builds(&t.items)) {
            let items = m.resolved_task_items(key, t);
            let found = Scopes::found(None, &t.ports, &items);
            add(&around(&t.name.name.name), None, found);
        }
        let mut seen = HashSet::default();
        for cd in m.classes.values() {
            if !seen.insert(Arc::as_ptr(&cd.methods) as usize) {
                continue;
            }
            for method in cd.methods.values() {
                let found = match &method.kind {
                    ClassMethodKind::Task(t) => Scopes::found(None, &t.ports, &t.items),
                    ClassMethodKind::Function(f)
                    | ClassMethodKind::PureVirtual(f)
                    | ClassMethodKind::Extern(f) => {
                        let result = (f.name.name.name.as_str(), &f.return_type);
                        Scopes::found(Some(result), &f.ports, &f.items)
                    }
                };
                add(&cd.name, Some(&**cd), found);
            }
        }
        let mut process = |scope: &str, s: &Statement| {
            add(
                scope,
                None,
                Scopes::found(None, &[], std::slice::from_ref(s)),
            );
        };
        let initial = m.initial_blocks.iter().chain(&m.final_blocks);
        let initial = initial.chain(&m.static_init_blocks);
        for b in initial.chain(&m.program_initial_blocks) {
            process(&b.scope, &b.stmt);
        }
        for b in &m.always_blocks {
            process(&b.scope, &b.stmt);
        }
        let builds = |s: &Statement| builds(std::slice::from_ref(s));
        for p in m.pending_initial.iter().filter(|p| builds(&p.source)) {
            process(&p.scope(), &p.materialize_ref().stmt);
        }
        for d in &self.deferred_always {
            match d {
                DeferredAlways::Eager(b) => process(&b.scope, &b.stmt),
                DeferredAlways::Lazy { lazy, .. } if builds(&lazy.src.source) => {
                    let b = lazy.src.materialize_ref();
                    process(&b.scope, &b.stmt);
                }
                DeferredAlways::Lazy { .. } => {}
            }
        }
        targets.settle();
        self.new_targets = Arc::new(targets);
    }

    /// The declaration that `target`, of a `new`, or its collection names.
    pub(super) fn new_target(&self, target: &Expression) -> Option<&TargetDecl> {
        match &Self::collection_of(target).kind {
            ExprKind::Ident(h) => self.new_target_at(h),
            _ => None,
        }
    }

    /// The target of a `new` with the name `name`, in the running class or instance.
    pub(super) fn new_target_at(&self, name: &HierarchicalIdentifier) -> Option<&TargetDecl> {
        let [seg] = name.path.as_slice() else {
            return None;
        };
        let instance = self.activation_scope.borrow();
        let scope = self.writing_class().or(instance.as_deref());
        self.new_targets.get(&seg.name, scope)
    }

    /// The class that a local `target` of a `new` is declared with.
    pub(super) fn new_local_class(&self, target: &Expression) -> Option<String> {
        match self.new_target(target)? {
            TargetDecl::Local { dt, .. } => self.derive_var_decl_class_name(dt),
            _ => None,
        }
    }

    /// The class that `target` of a `new` is declared with. A caller's local
    /// of the name is another variable (§23.9).
    pub(super) fn new_class(&self, target: &Expression) -> Option<String> {
        self.new_local_class(target).or_else(|| {
            let is_outside = matches!(self.new_target(target), Some(TargetDecl::Outside(_)));
            self.expr_type_name(target, is_outside)
        })
    }

    /// The `#(...)` arguments of the class of a local declared as `dt`.
    pub(super) fn local_type_args(&self, dt: &DataType) -> Option<Vec<Expression>> {
        self.written_type_args(dt).or_else(|| match dt {
            DataType::TypeReference { name, .. } => {
                self.resolve_typeref_class_with_type_args(name)?.1
            }
            _ => None,
        })
    }
}
