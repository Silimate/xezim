//! §6.20.3, §23.9: the vector types that specialize a class, as the default
//! of its type parameter (`class C #(type T = logic [W-1:0])`) or as an
//! argument (`C #(logic [W-1:0]) c;`).
//!
//! Such a type is carried as text, and a `W` in the text is read from the
//! design's table, which has the top module's. The declaration that writes
//! the type can be in another scope with a `W` of its own. Before the first
//! specialization is keyed, every bound gets the values its names have where
//! it is written. A type with a name that the tables do not place there stays
//! as it is, and is noted: values of that type are not cut to a width.

use super::arguments::{same_number, scope_leaf};
use super::type_width_consts::{
    arg_expr_mut, bare_type_name, for_each_range_expr, int_expr, is_string_param, queried_type,
    queries_type, query_arg_text, value_expr, width_is_literal,
};
use super::*;
use crate::ast::decl::{FunctionPort, ParamValue};
use crate::ast::types::{DataType, PackedDimension};
use crate::class_type_ranges::{
    actual, fold_parts, integer, is_query, map_names, scopes_of, selects_number, value_of,
};
use crate::elaborate::{const_eval_i64_with_params_env, eval_const_expr_val_env};

/// The scope that writes a type.
#[derive(Clone, Copy)]
enum Site<'a> {
    Class(&'a str),
    /// The module, generate block or package that declares the name.
    Around(&'a str),
}

/// What a name in a bound is where the type is written.
enum Named {
    Constant(Value),
    /// A parameter or constant of the class, which its objects have.
    Member,
    Unplaced,
}

impl Named {
    /// The constant that `value` finds where the name is not placed.
    fn or_else(self, value: impl FnOnce() -> Option<Value>) -> Self {
        match self {
            Named::Unplaced => value().map_or(Named::Unplaced, Named::Constant),
            named => named,
        }
    }
}

/// What `settle_type` does to a type.
enum Settled {
    Same,
    Changed(DataType),
    Unplaced,
}

/// The names in the text of a type.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    let around = |c: char| !(c.is_alphanumeric() || c == '_' || c == '$');
    text.split(around).map(str::to_string)
}

/// The parameters of `class`, a nested one, whose arguments need the running design.
#[derive(Default)]
struct OpenArgs {
    class: Option<std::sync::Arc<super::elaborate::ElaboratedClass>>,
    params: Vec<String>,
}

/// The literal for `v` in the text of an argument.
fn value_text(v: &Value) -> String {
    let sign = if v.is_signed { "s" } else { "" };
    match v.to_i64() {
        _ if v.is_real => format!("{:?}", v.to_f64()),
        Some(n) if v.is_signed && i32::try_from(n).is_ok() => n.to_string(),
        _ => format!("{}'{sign}h{}", v.width, v.to_hex()),
    }
}

/// Whether `cd` gives its base a vector type with a bound that is no number.
pub(super) fn sizes_base(cd: &super::elaborate::ElaboratedClass) -> bool {
    let mut texts = (cd.extends_type_args.iter()).filter(|t| t.contains('[') && !t.contains('#'));
    texts.any(|t| vector_fragment_width(t).is_none())
}

impl Simulator {
    /// Give the bounds of the design's type parameter defaults and class type
    /// arguments their values (see the module's text).
    pub(super) fn settle_type_args(&mut self) {
        self.settle_nested_class_args();
        self.pass_outer_params_on();
        let mut names: Vec<String> = self.module.classes.keys().cloned().collect();
        names.sort_unstable();
        for cname in &names {
            self.settle_class_type_args(cname);
        }

        let args = self.module.class_type_args.iter();
        let named = args.filter(|(_, a)| Self::names_constants(a));
        let mut keys: Vec<String> = named.map(|(k, _)| k.clone()).collect();
        keys.sort_unstable();
        let twins = Self::scoped_twins(&keys, &[':']);
        for key in &keys {
            let mut args = self.module.class_type_args[key].clone();
            let signal = self.module.signals.get(key);
            let class = signal.and_then(|s| s.type_name.clone());
            // A package's variable is in the table under its bare name too.
            let span = |k: &str| Self::arg_span(&self.module.class_type_args[k]);
            let mut scoped = twins.get(key.as_str()).into_iter().flatten();
            let whole = scoped.find(|k| span(k) == span(key));
            let site = Site::Around(whole.copied().unwrap_or(key));
            if self.settle_args(&mut args, class.as_ref().map(|c| c.as_str()), site) {
                self.module.class_type_args.insert(key.clone(), args);
            }
        }

        // The elements of an array of objects are built from its declared type.
        for (key, args) in &self.module.class_type_args {
            if let Some(DataType::TypeReference { type_args, .. }) =
                self.module.var_decl_types.get_mut(key)
                && Self::arg_span(args).is_some()
                && Self::arg_span(args) == Self::arg_span(type_args)
            {
                type_args.clone_from(args);
            }
        }

        self.settle_typedef_args();
    }

    /// §6.20.2, §13.4.3: evaluate the constants that elaboration left for the
    /// start, for the arguments that read them. One without a value stays x.
    fn settle_deferred_consts(&mut self) {
        for (name, init) in std::mem::take(&mut self.module.deferred_param_exprs) {
            let value = self.constant_expr_value(&init);
            let width = self.lookup_signal_width(&name);
            let width = width.unwrap_or_else(|| value.as_ref().map_or(32, |v| v.width));
            match value {
                Some(v) => {
                    let v = v.resize(width);
                    self.set_signal_value_by_name(&name, v.clone());
                    self.module.parameters.insert(name, v);
                }
                None => {
                    self.set_signal_value_by_name(&name, Value::new(width));
                    self.module.deferred_param_exprs.push((name, init));
                }
            }
        }
    }

    /// §8.23, §8.25: note the arguments of the classes around a nested class
    /// (`P #(10)::N n;`) as those of the variable or property that has it as
    /// its type: a nested class has the parameters of the class around it.
    fn settle_nested_class_args(&mut self) {
        self.settle_nested_typedefs();
        let outer_args = Self::has_outer_args;
        let types = &self.module.typedef_types;
        let nested = types.iter().filter(|(_, dt)| outer_args(dt));
        let aliases: HashSet<&str> = nested.map(|(k, _)| scope_leaf(k)).collect();
        let is_alias = |dt: &DataType| {
            matches!(dt, DataType::TypeReference { name, .. }
            if aliases.contains(scope_leaf(&name.name.name)))
        };

        let mut vars = Vec::new();
        for (key, dt) in &self.module.var_decl_types {
            let whole;
            // The scope that writes the first `outer` arguments, which are all but
            // for `p10::N #(5) n;`: `n` writes its own ones.
            let (at, dt, outer) = if outer_args(dt) {
                (key.as_str(), dt, usize::MAX)
            } else if is_alias(dt)
                && let Some((at, target)) = self.typedef_around(key, dt)
                && outer_args(target)
            {
                (at, target, usize::MAX)
            } else if let Some((at, target, outer)) = self.outer_typedef(key, dt) {
                whole = target;
                (at, &whole, outer)
            } else {
                continue;
            };
            if let Some(mut args) = self.scoped_class_type_args(dt) {
                let split = outer.min(args.len());
                let (outer, own) = args.split_at_mut(split);
                let outer = self.settle_values(outer, dt, self.site_of(at));
                let own = self.settle_values(own, dt, self.site_of(key));
                vars.push((key.clone(), args, split, [outer, own], at.to_string()));
            }
        }
        let mut members = Vec::new();
        for (cname, cd) in &self.module.classes {
            for (prop, dt) in &cd.property_types {
                if let Some(args) = self.sibling_class_type_args(cname, dt) {
                    members.push((cname.clone(), prop.clone(), args, OpenArgs::default(), None));
                    continue;
                }
                let (at, dt) = if outer_args(dt) {
                    (None, dt)
                } else if is_alias(dt)
                    && let DataType::TypeReference { name, .. } = dt
                    && let Some(target) = cd.typedef_targets.get(&name.name.name)
                    && outer_args(target)
                {
                    (None, target)
                } else if is_alias(dt)
                    && let Some((at, target)) = self.typedef_around(cname, dt)
                    && outer_args(target)
                {
                    (Some(at), target)
                } else {
                    continue;
                };
                if let Some(mut args) = self.scoped_class_type_args(dt) {
                    let site = at.map_or(Site::Class(cname), |at| self.site_of(at));
                    let calls = self.settle_values(&mut args, dt, site);
                    let at = at.map(str::to_string);
                    members.push((cname.clone(), prop.clone(), args, calls, at));
                }
            }
        }
        let open = vars.iter().flat_map(|(_, _, _, calls, _)| calls);
        let mut open = open.chain(members.iter().map(|(_, _, _, calls, _)| calls));
        if open.any(|calls| !calls.params.is_empty()) {
            self.settle_deferred_consts();
        }
        for (key, mut args, split, [open_outer, open_own], at) in vars {
            let (outer, own) = args.split_at_mut(split);
            self.settle_calls(outer, &open_outer, self.site_of(&at));
            self.settle_calls(own, &open_own, self.site_of(&key));
            self.module.class_type_args.insert(key, args);
        }
        for (cname, prop, mut args, calls, at) in members {
            let site = (at.as_deref()).map_or(Site::Class(&cname), |at| self.site_of(at));
            self.settle_calls(&mut args, &calls, site);
            if let Some(cd) = self.module.classes.get_mut(&cname) {
                let cd = std::sync::Arc::make_mut(cd);
                cd.property_type_args.insert(prop, args);
            }
        }
    }

