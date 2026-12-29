//! §23.9: a constant of a class that has the name of a class or a type of the module
//! (`localparam int G = W; localparam int H = G + 1;` beside a `class G`). Elaboration puts
//! the module instance in front of that name in the other constants of the class (`u.G`), as
//! if it were the one outside.

use crate::class_type_ranges::classes_seen;
use std::sync::Arc;
use xezim_core::ast::expr::{ExprKind, Expression};
use xezim_core::elaborate::{ElaboratedModule, for_each_sub_expr, for_each_sub_expr_mut};
use xezim_core::hasher::{HashMap, HashSet};

/// Take the module instance from the names in the constants of each class that stand for a
/// constant of the class, of its bases or of the classes around it.
pub fn restore_class_constant_names(elab: &mut ElaboratedModule) {
    let is_scoped = |e: &Expression| {
        let mut found = false;
        for_each_sub_expr(e, &mut |e| found |= scoped_name(e).is_some());
        found
    };
    let mut restored = HashMap::default();
    for (key, cd) in &elab.classes {
        let values = cd.param_defaults.iter().filter_map(|(_, e)| e.as_ref());
        if !values.into_iter().any(is_scoped) {
            continue;
        }
        let around = &classes_seen(elab, cd)[1..];
        let around = around.iter().flat_map(|c| &c.param_defaults);
        let mut seen: HashSet<&str> = around.map(|(name, _)| name.as_str()).collect();
        let mut defaults = cd.param_defaults.clone();
        for ((name, _), (_, e)) in cd.param_defaults.iter().zip(&mut defaults) {
            // A constant doesn't see itself or those after it.
            if let Some(e) = e {
                restore(e, &seen);
            }
            seen.insert(name);
        }
        restored.insert(key.clone(), defaults);
    }
    for (key, defaults) in restored {
        if let Some(cd) = elab.classes.get_mut(&key) {
            Arc::make_mut(cd).param_defaults = defaults;
        }
    }
}

/// Write the names among `constants` in `e` without the instance. The class in `G::f()`
/// keeps it.
fn restore(e: &mut Expression, constants: &HashSet<&str>) {
    let mut classes = HashSet::default();
    for_each_sub_expr(e, &mut |e| {
        if let ExprKind::MemberAccess(member) = &e.kind
            && member.scoped
        {
            classes.insert((member.expr.span.start, member.expr.span.end));
        }
    });
    for_each_sub_expr_mut(e, &mut |e| {
        let name = scoped_name(e).filter(|name| constants.contains(name));
        let name = name.filter(|_| !classes.contains(&(e.span.start, e.span.end)));
        if let Some(name) = name.map(str::to_string)
            && let ExprKind::Ident(ident) = &mut e.kind
        {
            ident.path[0].name.name = name;
        }
    });
}

/// `G` when `e` is the one name `u.G`, which only elaboration writes: a hierarchical name of
/// the source has a part for each scope. None for anything else.
fn scoped_name(e: &Expression) -> Option<&str> {
    let ExprKind::Ident(ident) = &e.kind else {
        return None;
    };
    let [part] = ident.path.as_slice() else {
        return None;
    };
    part.name.name.rsplit_once('.').map(|(_, name)| name)
}
