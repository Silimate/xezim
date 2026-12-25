//! §6.20.3, §8.25: the packed ranges of class properties and typedefs that
//! `$bits` of a type of the class sizes (`logic [$bits(w_t):0] p;`). The class
//! table has the value of the default specialization in them, so those that a
//! parameter can change are read back from the parsed classes before those are
//! dropped.

use crate::static_array_bounds::for_each_class;
use std::sync::Arc;
use xezim_core::SourceDefinition;
use xezim_core::ast::Span;
use xezim_core::ast::decl::ClassItem;
use xezim_core::ast::expr::{ExprKind, Expression, NumberBase, NumberLiteral};
use xezim_core::ast::types::{DataType, PackedDimension};
use xezim_core::elaborate::{
    ElaboratedClass, ElaboratedModule, for_each_sub_expr, for_each_sub_expr_mut,
};
use xezim_core::hasher::{HashMap, HashSet};

/// The bounds as written, by the class that declares them and their places in
/// its source, which the values in the class table keep. None where two
/// classes of one name share the places.
type Ranges<'a> = HashMap<(&'a str, Place), Option<[&'a Expression; 2]>>;
type Place = (u32, u32, u32, u32);

/// Put the packed ranges that `$bits` of a type of the class sizes back into
/// the property types and typedefs of the class table, as written, where a
/// parameter of the class can change them.
pub fn record_class_type_ranges(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    let mut written = Ranges::default();
    for_each_class(definitions, &mut |_, c| {
        for item in &c.items {
            let dt = match item {
                ClassItem::Property(p) => &p.data_type,
                ClassItem::Typedef(td) => &td.data_type,
                _ => continue,
            };
            each_range(dt, &mut |left, right| {
                if reads_type([left, right], &|_| true) {
                    let at = (c.name.name.as_str(), place(left.span, right.span));
                    let range = written.entry(at);
                    range
                        .and_modify(|r| *r = None)
                        .or_insert(Some([left, right]));
                }
            });
        }
    });
    if written.is_empty() {
        return;
    }
    let sized: HashSet<&str> = written.keys().map(|(class, _)| *class).collect();
    let classes = elab.classes.iter();
    let classes = classes.filter(|(_, cd)| sized.contains(declared_name(cd)));
    let mut keys: Vec<String> = classes.map(|(key, _)| key.clone()).collect();
    keys.sort_unstable();
    // A typedef put back can size others, also those of a derived class.
    while (keys.iter()).fold(false, |any, key| restore_ranges(elab, key, &written) | any) {}
}

/// The name that the parsed class of `cd` has: a class of a module instance
/// has the path of the instance before it.
fn declared_name(cd: &ElaboratedClass) -> &str {
    cd.name.rsplit('.').next().unwrap_or(&cd.name)
}

/// `record_class_type_ranges` for the class `key`. Whether there was one.
fn restore_ranges(elab: &mut ElaboratedModule, key: &str, written: &Ranges<'_>) -> bool {
    let cd = &elab.classes[key];
    let chain = classes_seen(elab, cd);
    let names = sized_names(&chain);
    let mut properties = cd.property_types.clone();
    let mut typedefs = cd.typedef_targets.clone();
    let mut changed = false;
    for dt in properties.values_mut().chain(typedefs.values_mut()) {
        each_range_mut(dt, &mut |left, right| {
            let at = (declared_name(cd), place(left.span, right.span));
            let is_value = |e: &Expression| matches!(e.kind, ExprKind::Number(_));
            if is_value(left)
                && is_value(right)
                && let Some(Some(bounds)) = written.get(&at)
                && reads_type(*bounds, &|name| names.contains(name))
                && let [Some(l), Some(r)] = bounds.map(|bound| in_scope(elab, &chain, bound))
            {
                (*left, *right) = (l, r);
                changed = true;
            }
        });
    }
    if changed && let Some(cd) = elab.classes.get_mut(key) {
        let cd = Arc::make_mut(cd);
        (cd.property_types, cd.typedef_targets) = (properties, typedefs);
    }
    changed
}

/// The class `cd`, its bases and the classes around them.
fn classes_seen<'a>(
    elab: &'a ElaboratedModule,
    cd: &'a ElaboratedClass,
) -> Vec<&'a ElaboratedClass> {
    let mut seen: Vec<&ElaboratedClass> = Vec::new();
    let mut todo = vec![cd];
    while let Some(cd) = todo.pop() {
        if !seen.iter().any(|c| std::ptr::eq(*c, cd)) {
            seen.push(cd);
            let next = [&cd.extends, &cd.enclosing].into_iter().flatten();
            todo.extend(next.filter_map(|c| elab.classes.get(c)).map(|c| &**c));
        }
    }
    seen
}