    /// Whether a class around the type `dt` has arguments (`P #(10)::N`).
    fn has_outer_args(dt: &DataType) -> bool {
        matches!(dt, DataType::TypeReference { name, .. }
            if name.scopes.iter().any(|s| !s.type_args.is_empty()))
    }

    /// §6.18, §8.23, §8.25: put the values of the arguments in the typedefs of nested
    /// classes (`typedef P #(W + 2)::N t;`) in their place, as those are looked up where
    /// the typedef is. An argument that has none stays as written.
    fn settle_nested_typedefs(&mut self) {
        let mut found = Vec::new();
        let types = self.module.typedef_types.iter();
        let scoped = types.filter(
            |(_, dt)| matches!(dt, DataType::TypeReference { name, .. } if name.has_scope()),
        );
        let mut keys: Vec<&String> = scoped.map(|(key, _)| key).collect();
        keys.sort_unstable();
        for key in keys {
            let dt = &self.module.typedef_types[key];
            // `p10::N #(5)` has only its own arguments here: `p10` is a typedef too.
            let (whole, outer) = if Self::has_outer_args(dt) {
                (dt.clone(), 0)
            } else if let Some((_, whole, outer)) = self.outer_typedef(key, dt) {
                (whole, outer)
            } else {
                continue;
            };
            if self.nested_class(&whole).is_some()
                && let Some(mut args) = self.scoped_class_type_args(&whole)
            {
                let mut args = args.split_off(outer.min(args.len()));
                self.settle_args_in(&mut args, self.site_of(key), &mut Vec::new());
                let open = self.settle_values(&mut args, &whole, self.site_of(key));
                found.push((key.clone(), args, open));
            }
        }
        if found.is_empty() {
            return;
        }
        if found.iter().any(|(_, _, open)| !open.params.is_empty()) {
            self.settle_deferred_consts();
        }
        let mut settled = HashMap::default();
        for (key, mut args, open) in found {
            self.settle_calls(&mut args, &open, self.site_of(&key));
            let mut dt = self.module.typedef_types[&key].clone();
            Self::put_nested_args(&mut dt, args);
            settled.insert(key, dt);
        }
        // The typedef of a module instance (`u.t`) or a package is in the table under its
        // bare name too, which has no scope to look the arguments up in.
        let keys: Vec<String> = settled.keys().cloned().collect();
        let twins = Self::scoped_twins(&keys, &[':', '.']);
        let place = |dt: &DataType| match dt {
            DataType::TypeReference { name, .. } => Some((name.span.start, name.span.end)),
            _ => None,
        };
        let texts = |dt: &DataType| -> Vec<Option<String>> {
            let args = self.scoped_class_type_args(dt).unwrap_or_default();
            args.iter().map(|a| self.expr_to_spec_fragment(a)).collect()
        };
        let mut shared = Vec::new();
        for (name, scoped) in twins {
            let Some(own) = settled.get(name) else {
                continue;
            };
            let scoped = scoped.iter().map(|k| &settled[*k]);
            let mut scoped = scoped.filter(|dt| place(dt) == place(own));
            let Some(first) = scoped.next() else {
                continue;
            };
            // Instances with other values each have their own.
            let first_texts = texts(first);
            let dt = match scoped.all(|dt| texts(dt) == first_texts) {
                true => first.clone(),
                false => self.module.typedef_types[name].clone(),
            };
            shared.push((name.to_string(), dt));
        }
        settled.extend(shared);
        for (key, dt) in &mut self.referenced_class_typedefs {
            if let Some(new) = settled.get(key) {
                dt.clone_from(new);
            }
        }
        self.module.typedef_types.extend(settled);
        self.typedef_target_cache.borrow_mut().clear();
    }

    /// Put the values `settled`, as `scoped_class_type_args` lists the arguments of `dt` and
    /// of the classes around it, in the place of those. One without a value stays.
    fn put_nested_args(dt: &mut DataType, settled: Vec<Expression>) {
        let DataType::TypeReference {
            name, type_args, ..
        } = dt
        else {
            return;
        };
        let outer = name.scopes.iter_mut().flat_map(|s| &mut s.type_args);
        let given = outer.chain(type_args).filter(|a| Self::is_given_arg(a));
        for (arg, new) in given.zip(settled) {
            let ExprKind::NamedArg(new) = new.kind else {
                continue;
            };
            let Some(value) = new.expr else {
                continue;
            };
            if let ExprKind::NamedArg(named) = &mut arg.kind {
                named.expr = Some(value);
            } else {
                *arg = *value;
            }
        }
    }

    /// Whether `scoped_class_type_args` has the argument `a`: it drops empty ones and `.W()`.
    fn is_given_arg(a: &Expression) -> bool {
        match &a.kind {
            ExprKind::Empty => false,
            ExprKind::NamedArg(arg) => arg.expr.is_some(),
            _ => true,
        }
    }

    /// §6.18, §8.13: the class and arguments of `extends t`, where a class
    /// around `sub` declares `typedef inner #(4) t;`.
    fn extends_alias(
        &self,
        sub: &super::elaborate::ElaboratedClass,
    ) -> Option<(String, Vec<Expression>)> {
        let classes = &self.module.classes;
        let mut name = sub.extends.as_ref()?;
        let mut around = classes.get(sub.enclosing.as_ref()?)?;
        for _ in 0..64 {
            let Some(target) = around.typedef_targets.get(name) else {
                around = classes.get(around.enclosing.as_ref()?)?;
                continue;
            };
            match target {
                DataType::TypeReference {
                    name: to,
                    type_args,
                    ..
                } if !to.has_scope() => {
                    name = &to.name.name;
                    if classes.contains_key(name) {
                        return Some((name.clone(), type_args.clone()));
                    }
                }
                _ => return None,
            }
        }
        None
    }

    /// §8.13, §8.23: `class sub extends inner #(3)`, both nested in one class
    /// with parameters: `inner` has those before its own, and `sub` passes
    /// the ones it has on.
    fn pass_outer_params_on(&mut self) {
        let classes = &self.module.classes;
        let outer = |sub: &super::elaborate::ElaboratedClass| {
            let alias = self.extends_alias(sub);
            let base = classes.get(alias.as_ref().map_or(sub.extends.as_deref()?, |(b, _)| b))?;
            let outer = &classes.get(base.enclosing.as_deref()?)?.param_order;
            let common = base.enclosing.as_deref();
            let mut around = self.classes_around(sub.enclosing.as_deref()?);
            let passed = !outer.is_empty()
                && base.param_order.starts_with(outer)
                && sub.param_order.starts_with(outer);
            (passed && around.any(|c| Some(c) == common)).then(|| (outer.clone(), alias))
        };
        let found = classes.iter();
        let found = found.filter_map(|(n, sub)| Some((n.clone(), outer(sub)?)));
        for (name, (outer, alias)) in found.collect::<Vec<_>>() {
            // A computed argument (`W-4`) is spelled as in `extends inner #(W-4)`,
            // and one with no text (`f(W)`) has the same mark as there.
            let text = |a: &Expression| {
                let known = self.expr_to_spec_fragment(a);
                let known = known.or_else(|| query_arg_text(&ParamValue::Expr(a.clone())));
                known.unwrap_or_else(|| match &a.kind {
                    ExprKind::NamedArg(arg) => format!(".{}(<unknown>)", arg.name.name),
                    _ => "<unknown>".to_string(),
                })
            };
            let args = alias.iter().flat_map(|(_, args)| args);
            let texts: Vec<String> = args.map(text).collect();
            let Some(sub) = self.module.classes.get_mut(&name) else {
                continue;
            };
            let sub = std::sync::Arc::make_mut(sub);
            if let Some((base, args)) = alias {
                sub.extends = Some(base);
                sub.extends_type_args = texts;
                sub.extends_param_values = args.iter().cloned().map(ParamValue::Expr).collect();
                sub.extends_args = args;
            }
            let named = (sub.extends_type_args.iter()).any(|a| Self::named_spec_arg(a).is_some());
            let arg = |p: &String| {
                let value = Self::flat_name_ident(p.clone(), crate::ast::Span::dummy());
                match named {
                    true => Self::named_arg(p.clone(), value),
                    false => value,
                }
            };
            let text = |p: &String| match named {
                true => format!(".{p}({p})"),
                false => p.clone(),
            };
            if sub.extends_args.len() == sub.extends_type_args.len() {
                sub.extends_args.splice(0..0, outer.iter().map(arg));
            }
            sub.extends_type_args.splice(0..0, outer.iter().map(text));
            let values = outer.iter().map(|p| ParamValue::Expr(arg(p)));
            sub.extends_param_values.splice(0..0, values);
        }
    }

    /// The class that the scoped name `dt` stands for. The name of a nested
    /// class can hold its scope already (`N` of `P` where another class has
    /// an `N` too).
    fn nested_class(
        &self,
        dt: &DataType,
    ) -> Option<&std::sync::Arc<crate::compiler::elaborate::ElaboratedClass>> {
        let DataType::TypeReference { name, .. } = dt else {
            return None;
        };
        let classes = &self.module.classes;
        let found = classes.get(&name.qualified());
        found.or_else(|| classes.get(&name.name.name))
    }

    /// The typedef that `dt`, the type of the declaration `key`, names: its
    /// name in the table and its type.
    fn typedef_around(&self, key: &str, dt: &DataType) -> Option<(&str, &DataType)> {
        match dt {
            DataType::TypeReference { name, .. } => self.named_typedef(key, &name.qualified()),
            _ => None,
        }
    }

