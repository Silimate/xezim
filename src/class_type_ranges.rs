//! §6.20.3, §8.25: the packed ranges of class properties and typedefs that
//! `$bits` of a type of the class sizes (`logic [$bits(w_t):0] p;`). The class
//! table has the value of the default specialization in them, so they are read
//! back from the parsed classes before those are dropped.

use crate::static_array_bounds::{class_leaf, for_each_class};
use std::sync::Arc;
use xezim_core::SourceDefinition;
use xezim_core::ast::Span;
use xezim_core::ast::decl::ClassItem;
use xezim_core::ast::expr::{ExprKind, Expression};
use xezim_core::ast::types::{DataType, PackedDimension};
use xezim_core::elaborate::{ElaboratedClass, ElaboratedModule, for_each_sub_expr};
use xezim_core::hasher::{HashMap, HashSet};

/// The bounds as written, by the class that declares them and their places in
/// its source, which the values in the class table keep.
type Ranges<'a> = HashMap<(&'a str, Place), (&'a Expression, &'a Expression)>;
type Place = (u32, u32, u32, u32);

/// Put the packed ranges that `$bits` of a type of the class sizes back into
/// the property types and typedefs of the class table, as written.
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
                    let place = place(left.span, right.span);
                    written.insert((c.name.name.as_str(), place), (left, right));
                }
            });
        }
    });
    if written.is_empty() {
        return;
    }
    let sized: HashSet<&str> = written.keys().map(|(class, _)| *class).collect();
    let keys = elab
        .classes
        .keys()
        .filter(|k| sized.contains(class_leaf(k)));
    let keys: Vec<String> = keys.cloned().collect();
    for key in keys {
        let names = class_names(elab, &key);
        let restore = |left: &mut Expression, right: &mut Expression| {
            let at = (class_leaf(&key), place(left.span, right.span));
            if let Some(&(l, r)) = written.get(&at)
                && reads_type([l, r], &|name| names.contains(name))
            {
                *left = l.clone();
                *right = r.clone();
            }
        };
        if let Some(cd) = elab.classes.get_mut(&key) {
            let ElaboratedClass {
                property_types,
                typedef_targets,
                ..
            } = Arc::make_mut(cd);
            for dt in property_types
                .values_mut()
                .chain(typedef_targets.values_mut())
            {
                each_range_mut(dt, &restore);
            }
        }
    }
}

fn place(left: Span, right: Span) -> Place {
    (left.start, left.end, right.start, right.end)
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
                    _ => is_known(arg, known),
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
        for bound in [left, right] {
            for_each_sub_expr(bound, &mut |e| found |= is_known(e, known));
        }
    });
    found
}

/// Whether `e` is a plain name that `known` accepts.
fn is_known(e: &Expression, known: &dyn Fn(&str) -> bool) -> bool {
    matches!(&e.kind, ExprKind::Ident(h)
        if h.root.is_none() && h.path.len() == 1 && known(&h.path[0].name.name))
}

/// The types, parameters and local constants of the class `key`, its bases and
/// the classes around it.
fn class_names(elab: &ElaboratedModule, key: &str) -> HashSet<String> {
    let (mut names, mut seen) = (HashSet::default(), HashSet::default());
    let mut todo = vec![key];
    while let Some(key) = todo.pop() {
        if let Some(cd) = elab.classes.get(key)
            && seen.insert(key)
        {
            names.extend(cd.typedef_names.iter().chain(&cd.type_param_names).cloned());
            names.extend(cd.param_defaults.iter().map(|(name, _)| name.clone()));
            todo.extend(cd.extends.as_deref());
            todo.extend(cd.enclosing.as_deref());
        }
    }
    names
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
fn each_range_mut(dt: &mut DataType, f: &dyn Fn(&mut Expression, &mut Expression)) {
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