/// The parameters of `classes`, and the constants and types there that one of
/// them can change.
fn sized_names(classes: &[&ElaboratedClass]) -> HashSet<String> {
    let params = classes.iter().flat_map(|cd| &cd.param_order);
    let mut names: HashSet<String> = params.cloned().collect();
    loop {
        let found = names.len();
        for cd in classes {
            for (name, value) in &cd.param_defaults {
                let known = &|n: &str| names.contains(n);
                if value.as_ref().is_none_or(|e| reads_name(e, known)) {
                    names.insert(name.clone());
                }
            }
            for (name, dt) in &cd.typedef_targets {
                if type_names(dt, &|n| names.contains(n)) {
                    names.insert(name.clone());
                }
            }
        }
        if names.len() == found {
            return names;
        }
    }
}

/// §23.9: `bound`, written in the first of `classes`, with the values of the
/// constants around the class. None when one isn't known.
fn in_scope(
    elab: &ElaboratedModule,
    classes: &[&ElaboratedClass],
    bound: &Expression,
) -> Option<Expression> {
    let stays = |name: &str| {
        let is_member = |cd: &&ElaboratedClass| {
            cd.typedef_targets.contains_key(name)
                || cd.type_param_names.iter().any(|n| n == name)
                || cd.param_defaults.iter().any(|(n, _)| n == name)
        };
        classes.iter().any(is_member)
            || elab.typedef_types.contains_key(name)
            || elab.classes.contains_key(name)
            || elab.packages.contains(name)
    };
    let mut around = classes[0];
    while let Some(outer) = around.enclosing.as_ref() {
        around = elab.classes.get(outer)?;
    }
    let mut bound = bound.clone();
    for_each_sub_expr_mut(&mut bound, &mut |e| {
        let constant = package_constant(e).and_then(|name| elab.parameters.get(&name)?.to_i64());
        if let Some(n) = constant {
            e.kind = number(n);
        }
    });
    let mut is_known = true;
    put_names(&mut bound, &mut |name| {
        let value = (!stays(name)).then(|| constant_around(elab, around, name));
        is_known &= value.is_none_or(|v| v.is_some());
        value.flatten()
    });
    is_known.then_some(bound)
}

/// The value of the constant `name` in the module instance, package or
/// compilation unit that declares `cd`. None when a generate block of the
/// module can have another one, which can be around the class too.
fn constant_around(elab: &ElaboratedModule, cd: &ElaboratedClass, name: &str) -> Option<i64> {
    let value = |key: &str| elab.parameters.get(key)?.to_i64();
    let mut deferred = elab.deferred_param_exprs.iter();
    if deferred.any(|(n, _)| n.rsplit(['.', ':']).next() == Some(name)) {
        return None;
    }
    if let Some(package) = elab.class_decl_pkg.get(declared_name(cd)) {
        return value(&format!("{package}::{name}"));
    }
    let scope = match cd.name.rsplit_once('.') {
        Some((instance, _)) => format!("{instance}."),
        None if cd.declaring_module.as_ref() == Some(&elab.name) => String::new(),
        None => return value(&format!("$unit::{name}")),
    };
    let own = value(&format!("{scope}{name}"))?;
    let inner = elab.parameters.iter().filter(|(key, _)| {
        let rest = key.strip_prefix(&scope).and_then(|k| k.strip_suffix(name));
        rest.is_some_and(|rest| rest.ends_with('.'))
    });
    inner
        .map(|(_, v)| v.to_i64())
        .all(|v| v == Some(own))
        .then_some(own)
}

/// Put the number that `value` has for a plain name in `e` in its place.
pub(crate) fn put_names(e: &mut Expression, value: &mut dyn FnMut(&str) -> Option<i64>) {
    for_each_sub_expr_mut(e, &mut |e| {
        if let ExprKind::TypeLiteral(dt) = &mut e.kind {
            each_range_mut(dt, &mut |left, right| {
                put_names(left, value);
                put_names(right, value);
            });
            put_names_in_args(dt, value);
        } else if let ExprKind::Specialization(d) = &mut e.kind {
            d.type_args_text = map_names(&d.type_args_text, &mut |name| {
                value(name).map(|n| n.to_string())
            });
        } else if let Some(n) = plain_name(e).and_then(&mut *value) {
            e.kind = number(n);
        }
    });
}

/// `put_names` in the class arguments of the type `dt`.
pub(crate) fn put_names_in_args(dt: &mut DataType, value: &mut dyn FnMut(&str) -> Option<i64>) {
    if let DataType::TypeReference {
        name, type_args, ..
    } = dt
    {
        let args = name.scopes.iter_mut().flat_map(|s| &mut s.type_args);
        args.chain(type_args).for_each(|arg| put_names(arg, value));
    }
}

fn place(left: Span, right: Span) -> Place {
    (left.start, left.end, right.start, right.end)
}