    /// The typedef `name` that the declaration `key` sees: its name in the table and
    /// its type.
    fn named_typedef(&self, key: &str, name: &str) -> Option<(&str, &DataType)> {
        let types = &self.module.typedef_types;
        let entry = |k: &str| types.get_key_value(k).map(|(k, dt)| (k.as_str(), dt));
        let mut scope = key;
        while let Some(at) = scope.rfind(['.', ':']) {
            if let Some(found) = entry(&format!("{}{name}", &scope[..=at])) {
                return Some(found);
            }
            scope = scope[..at].trim_end_matches(':');
        }
        entry(name)
    }

    /// §6.18, §8.23: for `p10::N #(5) n;`, where `typedef P #(10) p10;`, the name of
    /// the typedef in the table, the type written out (`P #(10)::N #(5)`), and how many
    /// arguments the typedef gives. None when the type `dt` of the declaration `key`
    /// doesn't start with a typedef that has arguments.
    fn outer_typedef(&self, key: &str, dt: &DataType) -> Option<(&str, DataType, usize)> {
        let DataType::TypeReference { name, .. } = dt else {
            return None;
        };
        let first = name
            .scopes
            .first()
            .filter(|first| first.type_args.is_empty())?;
        let (at, target) = self.named_typedef(key, &first.name.name)?;
        let DataType::TypeReference {
            name: to,
            type_args,
            ..
        } = target
        else {
            return None;
        };
        if type_args.is_empty() {
            return None;
        }
        let mut whole = dt.clone();
        if let DataType::TypeReference { name, .. } = &mut whole {
            name.scopes[0].name = to.name.clone();
            name.scopes[0].type_args = type_args.clone();
        }
        let outer = type_args.iter().filter(|a| Self::is_given_arg(a));
        let outer = outer.count();
        Some((at, whole, outer))
    }

    /// The scope that writes the typedef or variable `key`.
    fn site_of<'a>(&self, key: &'a str) -> Site<'a> {
        match key.rsplit_once("::") {
            Some((c, _)) if self.module.classes.contains_key(c) => Site::Class(c),
            _ => Site::Around(key),
        }
    }

    /// Give the names in the value arguments among `args` of the nested class
    /// `dt`, written in `site`, their values. The result has those that need
    /// more than that (`f()`), see `settle_calls`.
    fn settle_values(&self, args: &mut [Expression], dt: &DataType, site: Site<'_>) -> OpenArgs {
        let mut params = Vec::new();
        let class = self.nested_class(dt);
        let is_type = |p: &str| class.is_some_and(|c| c.type_param_names.iter().any(|t| t == p));
        let is_text = |p: &str| class.is_some_and(|c| is_string_param(c, p));
        for arg in args {
            let ExprKind::NamedArg(d) = &mut arg.kind else {
                continue;
            };
            let Some(e) = d.expr.as_deref_mut().filter(|_| !is_type(&d.name.name)) else {
                continue;
            };
            let mut seen = HashMap::default();
            let is_text = is_text(&d.name.name);
            let is_known = |n: &String| matches!(self.argument_name(n, site), Named::Constant(_));
            if self.place_names(e, site, &mut seen, &mut false) && seen.keys().all(is_known) {
                Self::put_values(e, &seen, is_text);
            } else {
                params.push(d.name.name.clone());
            }
        }
        OpenArgs {
            class: class.cloned(),
            params,
        }
    }

    /// §8.25, §11.2.1, §13.4.3: evaluate the arguments `open` among `args`,
    /// written in `site`, for a call of a constant
    /// function, a member of a structure or a `$bits`. One that reads a
    /// parameter of the class it is in waits for the object. One without a
    /// known value is left open (`.W()`), see `open_type_args`.
    fn settle_calls(&mut self, args: &mut [Expression], open: &OpenArgs, site: Site<'_>) {
        for arg in args {
            let ExprKind::NamedArg(d) = &mut arg.kind else {
                continue;
            };
            let param = open.params.iter().find(|p| **p == d.name.name);
            let (Some(e), Some(param)) = (d.expr.as_deref_mut(), param) else {
                continue;
            };
            let to = open.class.as_deref().map(|class| (class, param.as_str()));
            let is_text = to.is_some_and(|(class, param)| is_string_param(class, param));
            if let Some(value) = self.argument_value(e, site, to) {
                d.expr = value.map(|v| Box::new(value_expr(&v, is_text)));
            }
        }
    }

    /// The function `name` that the module instance or generate block around
    /// the declaration `key` has.
    fn function_around(&self, key: &str, name: &str) -> Option<String> {
        let scopes = std::iter::successors(Some(key), |k| Some(k.rsplit_once('.')?.0)).skip(1);
        let mut functions = scopes.map(|scope| format!("{scope}.{name}"));
        functions.find(|f| self.module.functions.contains_key(f))
    }

    /// The signal `name` that the declaration `key` of a module instance sees
    /// there, or the one of the parent that a port `name` was merged into.
    fn signal_around(&self, key: &str, name: &str) -> Option<String> {
        let instance = self.instance_around(key)?.0;
        let scopes = std::iter::successors(Some(key), |k| Some(k.rsplit_once('.')?.0)).skip(1);
        let mut names = scopes
            .take_while(|scope| scope.len() >= instance.len())
            .map(|scope| format!("{scope}.{name}"));
        let is_stored = |n: &str| {
            self.signal_name_to_id.contains_key(n)
                || self.array_bounds_opt(n).is_some()
                || self.array_2d_opt(n).is_some()
                || self.array_nd_opt(n).is_some()
        };
        let aliases = &self.module.port_aliases;
        let mut signal = names.find(|n| is_stored(n) || aliases.contains_key(n))?;
        for _ in 0..64 {
            if is_stored(&signal) {
                return Some(signal);
            }
            signal = aliases.get(&signal)?.to_string();
        }
        None
    }

    /// The value of the constant expression `e`, written in `site` for the
    /// parameter `to` of a class, as far as it has one. None: a parameter of the
    /// class `site` is part of it.
    fn argument_value(
        &mut self,
        e: &mut Expression,
        site: Site<'_>,
        to: Option<(&super::elaborate::ElaboratedClass, &str)>,
    ) -> Option<Option<Value>> {
        let (Site::Class(key) | Site::Around(key)) = site;
        let mut names = Vec::new();
        Self::arg_names(e, &mut names);
        let (mut kept, mut other) = (Vec::new(), Vec::new());
        Self::walk_operands(e, &mut |e| match &e.kind {
            // An array or a structure stays, for what reads it.
            ExprKind::Index { expr, .. } => Self::arg_names(expr, &mut kept),
            ExprKind::RangeSelect(d) => Self::arg_names(&d.expr, &mut kept),
            ExprKind::MemberAccess(d) if matches!(d.expr.kind, ExprKind::Ident(_)) => {
                Self::arg_names(&d.expr, &mut kept);
            }
            ExprKind::SystemCall(d)
                if matches!(
                    d.name.as_str(),
                    "$size" | "$left" | "$right" | "$low" | "$high" | "$increment"
                ) =>
            {
                d.args.iter().for_each(|x| Self::arg_names(x, &mut kept));
            }
            ExprKind::Call(d) if matches!(d.func.kind, ExprKind::Ident(_)) => {
                Self::arg_names(&d.func, &mut kept);
            }
            // These are names of scopes and types too.
            ExprKind::SystemCall(d) if !d.name.starts_with("$__") => {
                d.args.iter().for_each(|x| Self::arg_names(x, &mut other));
            }
            ExprKind::Ident(h) if h.path.len() > 1 => Self::arg_names(e, &mut other),
            ExprKind::TypeLiteral(_) | ExprKind::Specialization(_) => {
                Self::arg_names(e, &mut other);
            }
            _ => {}
        });
        let mut texts = HashMap::default();
        for name in names {
            let (is_kept, is_other) = (kept.contains(&name), other.contains(&name));
            let named = match (is_kept, is_other) {
                (true, _) => Named::Unplaced,
                (_, true) => self.placed_name(&name, site),
                _ => self.argument_name(&name, site),
            };
            let written = match named {
                Named::Member => return None,
                Named::Constant(v) => {
                    texts.insert(name.clone(), value_text(&v));
                    value_expr(&v, false)
                }
                Named::Unplaced => {
                    let flat = self.function_around(key, &name);
                    if let Some(flat) = flat.or_else(|| self.signal_around(key, &name)) {
                        texts.insert(name.clone(), flat.clone());
                        Self::flat_name_ident(flat, e.span)
                    } else if self.module.elided_port_leaves.contains(&name)
                        || !(is_kept || is_other)
                    {
                        return Some(None);
                    } else {
                        continue;
                    }
                }
            };
            Self::subst_ident_expr(e, &name, &written);
        }
        // `C #(N)::t` has its arguments as text.
        crate::elaborate::for_each_sub_expr_mut(e, &mut |e| {
            if let ExprKind::Specialization(d) = &mut e.kind {
                d.type_args_text = map_names(&d.type_args_text, &mut |n| texts.get(n).cloned());
            }
        });
        let scope = key.rsplit_once('.').map(|(scope, _)| scope.to_string());
        let hint = self.name_resolve_hint.replace(scope.clone());
        let activation = self.activation_scope.replace(scope);
        let package = key.rsplit_once("::").map(|(p, _)| p.to_string());
        let package = package.filter(|p| self.module.packages.contains(p));
        self.pkg_scope_stack.push(package);
        let in_class = matches!(site, Site::Class(_));
        if in_class {
            self.class_context_stack.push(Some(key.to_string()));
            self.this_stack.push(None);
        }
        let value = match to {
            Some((class, param)) => {
                let value = self.muted_value(|sim| sim.eval_param_arg(class, param, e, None));
                value.map(|v| self.fit_to_literal_type(class, param, v))
            }
            None => self.constant_expr_value(e),
        };
        if in_class {
            self.this_stack.pop();
            self.class_context_stack.pop();
        }
        self.pkg_scope_stack.pop();
        self.activation_scope.replace(activation);
        self.name_resolve_hint.replace(hint);
        Some(value)
    }

    /// §13.4.3: the value of `e`, a call of a constant function for example,
    /// whose system tasks are ignored. None when it isn't known.
    pub(super) fn constant_expr_value(&mut self, e: &Expression) -> Option<Value> {
        self.muted_value(|sim| sim.eval_expr(e))
    }

    /// The value that `eval` finds, as `constant_expr_value`.
    fn muted_value(&mut self, eval: impl FnOnce(&mut Self) -> Value) -> Option<Value> {
        let muted = std::mem::replace(&mut self.checkpoint_muted, true);
        let evaluating = std::mem::replace(&mut self.in_const_param_eval, true);
        let shown = self.output.len();
        let value = eval(self);
        self.output.truncate(shown);
        self.in_const_param_eval = evaluating;
        self.checkpoint_muted = muted;
        (!value.has_xz()).then_some(value)
    }

    /// §6.20.2, §8.25: a literal for the value that the parameter `param` of `class`
    /// gets from the argument `e`. None when it is not known.
    pub(super) fn constant_arg(
        &mut self,
        class: &super::elaborate::ElaboratedClass,
        param: &str,
        e: &Expression,
    ) -> Option<Expression> {
        use super::type_width_consts::{is_string_param, value_expr};
        // §10.9: an assignment pattern has no value without its type.
        if matches!(e.kind, ExprKind::AssignmentPattern(..)) {
            return None;
        }
        let value = self.muted_value(|sim| sim.eval_param_arg(class, param, e, None))?;
        let value = self.fit_to_literal_type(class, param, value);
        Some(value_expr(&value, is_string_param(class, param)))
    }

    /// §8.25, §10.8: `value` as the type of the parameter `param` of `class` holds it. The
    /// same `value` when the range of the type goes by a constant or another parameter.
    fn fit_to_literal_type(
        &self,
        class: &super::elaborate::ElaboratedClass,
        param: &str,
        value: Value,
    ) -> Value {
        let ty = self
            .class_param_decl_type(&class.name, param)
            .map(|dt| self.resolve_dt(&dt));
        match ty {
            Some(DataType::IntegerAtom { .. }) => {}
            Some(dt) if Self::packed_dims_are_literal(&dt) => {}
            _ => return value,
        }
        self.fit_class_value_param(class, param, value, None)
    }

    /// `fit_to_literal_type` of the number `text` in the name of a specialization: `9` and
    /// `1` name one for a `bit [2:0]`.
    pub(super) fn fit_number(
        &self,
        class: &super::elaborate::ElaboratedClass,
        param: &str,
        text: String,
    ) -> String {
        let Ok(number) = text.parse::<i64>() else {
            return text;
        };
        let value = self.fit_to_literal_type(class, param, Self::signed_i64_value(number));
        match value.to_i64() {
            // -1 for a `bit [63:0]`.
            Some(n) if n < 0 && !value.is_signed => format!("{value}"),
            _ => Self::value_spec_arg(&value, false),
        }
    }

    /// §8.23, §8.25: the arguments `args` of `class`, one nested in a class
    /// with parameters, without those that are not known. None when all are.
    /// Those have no expression: `settle_calls` took it. A `.W()` of the
    /// source never gets here, as the parser drops it.
    pub(super) fn open_type_args(
        &self,
        class: &super::elaborate::ElaboratedClass,
        args: &[Expression],
    ) -> Option<Vec<Expression>> {
        let around = self.module.classes.get(class.enclosing.as_deref()?)?;
        let known = |a: &&Expression| !matches!(&a.kind, ExprKind::NamedArg(d) if d.expr.is_none());
        let known: Vec<Expression> = args.iter().filter(known).cloned().collect();
        (known.len() < args.len() && !around.param_order.is_empty()).then_some(known)
    }

    /// Whether the running method is one of an object that `is_open`, or a
    /// static one called through such an object or its type.
    pub(super) fn runs_open(&self) -> bool {
        let running = || self.this_stack.iter().rposition(Option::is_some);
        self.has_open_objects
            && running().is_some_and(|at| match self.this_stack[at] {
                Some(0) => self.static_open == Some((at, true)),
                this => this.is_some_and(|h| self.is_open_at(h)),
            })
    }

    /// Whether the formals of a method called now on `handle`, 0 for a static
    /// one, are those of an open object.
    pub(super) fn call_is_open(&self, handle: usize) -> bool {
        self.has_open_objects
            && match (handle, self.static_open) {
                (0, Some((at, is_open))) if at == self.this_stack.len() => is_open,
                (0, _) => self.runs_open(),
                _ => self.is_open_at(handle),
            }
    }

    /// Whether the static `prop`, stored as `key`, is one of the open object
    /// or class whose method runs.
    pub(super) fn cell_is_open(&self, key: &str, prop: &str) -> bool {
        self.runs_open() && {
            let this = self.this_stack.last().copied().flatten();
            let own = match this.and_then(|h| self.heap.get(h)?.as_ref()) {
                Some(o) => self.static_prop_key_spec(&o.class_name, prop, o.spec()),
                None => self.static_prop_key(self.writing_class().unwrap_or(""), prop),
            };
            own.as_deref() == Some(key)
        }
    }

    /// `concrete_type_width` of the type `name` that the running method gives
    /// something of its own: in an open object, the default of a parameter
    /// can size it.
    pub(super) fn width_here(&self, name: &str) -> Option<u32> {
        if self.runs_open() && vector_fragment_width(name).is_some() {
            return None;
        }
        self.concrete_type_width(name)
    }

    /// The type parameter `name` of the running method, as `width_here`.
    pub(super) fn binding_here(&self, name: &str) -> Option<String> {
        let bound = self.resolve_type_param_binding(name)?;
        Some(match self.runs_open() {
            true => Self::open_binding(bound),
            false => bound,
        })
    }

    /// The type `text` that the object `handle` binds, see `open_binding`.
    pub(super) fn type_at(&self, handle: usize, text: String) -> String {
        match self.has_open_objects && self.is_open_at(handle) {
            true => Self::open_binding(text),
            false => text,
        }
    }

    /// Whether the object `handle` is open: a parameter in its type has no value.
    pub(super) fn is_open_at(&self, handle: usize) -> bool {
        matches!(self.heap.get(handle), Some(Some(o)) if o.is_open())
    }

    /// Whether the class type arguments `args` that the running method writes
    /// name a parameter of its class, in an object that `is_open`.
    pub(super) fn args_are_open(&self, args: &[Expression]) -> bool {
        let mut names = Vec::new();
        self.runs_open()
            && self.writing_class().is_some_and(|class| {
                args.iter().for_each(|a| Self::arg_names(a, &mut names));
                self.names_param(class, &names, 0)
            })
    }

    /// Whether an open object does not know the size of elements of type `dt`,
    /// written in `class`: a type parameter bound to a vector, or a typedef of
    /// it. `W` has its default there, as in the type of a scalar.
    pub(super) fn elem_is_unsized(&self, class: &str, dt: &DataType) -> bool {
        let of = |name| self.class_typedef_target_chain(class, name);
        let name = bare_type_name(dt);
        let name = name.map(|n| of(n).and_then(|(_, to)| bare_type_name(to)).unwrap_or(n));
        let bound = name.and_then(|n| self.resolve_type_param_binding(n));
        bound.is_some_and(|b| vector_fragment_width(&b).is_some())
    }

    /// `args_are_open` of the type `text`.
    pub(super) fn type_is_open(&self, text: &str) -> bool {
        self.runs_open()
            && (self.writing_class())
                .is_some_and(|c| self.names_param(c, &words(text).collect::<Vec<_>>(), 0))
    }

    /// Whether the running method has a local, scalar or collection, `name`.
    pub(super) fn is_local_name(&self, name: &str) -> bool {
        self.frame_scalar_shadows(name) || self.dyn_name_lookup(name).is_some_and(|k| k != name)
    }

    /// Whether `target = new`, where the declaration of `target` has the type
    /// `name`, builds an open object: the one that has or runs `target` is
    /// open, and the type names a parameter of the class that declares it.
    pub(super) fn target_is_open(&self, target: &Expression, name: &str) -> bool {
        if !self.has_open_objects {
            return false;
        }
        let target = Self::collection_of(target);
        let member = Self::split_trailing_member(target);
        let owner = member.and_then(|(of, _)| self.eval_handle_expr(&of));
        let class = match owner.and_then(|h| self.heap.get(h)?.as_ref()) {
            Some(object) => Some(object.class_name.as_str()),
            None => self.writing_class(),
        };
        let (Some(class), Some(prop)) = (class, Self::leaf_ident_name(target)) else {
            return false;
        };
        let mut names = vec![name.to_string()];
        let mut decl = class;
        let (is_local, has_args) = match self.new_target(target) {
            Some(TargetDecl::Local { dt, .. }) => (true, self.local_type_args(dt).is_some()),
            Some(TargetDecl::Outside(_)) => (false, false),
            _ => (
                self.is_local_name(&prop),
                self.var_type_args.contains_key(&prop),
            ),
        };
        if owner.is_none() && is_local {
            // `T x;` has the class that `T` is bound to, and no arguments.
            if name.contains('#') && !has_args {
                return self.runs_open();
            }
        } else if let Some(cd) = self.class_up(class, |cd| cd.properties.contains_key(&prop)) {
            decl = &cd.name;
            names.extend(cd.properties[&prop].type_name.as_deref().cloned());
            let args = cd.property_type_args.get(&prop);
            (args.into_iter().flatten()).for_each(|a| Self::arg_names(a, &mut names));
        }
        owner.map_or_else(|| self.runs_open(), |h| self.is_open_at(h))
            && self.names_param(decl, &names, 0)
    }

    /// Whether one of `names`, written in `class`, is a parameter of the class
    /// or of one it extends, the class itself, or a typedef that names one.
    pub(super) fn names_param(&self, class: &str, names: &[String], depth: u32) -> bool {
        names.iter().any(|n| {
            let is_param = self.class_up(class, |cd| cd.param_order.contains(n));
            if n == class || is_param.is_some() {
                return true;
            }
            for around in self.classes_around(class).filter(|_| depth < 16) {
                if let Some((c, dt)) = self.class_local_typedef_decl(around, n) {
                    let mut names = Vec::new();
                    Self::type_names(dt, &mut names);
                    return self.names_param(c, &names, depth + 1);
                }
            }
            false
        })
    }

    /// Whether `dt`, written in `class`, names a parameter that can size it.
    pub(super) fn dt_names_param(&self, class: &str, dt: &DataType) -> bool {
        let mut names = Vec::new();
        Self::type_names(dt, &mut names);
        self.names_param(class, &names, 0)
    }

    /// Adds to `out` the names in the type `dt` that can be parameters of a
    /// class: those in its packed dimensions, its own, and those in the class
    /// arguments of the type and of its scopes. A struct member and a type
    /// argument (`C #(T)::t`) are types too, so it calls itself for them.
    /// `names_param`, `dt_names_param` and `arg_names` use the names to tell
    /// whether the type depends on a parameter that an open object
    /// (`is_open_at`) has no value for.
    fn type_names(dt: &DataType, out: &mut Vec<String>) {
        Self::type_dim_idents(dt, 0, out);
        match dt {
            DataType::TypeReference {
                name, type_args, ..
            } => {
                out.push(name.name.name.clone());
                let scopes = name.scopes.iter().flat_map(|s| &s.type_args);
                (type_args.iter().chain(scopes)).for_each(|a| Self::arg_names(a, out));
            }
            DataType::Struct(su) => {
                (su.members.iter()).for_each(|m| Self::type_names(&m.data_type, out));
            }
            _ => {}
        }
    }

    /// The names in the class type argument `arg`.
    pub(super) fn arg_names(arg: &Expression, out: &mut Vec<String>) {
        let arg = match &arg.kind {
            ExprKind::NamedArg(d) => d.expr.as_deref().unwrap_or(arg),
            _ => arg,
        };
        Self::walk_operands(arg, &mut |e| match &e.kind {
            ExprKind::Ident(h) => out.extend(h.path.iter().map(|s| s.name.name.clone())),
            ExprKind::TypeLiteral(dt) => Self::type_names(dt, out),
            ExprKind::Specialization(d) => {
                out.extend(words(&d.type_args_text));
            }
            _ => {}
        });
    }

    /// The type `text` that an open object binds, without the bounds that
    /// the default of a parameter gave a vector.
    pub(super) fn open_binding(text: String) -> String {
        match text.split([' ', '[']).next() {
            Some(kind) if vector_fragment_width(&text).is_some() => kind.to_string(),
            _ => text,
        }
    }

    /// `settle_type_args` of the typedefs.
    fn settle_typedef_args(&mut self) {
        let types = &self.module.typedef_types;
        let named = types.iter().filter(|(_, dt)| Self::has_named_arg(dt));
        let mut keys: Vec<String> = named.map(|(k, _)| k.clone()).collect();
        // A typedef of a package, a class or a module instance can be in the
        // table under its bare name too: those come last.
        keys.sort_unstable_by_key(|k| (!k.contains(['.', ':']), k.clone()));
        let span = |dt: &DataType| match dt {
            DataType::TypeReference { type_args, .. } => Self::arg_span(type_args),
            _ => None,
        };
        let rows = self.referenced_class_typedefs.iter().enumerate();
        let rows: HashMap<String, usize> = rows.map(|(i, (k, _))| (k.clone(), i)).collect();
        let twins = Self::scoped_twins(&keys, &[':', '.']);
        for key in &keys {
            let mut dt = self.module.typedef_types[key].clone();
            let scoped = twins.get(key.as_str()).into_iter().flatten().copied();
            let mut scoped = scoped.filter(|k| span(&self.module.typedef_types[*k]) == span(&dt));
            if let Some(first) = scoped.next() {
                let text = |k: &str| Self::args_text(&self.module.typedef_types[k]);
                let same = scoped.all(|k| text(k) == text(first));
                let first = self.module.typedef_types[first].clone();
                if let Some(&row) = rows.get(key) {
                    self.referenced_class_typedefs[row].1 = first.clone();
                }
                if same {
                    self.module.typedef_types.insert(key.clone(), first);
                }
                continue;
            }
            let DataType::TypeReference {
                name, type_args, ..
            } = &mut dt
            else {
                continue;
            };
            let site = self.site_of(key);
            let class = name.name.name.clone();
            if !self.settle_args(type_args, Some(&class), site) {
                continue;
            }
            if let Some(&row) = rows.get(key) {
                self.referenced_class_typedefs[row].1 = dt.clone();
            }
            self.module.typedef_types.insert(key.clone(), dt);
        }
    }

    /// For each name that the scoped names among `keys` end with after one of
    /// `ends`, those names, in the order of `keys`.
    fn scoped_twins<'a>(keys: &'a [String], ends: &[char]) -> HashMap<&'a str, Vec<&'a str>> {
        let mut twins: HashMap<&str, Vec<&str>> = HashMap::default();
        for key in keys {
            for (at, end) in key.match_indices(ends) {
                let name = &key[at + end.len()..];
                twins.entry(name).or_default().push(key);
            }
        }
        twins
    }

    /// `settle_type_args` of the defaults, properties, typedefs and base of a
    /// class.
    fn settle_class_type_args(&mut self, cname: &str) {
        let Some(cd) = self.module.classes.get(cname).cloned() else {
            return;
        };
        let vector = |arg: &ParamValue| match arg {
            ParamValue::Type(dt) => !width_is_literal(dt),
            ParamValue::Expr(e) => Self::names_constants(std::slice::from_ref(e)),
        };
        // `type T = logic [N-1:0]` reads the default of `int N = W`.
        let names_value = |(_, e): &(String, Option<Expression>)| {
            e.as_ref()
                .is_some_and(|e| !matches!(e.kind, ExprKind::Number(_)))
        };
        let mut types = cd
            .property_types
            .values()
            .chain(cd.typedef_targets.values());
        let named = cd
            .type_param_default_types
            .iter()
            .any(|(_, dt)| !width_is_literal(dt))
            || cd
                .property_type_args
                .values()
                .any(|a| Self::names_constants(a))
            || cd.extends_param_values.iter().any(vector)
            || (!cd.type_param_names.is_empty() && cd.param_defaults.iter().any(names_value))
            || types.any(Self::has_named_arg);
        if !named || self.is_module_class_copy(cname, &cd) {
            return;
        }
        let site = Site::Class(cname);
        let mut new = (*cd).clone();
        let mut changed = false;
        for (p, value) in &mut new.param_defaults {
            if let Some(e) = value
                && cd.param_order.contains(p)
            {
                changed |= self.settle_value_default(e, cname);
            }
        }
        for (tp, dt) in &mut new.type_param_default_types {
            match self.settle_type(dt, site, false) {
                Settled::Same => {}
                Settled::Unplaced => {
                    let text = crate::elaborate::data_type_to_spec_fragment(dt);
                    self.note_unplaced(cname, text.into_iter().collect());
                }
                Settled::Changed(to) => {
                    *dt = to;
                    changed = true;
                    let text = crate::elaborate::data_type_to_spec_fragment(dt);
                    let slot = new.type_param_defaults.iter_mut().find(|(n, _)| n == tp);
                    if let (Some(slot), Some(text)) = (slot, text) {
                        slot.1 = text;
                    }
                }
            }
        }
        for (prop, args) in &mut new.property_type_args {
            let sig = cd.properties.get(prop);
            let class = sig.and_then(|s| Some(s.type_name.as_ref()?.as_str()));
            changed |= self.settle_args(args, class, site);
        }
        let types = new.property_types.values_mut().map(|dt| (dt, false));
        let typedefs = new.typedef_targets.values_mut().map(|dt| (dt, true));
        for (dt, is_typedef) in types.chain(typedefs) {
            if Self::has_named_arg(dt)
                && let DataType::TypeReference {
                    name, type_args, ..
                } = dt
            {
                let as_was = type_args.clone();
                let is_new = self.settle_args(type_args, Some(&name.name.name), site);
                // §8.25: the text of the arguments names the class, or else its
                // defaults.
                let mut args = type_args.iter().filter_map(Self::type_arg);
                if is_new
                    && is_typedef
                    && args.any(|dt| crate::elaborate::data_type_to_spec_fragment(dt).is_none())
                {
                    *type_args = as_was;
                    continue;
                }
                changed |= is_new;
            }
        }
        let base = cd.extends.as_deref();
        let texts = new.extends_type_args.iter_mut();
        for (text, arg) in texts.zip(&mut new.extends_param_values) {
            // As the text has it: `.T(logic [W-1:0])` keeps its label.
            let label = Self::named_spec_arg(text).map(|(n, _)| n.to_string());
            let mut written = match arg {
                ParamValue::Type(dt) => {
                    let span = crate::ast::Span::dummy();
                    Expression::new(ExprKind::TypeLiteral(Box::new(dt.clone())), span)
                }
                ParamValue::Expr(e) => e.clone(),
            };
            if !self.settle_args(std::slice::from_mut(&mut written), base, site) {
                continue;
            }
            let Some(dt) = Self::type_arg(&written) else {
                continue;
            };
            if let Some(to) = crate::elaborate::data_type_to_spec_fragment(dt) {
                *text = label.map_or(to.clone(), |n| format!(".{n}({to})"));
                *arg = match arg {
                    ParamValue::Type(_) => ParamValue::Type(dt.clone()),
                    ParamValue::Expr(_) => ParamValue::Expr(written),
                };
                changed = true;
            }
        }
        if changed {
            let new = std::sync::Arc::new(new);
            self.module.classes.insert(cname.to_string(), new);
        }
    }

    /// Give the names in `e`, the default of a value parameter of `class`,
    /// their values where the design's table has another one under the name.
    /// Whether there is one.
    fn settle_value_default(&self, e: &mut Expression, class: &str) -> bool {
        let mut seen = HashMap::default();
        if !self.place_names(e, Site::Class(class), &mut seen, &mut false) {
            return false;
        }
        seen.retain(|name, v: &mut Value| {
            let read = self.module.parameters.get(name.as_str());
            (v.is_signed && v.width == 32 && v.to_i64().is_some())
                && read.is_some_and(|r| !same_number(r, v))
        });
        !seen.is_empty() && Self::put_constants(e, &seen)
    }

    /// Whether `cname` is the entry of a class of a module that no object has:
    /// each instance of the module has its own.
    fn is_module_class_copy(&self, cname: &str, cd: &super::elaborate::ElaboratedClass) -> bool {
        let Some(m) = cd.declaring_module.as_deref() else {
            return false;
        };
        let mut paths = self.module.instances.iter().filter(|i| i.def_name == m);
        self.instance_around(cname).is_none()
            && m != self.module.name.as_str()
            && paths.all(|i| {
                let own = format!("{}.{cname}", i.path);
                self.module.classes.contains_key(&own)
            })
    }

    /// Whether `dt` is a class with an argument that `names_constants`.
    fn has_named_arg(dt: &DataType) -> bool {
        matches!(dt, DataType::TypeReference { type_args, .. } if Self::names_constants(type_args))
    }

    /// Whether a bound of a vector type among `args` is no literal.
    fn names_constants(args: &[Expression]) -> bool {
        let mut types = args.iter().filter_map(Self::type_arg);
        types.any(|dt| !width_is_literal(dt))
    }

    /// The text of the vector types among the arguments of the class `dt`.
    fn args_text(dt: &DataType) -> Vec<Option<String>> {
        let DataType::TypeReference { type_args, .. } = dt else {
            return Vec::new();
        };
        let vectors = type_args.iter().filter_map(Self::type_arg);
        vectors
            .map(crate::elaborate::data_type_to_spec_fragment)
            .collect()
    }

    /// Where the first vector type among `args` is in the source.
    fn arg_span(args: &[Expression]) -> Option<(u32, u32)> {
        args.iter().find_map(|a| match Self::type_arg(a)? {
            DataType::IntegerVector { span, .. } => Some((span.start, span.end)),
            _ => None,
        })
    }

    /// The vector type that the class argument `a` is.
    fn type_arg(a: &Expression) -> Option<&DataType> {
        match &a.kind {
            ExprKind::NamedArg(d) => Self::type_arg(d.expr.as_deref()?),
            ExprKind::TypeLiteral(dt) if matches!(**dt, DataType::IntegerVector { .. }) => Some(dt),
            _ => None,
        }
    }

    /// Settle the arguments `args` of `class`, written in `site`. Whether one
    /// changes.
    fn settle_args(
        &mut self,
        args: &mut [Expression],
        class: Option<&str>,
        site: Site<'_>,
    ) -> bool {
        let mut open = self.misread_queries(args, site);
        let changed = self.settle_args_in(args, site, &mut open);
        if let Some(class) = class {
            self.note_unplaced(class, open);
        }
        changed
    }

    /// The texts of the vectors among `args`, written in `site`, that have a `$bits` and a
    /// name with another value or type in elaboration.
    fn misread_queries(&self, args: &[Expression], site: Site<'_>) -> Vec<String> {
        let (Site::Class(at) | Site::Around(at)) = site;
        let mut texts = Vec::new();
        for a in args {
            let mut is_misread = false;
            if let Some(dt) = Self::type_arg(a) {
                for_each_range_expr(dt, &mut |e| {
                    is_misread |= queries_type(e) && self.has_misread_name(Some(at), e);
                });
            }
            if is_misread {
                texts.extend(Self::query_text(a));
            }
        }
        texts
    }

    /// The text of the vector `a` with a `$bits`.
    fn query_text(a: &Expression) -> Option<String> {
        query_arg_text(&ParamValue::Type(Self::type_arg(a)?.clone()))
    }

    /// Whether the argument `a` that a typedef gives `class` is one of `misread_queries`.
    pub(super) fn is_misread_query(&self, class: &str, a: &Expression) -> bool {
        let open = || self.unplaced_type_args.get(self.class_entity(class));
        !self.unplaced_type_args.is_empty()
            && open()
                .is_some_and(|open| Self::query_text(a).is_some_and(|text| open.contains(&text)))
    }

    /// `settle_args`, adding to `open` the text of each type left as it is.
    fn settle_args_in(
        &self,
        args: &mut [Expression],
        site: Site<'_>,
        open: &mut Vec<String>,
    ) -> bool {
        let mut changed = false;
        for a in args {
            let Some(dt) = Self::type_arg(a) else {
                continue;
            };
            let to = match self.settle_type(dt, site, true) {
                Settled::Same => continue,
                Settled::Unplaced => {
                    open.extend(crate::elaborate::data_type_to_spec_fragment(dt));
                    continue;
                }
                Settled::Changed(to) => to,
            };
            arg_expr_mut(a).kind = ExprKind::TypeLiteral(Box::new(to));
            changed = true;
        }
        changed
    }

    /// Note that the types `texts` given to `class` have no known width, nor
    /// has the type each one is as the design's table reads its names.
    fn note_unplaced(&mut self, class: &str, texts: Vec<String>) {
        for text in texts {
            let read = self.canonicalize_spec_frag(&text);
            let class = self.class_entity(class).to_string();
            let open = self.unplaced_type_args.entry(class).or_default();
            open.insert(text);
            open.insert(read);
        }
    }

    /// Whether the type `text` that the type parameter `tp`, seen in class
    /// `cname`, is bound to can have another width than its text says.
    pub(super) fn type_arg_is_unplaced(&self, cname: &str, tp: &str, text: &str) -> bool {
        if self.unplaced_type_args.is_empty() {
            return false;
        }
        let owner = self.class_up(cname, |cd| cd.type_param_names.iter().any(|t| t == tp));
        owner
            .and_then(|cd| self.unplaced_type_args.get(self.class_entity(&cd.name)))
            .is_some_and(|open| open.contains(text.trim()))
    }

    /// Whether one of the arguments `args` of `class` is a type that
    /// `type_arg_is_unplaced`, or a type parameter of the running code bound to one.
    pub(super) fn args_are_unplaced(
        &self,
        class: &super::elaborate::ElaboratedClass,
        args: &[String],
    ) -> bool {
        let is_unplaced = |(at, arg): (usize, &String)| {
            let (param, text) = match Self::named_spec_arg(arg) {
                Some((param, text)) => (param, text.trim()),
                None => (
                    class.param_order.get(at).map_or("", String::as_str),
                    arg.trim(),
                ),
            };
            // In a class of a module instance, elaboration writes the value that it read
            // for a constant (`logic[32'sb0111:0]`): that one can be wrong too.
            if text.contains('\'') && class.type_param_names.iter().any(|t| t == param) {
                return true;
            }
            let handed_on = || {
                self.writing_class()
                    .zip(self.resolve_type_param_binding(text))
            };
            !self.unplaced_type_args.is_empty()
                && (self.type_arg_is_unplaced(&class.name, param, text)
                    || handed_on().is_some_and(|(by, to)| self.type_arg_is_unplaced(by, text, &to)))
        };
        args.iter().enumerate().any(is_unplaced)
    }

    /// The vector type `dt`, written in `site` as an argument or a default, with the
    /// value of each constant its bounds name.
    fn settle_type(&self, dt: &DataType, site: Site<'_>, is_argument: bool) -> Settled {
        let DataType::IntegerVector { dimensions, .. } = dt else {
            return Settled::Same;
        };
        let (Site::Class(class) | Site::Around(class)) = site;
        let mut seen = HashMap::default();
        let mut member = false;
        for d in dimensions {
            let PackedDimension::Range { left, right, .. } = d else {
                return Settled::Same;
            };
            for e in [left, right] {
                let is_misread = || match is_argument {
                    true => self.has_misread_name(Some(class), e),
                    false => self.default_has_misread_name(class, e),
                };
                if selects_number(e)
                    || !self.selects_are_known(e)
                    || is_misread()
                    || !self.types_are_bare(class, e)
                    || !self.place_names(e, site, &mut seen, &mut member)
                {
                    return Settled::Unplaced;
                }
            }
        }
        let mut to = dt.clone();
        let DataType::IntegerVector { dimensions, .. } = &mut to else {
            return Settled::Same;
        };
        let env = crate::elaborate::ParamEnv::Overlay {
            base: &self.module.parameters,
            top: &seen,
        };
        let mut changed = false;
        for d in dimensions {
            let PackedDimension::Range { left, right, .. } = d else {
                continue;
            };
            for e in [left, right] {
                if matches!(e.kind, ExprKind::Number(_)) {
                    continue;
                }
                if !self.put_text_order(Some(class), e) {
                    return Settled::Unplaced;
                }
                let is_put = Self::put_constants(e, &seen);
                if is_put && member {
                    fold_parts(e);
                }
                if member {
                    // An object evaluates it with the widths of its operands.
                    changed |= is_put;
                    continue;
                }
                let read = &mut |e: &Expression| {
                    let array = queried_type(e);
                    let array = array.and_then(|name| self.typedef_bits(class, name));
                    match (array, is_query(e)) {
                        (Some(bits), _) => bits.map(integer),
                        (None, true) => const_eval_i64_with_params_env(e, Some(&env)).map(integer),
                        (None, false) if self.calls_are_known(class, e) => {
                            Some(eval_const_expr_val_env(e, &env))
                        }
                        (None, false) if is_argument => None,
                        (None, false) => const_eval_i64_with_params_env(e, Some(&env)).map(integer),
                    }
                };
                let Some(n) = value_of((**e).clone(), read) else {
                    return Settled::Unplaced;
                };
                **e = int_expr(n);
                changed = true;
            }
        }
        if changed {
            Settled::Changed(to)
        } else {
            Settled::Same
        }
    }

    /// Adds to `seen` the constants that the bound `e` names, and sets
    /// `member` when it names a member of the class. False when one is not
    /// known.
    fn place_names(
        &self,
        e: &Expression,
        site: Site<'_>,
        seen: &mut HashMap<String, Value>,
        member: &mut bool,
    ) -> bool {
        match &e.kind {
            ExprKind::Number(_) | ExprKind::StringLiteral(_) => true,
            ExprKind::Concatenation(parts) => {
                (parts.iter()).all(|x| self.place_names(x, site, seen, member))
            }
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => {
                self.place_names(x, site, seen, member)
            }
            ExprKind::Binary { left, right, .. } => {
                self.place_names(left, site, seen, member)
                    && self.place_names(right, site, seen, member)
            }
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => [condition, then_expr, else_expr]
                .into_iter()
                .all(|x| self.place_names(x, site, seen, member)),
            ExprKind::SystemCall(d) if d.name == "$clog2" => {
                (d.args.iter()).all(|x| self.place_names(x, site, seen, member))
            }
            ExprKind::Ident(h)
                if h.root.is_none() && h.path.len() == 1 && h.path[0].selects.is_empty() =>
            {
                let name = h.path[0].name.name.as_str();
                match self.written_name(name, site) {
                    Named::Constant(v) => {
                        seen.insert(name.to_string(), v);
                        true
                    }
                    Named::Member => {
                        *member = true;
                        true
                    }
                    Named::Unplaced => false,
                }
            }
            ExprKind::MemberAccess(d) => {
                let ExprKind::Ident(h) = &d.expr.kind else {
                    return false;
                };
                let scope = &h.path[0].name.name;
                h.root.is_none()
                    && h.path.len() == 1
                    && self.module.packages.contains(scope)
                    && self
                        .known_const(&format!("{scope}::{}", d.member.name))
                        .is_some()
            }
            // `$bits(U)` of a type of the class follows the specialization.
            _ => {
                let Site::Class(class) = site else {
                    return false;
                };
                if self.class_queries_member(class, e) || self.loses_argument(e, false) {
                    *member = true;
                    return true;
                }
                self.class_site_reads_design(class, e)
            }
        }
    }

    /// Whether `e` has a call with an argument that has no value there: a number
    /// that elaboration put for the name of an array or an unpacked struct, or an
    /// array, which only a run reads, by its plain name.
    pub(super) fn loses_argument(&self, e: &Expression, is_run: bool) -> bool {
        let is_lost = |ports: &[FunctionPort], at: usize, arg: &Expression| {
            let port = match &arg.kind {
                ExprKind::NamedArg(d) => ports.iter().find(|p| p.name.name == d.name.name),
                _ => ports.get(at),
            };
            port.is_some_and(|port| match &actual(arg).kind {
                ExprKind::Ident(_) if is_run => false,
                ExprKind::Number(_) if port.dimensions.is_empty() => {
                    self.unpacked_struct_of(&port.data_type).is_some()
                }
                _ => !port.dimensions.is_empty(),
            })
        };
        let mut found = false;
        Self::walk_operands(e, &mut |e| {
            let ExprKind::Call(call) = &e.kind else {
                return;
            };
            let takers = self
                .whole_takers
                .get_or_init(|| self.functions_taking_whole());
            let path = Self::flatten_member_path(&call.func).unwrap_or_default();
            let taking = path.last().and_then(|name| takers.get(name));
            for ports in taking.into_iter().flatten() {
                let mut args = call.args.iter().enumerate();
                found |= args.any(|(at, arg)| is_lost(ports, at, arg));
            }
        });
        found
    }

    /// The formals of the functions of the design that take an array or an
    /// unpacked struct, by the name of the function.
    fn functions_taking_whole(&self) -> HashMap<String, Vec<Vec<FunctionPort>>> {
        use crate::ast::decl::ClassMethodKind;
        let functions = self.module.functions.iter();
        let functions = functions.map(|(k, f)| (scope_leaf(k), &f.ports));
        let methods = self
            .module
            .classes
            .values()
            .flat_map(|cd| cd.methods.iter());
        let methods = methods.filter_map(|(name, m)| match &m.kind {
            ClassMethodKind::Function(f) | ClassMethodKind::Extern(f) => {
                Some((name.as_str(), &f.ports))
            }
            _ => None,
        });
        let mut out: HashMap<String, Vec<Vec<FunctionPort>>> = HashMap::default();
        for (name, ports) in functions.chain(methods) {
            let is_whole = |p: &FunctionPort| {
                !p.dimensions.is_empty() || self.unpacked_struct_of(&p.data_type).is_some()
            };
            if ports.iter().any(is_whole) {
                out.entry(name.to_string()).or_default().push(ports.clone());
            }
        }
        out
    }

    /// Whether `e` is a `$bits` of a type that `class` declares.
    fn class_queries_member(&self, class: &str, e: &Expression) -> bool {
        queried_type(e).is_some_and(|t| {
            self.class_up(class, |cd| {
                cd.type_param_names.iter().any(|n| n == t) || cd.typedef_targets.contains_key(t)
            })
            .is_some()
        })
    }

    /// §8.13, §8.25: the vector type `text` that the class `cd` gives its base,
    /// such as `logic[(M-1):0]`, with `args`, the values of the parameters of
    /// `cd`, in its bounds: `settle_type` has replaced the other constants. None
    /// for any other text, and when a name has no value.
    pub(super) fn bound_vector(
        &self,
        text: &str,
        cd: &super::elaborate::ElaboratedClass,
        args: &[String],
    ) -> Option<String> {
        text.contains('[').then_some(())?;
        let mut is_known = true;
        let text = map_names(text, &mut |name| {
            let at = cd.param_order.iter().position(|p| p == name);
            let value = at.and_then(|i| args.get(i)).filter(|v| *v != name);
            is_known &= value.is_some();
            value.map(|v| format!("({v})"))
        });
        let folded = self.fold_vector_frag_ranges(&text);
        Some(folded.filter(|_| is_known)?.replace(" [", "["))
    }

    /// §6.20.2: whether the parameters of `cd` can hold their values `args`. A
    /// signature has a value as it is given, also one that the type changes.
    pub(super) fn args_fit(&self, cd: &super::elaborate::ElaboratedClass, args: &[String]) -> bool {
        cd.param_order.iter().zip(args).all(|(name, arg)| {
            let value = arg.trim().parse().ok().map(Self::signed_i64_value);
            let fitted = value.map(|v| self.fit_class_value_param(cd, name, v, None));
            fitted.is_none_or(|v| v.to_i64().is_none_or(|n| n.to_string() == arg.trim()))
        })
    }

    /// §8.13, §8.25: bind the type parameters that a class of `chain` gives its
    /// base as vectors sized by its own parameters, for `carried_type_binding`,
    /// which has no values. `sig` is that of the new object `instance`.
    pub(super) fn bind_base_vectors(
        &self,
        instance: &mut ClassInstance,
        chain: &[std::sync::Arc<super::elaborate::ElaboratedClass>],
        mut sig: String,
    ) {
        if instance.is_open() || !chain.iter().any(|cd| sizes_base(cd)) {
            return;
        }
        for pair in chain.windows(2) {
            let (child, base) = (&pair[0], &pair[1]);
            let args = Self::split_spec_args(&sig);
            if !self.args_fit(child, &args) {
                return;
            }
            for (param, text) in base.param_order.iter().zip(&child.extends_type_args) {
                if let Some(bound) = self.bound_vector(text, child, &args) {
                    let key = format!("{}::{param}", base.name);
                    instance.type_bindings_mut().insert(key, bound);
                }
            }
            let fixed = || Some(self.static_receiver_spec(&child.name, &base.name)?.1);
            let given = (self.ancestor_spec(&child.name, &sig, &base.name)).or_else(fixed);
            let given = given.map(|s| self.canonicalize_spec_sig(&base.name, &s));
            sig = given.unwrap_or_default();
        }
    }

    /// `e` with the value of each constant in `seen` for its name. Whether it
    /// names one.
    pub(super) fn put_constants(e: &mut Expression, seen: &HashMap<String, Value>) -> bool {
        Self::put_values(e, seen, false)
    }

    /// `put_constants` in the argument `e` of a parameter, a string one if
    /// `text`.
    pub(super) fn put_values(
        e: &mut Expression,
        seen: &HashMap<String, Value>,
        text: bool,
    ) -> bool {
        match &mut e.kind {
            ExprKind::Paren(x) | ExprKind::Unary { operand: x, .. } => {
                Self::put_values(x, seen, text)
            }
            ExprKind::Binary { left, right, .. } => {
                Self::put_constants(left, seen) | Self::put_constants(right, seen)
            }
            ExprKind::Conditional {
                condition,
                then_expr,
                else_expr,
            } => {
                Self::put_constants(condition, seen)
                    | Self::put_values(then_expr, seen, text)
                    | Self::put_values(else_expr, seen, text)
            }
            ExprKind::SystemCall(d) => {
                (d.args.iter_mut()).fold(false, |hit, x| Self::put_constants(x, seen) | hit)
            }
            ExprKind::Concatenation(parts) => {
                (parts.iter_mut()).fold(false, |hit, x| Self::put_values(x, seen, text) | hit)
            }
            ExprKind::Replication(d) => {
                let hit = Self::put_constants(&mut d.count, seen);
                (d.exprs.iter_mut()).fold(hit, |hit, x| Self::put_values(x, seen, text) | hit)
            }
            ExprKind::Call(d) => {
                let hit = matches!(d.func.kind, ExprKind::MemberAccess(_))
                    && Self::put_constants(&mut d.func, seen);
                (d.args.iter_mut()).fold(hit, |hit, x| Self::put_constants(x, seen) | hit)
            }
            ExprKind::MemberAccess(d) if matches!(d.expr.kind, ExprKind::Specialization(_)) => {
                Self::put_constants(&mut d.expr, seen)
            }
            ExprKind::Specialization(d) => {
                let text = &mut d.type_args_text;
                let put = map_names(text, &mut |name| seen.get(name).map(value_text));
                std::mem::replace(text, put) != *text
            }
            ExprKind::Index { expr, index } => {
                Self::put_vector(expr, seen) | Self::put_constants(index, seen)
            }
            ExprKind::RangeSelect(d) => {
                Self::put_vector(&mut d.expr, seen)
                    | Self::put_constants(&mut d.left, seen)
                    | Self::put_constants(&mut d.right, seen)
            }
            ExprKind::Ident(h) if h.path.len() == 1 && h.path[0].selects.is_empty() => {
                let value = seen.get(&h.path[0].name.name);
                let value = value.map(|v| value_expr(v, text));
                value.is_some_and(|v| {
                    *e = v;
                    true
                })
            }
            _ => false,
        }
    }

    /// `put_constants` in `e`, whose bits are selected. The parentheses tell the
    /// value of a vector from a number that elaboration put for an array: see
    /// `selects_number`.
    fn put_vector(e: &mut Expression, seen: &HashMap<String, Value>) -> bool {
        let is_put = Self::put_constants(e, seen);
        if is_put && matches!(e.kind, ExprKind::Number(_)) {
            let inner = std::mem::replace(&mut e.kind, ExprKind::Empty);
            e.kind = ExprKind::Paren(Box::new(Expression::new(inner, e.span)));
        }
        is_put
    }

    /// What `name` is in the scope `site`, or in the whole design where the
    /// tables do not tell.
    fn written_name(&self, name: &str, site: Site<'_>) -> Named {
        self.placed_name(name, site)
            .or_else(|| self.only_const(name, &|_| true))
    }

    /// What `name` is in the scope `site`, or in all the scopes that can be
    /// around it. §26.3: the tables have no import into the compilation unit.
    fn argument_name(&self, name: &str, site: Site<'_>) -> Named {
        let (Site::Class(key) | Site::Around(key)) = site;
        let is_around = |scope: &str| {
            scope.is_empty()
                || scope == "$unit"
                || self.module.packages.contains(scope)
                || (key.strip_prefix(scope)).is_some_and(|rest| rest.starts_with('.'))
        };
        self.placed_name(name, site)
            .or_else(|| self.only_const(name, &is_around))
    }

    /// §23.9: what `name` is in the scope `site`.
    fn placed_name(&self, name: &str, site: Site<'_>) -> Named {
        let value = match site {
            Site::Class(class) => {
                let member = |cd: &super::elaborate::ElaboratedClass| {
                    cd.param_order.iter().any(|n| n == name)
                        || cd.param_defaults.iter().any(|(n, _)| n == name)
                };
                let mut outer = Some(class);
                for _ in 0..64 {
                    let Some(c) = outer else { break };
                    if self.class_up(c, member).is_some() {
                        return Named::Member;
                    }
                    let cd = self.module.classes.get(c);
                    outer = cd.and_then(|cd| cd.enclosing.as_deref());
                }
                self.class_site_const(class, name)
            }
            Site::Around(_) if self.is_deferred_const(name) => None,
            Site::Around(key) => self.const_around(key, name),
        };
        value.map_or(Named::Unplaced, Named::Constant)
    }

    /// The constant `name` in the module, generate block or package that
    /// declares `key`.
    fn const_around(&self, key: &str, name: &str) -> Option<Value> {
        if let Some((p, _)) = key.rsplit_once("::") {
            let package = self.module.packages.contains(p);
            return package.then(|| self.package_const(p, name)).flatten();
        }
        let instance = self.instance_around(key);
        let path = instance.map_or("", |(path, _)| path);
        let mut scope = key;
        while let Some((outer, _)) = scope.rsplit_once('.') {
            if outer.len() <= path.len() {
                break;
            }
            if let Some(v) = self.known_const(&format!("{outer}.{name}")) {
                return Some(v);
            }
            scope = outer;
        }
        match instance {
            Some((path, def)) => self.instance_const(path, def, name),
            None => self.top_module_const(name),
        }
    }

    /// The scopes in which a name in `at` is, a class or a declaration, inner ones
    /// first.
    pub(super) fn scopes_at<'a>(&'a self, at: &'a str) -> Vec<&'a str> {
        if let Some(cd) = self.module.classes.get(at) {
            return scopes_of(&self.module, cd);
        }
        match (at.rsplit_once("::"), self.instance_around(at)) {
            (Some((scope, _)), _) => vec![scope],
            (None, Some((_, module))) => vec![module],
            (None, None) => vec![&self.module.name],
        }
    }

    /// The innermost module instance, with its module, that the name `key`
    /// is in.
    fn instance_around(&self, key: &str) -> Option<(&str, &str)> {
        let mut path = key;
        while let Some((outer, _)) = path.rsplit_once('.') {
            if let Some(i) = self.instance_by_path(outer) {
                return Some((i.path.as_str(), i.def_name.as_str()));
            }
            path = outer;
        }
        None
    }

    /// The value of the constant with the full name `key`.
    fn known_const(&self, key: &str) -> Option<Value> {
        self.module.parameters.get(key).cloned()
    }

    /// Whether a constant `name` gets its value only when the design starts.
    fn is_deferred_const(&self, name: &str) -> bool {
        let deferred = &self.module.deferred_param_exprs;
        deferred.iter().any(|(n, _)| scope_leaf(n) == name)
    }

    /// §26.3: the constant `name` as the package `pkg` sees it: its own, an imported one,
    /// or that of the compilation unit.
    fn package_const(&self, pkg: &str, name: &str) -> Option<Value> {
        self.known_const(&format!("{pkg}::{name}")).or_else(|| {
            self.imported_const(pkg, name)
                .unwrap_or_else(|| self.unit_const(name))
        })
    }

    /// The constant `name` in the top module, whose tables a declaration of
    /// the compilation unit can have written.
    fn top_module_const(&self, name: &str) -> Option<Value> {
        let top = self.module.name.as_str();
        let declared = self.module.declared_parameters.contains(name);
        let v = match self.imported_const(top, name) {
            Some(v) if !declared => v?,
            _ => self.top_const(name)?,
        };
        let unit = self.module.parameters.get(&format!("$unit::{name}"));
        unit.is_none_or(|u| same_number(u, &v)).then_some(v)
    }

    /// The constant `name` when every scope that has one, among those that
    /// `counts` accepts, gives it one value.
    fn only_const(&self, name: &str, counts: &dyn Fn(&str) -> bool) -> Option<Value> {
        if self.is_deferred_const(name) {
            return None;
        }
        let params = self.module.parameters.iter();
        let scope = |k: &str| counts(k[..k.len() - name.len()].trim_end_matches(['.', ':']));
        let mut found = params.filter(|(k, _)| scope_leaf(k) == name && scope(k));
        let (_, first) = found.next()?;
        let same = found.all(|(_, v)| same_number(v, first))
            && self.enum_values(name).all(|n| Some(n) == first.to_u64());
        same.then(|| first.clone())
    }
}