/// The arguments `text` of a class with what `put` gives for a name, which is
/// no `.name` of a parameter and no member of a scope.
pub(crate) fn map_names(text: &str, put: &mut dyn FnMut(&str) -> Option<String>) -> String {
    use crate::lexer::TokenKind;
    let mut last = TokenKind::Eof;
    let mut out = Vec::new();
    for token in crate::lexer::Lexer::new(text).tokenize().to_owned_tokens() {
        let is_name = token.kind == TokenKind::Identifier
            && !matches!(last, TokenKind::Dot | TokenKind::DoubleColon);
        let value = is_name.then(|| put(&token.text)).flatten();
        let mut word = value.unwrap_or(token.text);
        // `1.0 - -0.5` is not read right.
        if is_name && last == TokenKind::Minus && word.starts_with('-') {
            word = format!("({word})");
        }
        last = token.kind;
        out.push(word);
    }
    out.join(" ")
}

/// Whether a bound has `$bits` of a type that names something `known` accepts.
fn reads_type(bounds: [&Expression; 2], known: &dyn Fn(&str) -> bool) -> bool {
    let mut found = false;
    for bound in bounds {
        for_each_sub_expr(bound, &mut |e| {
            if let ExprKind::SystemCall(call) = &e.kind
                && call.name == "$bits"
            {
                found |= call.args.iter().any(|arg| match &arg.kind {
                    // Elaboration writes a struct typedef out.
                    ExprKind::TypeLiteral(dt) => type_names(dt, known),
                    _ => plain_name(arg).is_some_and(known),
                });
            }
        });
    }
    found
}

/// Whether `known` accepts the name of `dt`, of a member's type or one in a
/// packed range (`logic [W-1:0]`).
fn type_names(dt: &DataType, known: &dyn Fn(&str) -> bool) -> bool {
    let mut found = match dt {
        DataType::TypeReference { name, .. } => !name.has_scope() && known(&name.name.name),
        DataType::Struct(su) => su.members.iter().any(|m| type_names(&m.data_type, known)),
        _ => false,
    };
    each_range(dt, &mut |left, right| {
        found |= reads_name(left, known) || reads_name(right, known);
    });
    found
}

/// Whether `known` accepts a plain name in `e`.
fn reads_name(e: &Expression, known: &dyn Fn(&str) -> bool) -> bool {
    let mut found = false;
    for_each_sub_expr(e, &mut |e| {
        found |= match &e.kind {
            ExprKind::TypeLiteral(dt) => type_names(dt, known),
            _ => plain_name(e).is_some_and(known),
        }
    });
    found
}

/// The decimal literal `n`.
fn number(n: i64) -> ExprKind {
    ExprKind::Number(Box::new(NumberLiteral::Integer {
        size: None,
        signed: true,
        base: NumberBase::Decimal,
        value: n.to_string(),
        cached_val: Default::default(),
    }))
}

/// `e` when it is `package::name`, as elaboration also writes the name alone
/// when more than one package has it.
fn package_constant(e: &Expression) -> Option<String> {
    match &e.kind {
        ExprKind::MemberAccess(m) if m.scoped => {
            Some(format!("{}::{}", plain_name(&m.expr)?, m.member.name))
        }
        _ => None,
    }
}

/// `e` when it is a plain name.
fn plain_name(e: &Expression) -> Option<&str> {
    match &e.kind {
        ExprKind::Ident(h) if h.root.is_none() && h.path.len() == 1 => {
            Some(h.path[0].name.name.as_str())
        }
        _ => None,
    }
}

/// Call `f` with the bounds of every packed range of `dt`.
fn each_range<'a>(dt: &'a DataType, f: &mut dyn FnMut(&'a Expression, &'a Expression)) {
    let dimensions = match dt {
        DataType::IntegerVector { dimensions, .. }
        | DataType::Implicit { dimensions, .. }
        | DataType::TypeReference { dimensions, .. } => dimensions,
        DataType::Struct(su) => {
            su.members.iter().for_each(|m| each_range(&m.data_type, f));
            &su.dimensions
        }
        DataType::Enum(et) => {
            et.base_type.iter().for_each(|base| each_range(base, f));
            &et.dimensions
        }
        _ => return,
    };
    for d in dimensions {
        if let PackedDimension::Range { left, right, .. } = d {
            f(left, right);
        }
    }
}

/// `each_range`, for changing them.
fn each_range_mut(dt: &mut DataType, f: &mut dyn FnMut(&mut Expression, &mut Expression)) {
    let dimensions = match dt {
        DataType::IntegerVector { dimensions, .. }
        | DataType::Implicit { dimensions, .. }
        | DataType::TypeReference { dimensions, .. } => dimensions,
        DataType::Struct(su) => {
            let members = su.members.iter_mut();
            members.for_each(|m| each_range_mut(&mut m.data_type, f));
            &mut su.dimensions
        }
        DataType::Enum(et) => {
            et.base_type.iter_mut().for_each(|b| each_range_mut(b, f));
            &mut et.dimensions
        }
        _ => return,
    };
    for d in dimensions {
        if let PackedDimension::Range { left, right, .. } = d {
            f(left, right);
        }
    }
}
