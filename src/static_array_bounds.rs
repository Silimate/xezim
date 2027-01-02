//! §7.4.2, §8.9: the declared direction of every dimension of a static class
//! array. The class table keeps the (low, high) bounds of a multi-dimensional
//! one and the direction of its first dimension only, so the inner directions
//! are read back from the parsed classes before those are dropped.

use xezim_core::SourceDefinition;
use xezim_core::ast::Span;
use xezim_core::ast::decl::{ClassDeclaration, ClassItem, ClassQualifier, ModuleItem, PackageItem};
use xezim_core::ast::types::{DataType, UnpackedDimension};
use xezim_core::elaborate::{ElaboratedClass, ElaboratedModule, const_eval_i64_with_params};
use xezim_core::hasher::{HashMap, HashSet};

/// A static class property as written.
struct StaticProp<'a> {
    /// The module, interface, program or package that declares the class.
    owner: &'a str,
    data_type: &'a DataType,
    dims: &'a [UnpackedDimension],
}

type StaticProps<'a> = HashMap<(&'a str, &'a str), Vec<StaticProp<'a>>>;

/// Record the declared (left, right) bounds of each multi-dimensional static
/// class array with a descending dimension (`static int n [2][1:0];`) in
/// `array_prop_decl_dims`, the table the bounds of an instance array are in.
pub fn record_static_array_bounds(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    let mut arrays: Vec<(String, String)> = (elab.classes.iter())
        .flat_map(|(key, cd)| (cd.static_nd_arrays.keys()).map(|p| (key.clone(), p.clone())))
        .collect();
    if arrays.is_empty() {
        return;
    }
    arrays.sort_unstable();
    let props = {
        let wanted: HashSet<&str> = arrays.iter().map(|(key, _)| class_leaf(key)).collect();
        let mut props = StaticProps::default();
        for_each_class(definitions, &mut |owner, c, _| {
            collect_props(owner, c, &wanted, &mut props)
        });
        let mut found = Vec::new();
        for (key, prop) in &arrays {
            if let Some(bounds) = declared_bounds(elab, key, prop, &props)
                && bounds.iter().any(|&(l, r)| l > r)
            {
                found.push((key.clone(), prop.clone(), bounds));
            }
        }
        found
    };
    for (key, prop, bounds) in props {
        if let Some(cd) = elab.classes.get_mut(&key).map(std::sync::Arc::make_mut) {
            cd.array_prop_decl_dims.insert(prop, bounds);
        }
    }
}

/// The name a class is declared with, from its key in the class table: a
/// class of a package, class or module instance is scoped (`p::C`, `u1.C`).
fn class_leaf(key: &str) -> &str {
    let leaf = key.rsplit([':', '.']).next().unwrap_or(key);
    leaf.split(['@', '#']).next().unwrap_or(leaf)
}

/// What to do with a class and the module, interface, program or package that
/// declares it, and whether a generate block there does.
type ClassFn<'a, 'f> = &'f mut dyn FnMut(&'a str, &'a ClassDeclaration, bool);

/// Call `f` with every class of the design, nested ones too.
pub(crate) fn for_each_class<'a>(
    definitions: &'a HashMap<String, SourceDefinition>,
    f: ClassFn<'a, '_>,
) {
    let mut defs: Vec<_> = definitions.iter().collect();
    defs.sort_unstable_by(|a, b| a.0.cmp(b.0));
    for (_, def) in defs {
        match def {
            SourceDefinition::Module(m) => each_item_class(&m.name.name, &m.items, false, f),
            SourceDefinition::Interface(i) => each_item_class(&i.name.name, &i.items, false, f),
            SourceDefinition::Program(p) => each_item_class(&p.name.name, &p.items, false, f),
            SourceDefinition::Package(p) => {
                for item in &p.items {
                    if let PackageItem::Class(c) = item {
                        each_nested_class(&p.name.name, c, false, f);
                    }
                }
            }
            SourceDefinition::Class(c) => each_nested_class("", c, false, f),
            SourceDefinition::Typedef(_) | SourceDefinition::Udp(_) => {}
        }
    }
}

/// Call `f` with every class declared in `items`, the body of the
/// module, interface or program `owner`, and in its generate blocks. Every
/// branch is read, taken or not: `declared_bounds` picks the declaration.
fn each_item_class<'a>(
    owner: &'a str,
    items: &'a [ModuleItem],
    in_block: bool,
    f: ClassFn<'a, '_>,
) {
    for item in items {
        match item {
            ModuleItem::ClassDeclaration(c) => each_nested_class(owner, c, in_block, f),
            ModuleItem::GenerateRegion(g) => each_item_class(owner, &g.items, in_block, f),
            ModuleItem::GenerateIf(g) => {
                for (_, items) in &g.branches {
                    each_item_class(owner, items, true, f);
                }
            }
            ModuleItem::GenerateFor(g) => each_item_class(owner, &g.items, true, f),
            ModuleItem::GenerateCase(g) => {
                for arm in &g.arms {
                    each_item_class(owner, &arm.items, true, f);
                }
            }
            _ => {}
        }
    }
}

/// Call `f` with the class `c` and the classes nested in it.
fn each_nested_class<'a>(
    owner: &'a str,
    c: &'a ClassDeclaration,
    in_block: bool,
    f: ClassFn<'a, '_>,
) {
    f(owner, c, in_block);
    for item in &c.items {
        if let ClassItem::Class(inner) = item {
            each_nested_class(owner, inner, in_block, f);
        }
    }
}

/// Add the static properties of class `c`, declared in `owner`, to `out`
/// under (class name, property name). Only
/// a class named in `wanted` is recorded. Classes of one name share an entry.
fn collect_props<'a>(
    owner: &'a str,
    c: &'a ClassDeclaration,
    wanted: &HashSet<&str>,
    out: &mut StaticProps<'a>,
) {
    let class = c.name.name.as_str();
    for item in &c.items {
        match item {
            ClassItem::Property(p)
                if wanted.contains(class) && p.qualifiers.contains(&ClassQualifier::Static) =>
            {
                for d in &p.declarators {
                    out.entry((class, d.name.name.as_str()))
                        .or_default()
                        .push(StaticProp {
                            owner,
                            data_type: &p.data_type,
                            dims: &d.dimensions,
                        });
                }
            }
            _ => {}
        }
    }
}

/// The declared (left, right) bounds of the static array `prop` of the class
/// `key`: its declarator's dimensions, then those of the typedef it is
/// declared with (§7.4.5). None when they don't fit the elaborated shape.
fn declared_bounds(
    elab: &ElaboratedModule,
    key: &str,
    prop: &str,
    props: &StaticProps<'_>,
) -> Option<Vec<(i64, i64)>> {
    let cd = elab.classes.get(key)?;
    let (shape, _) = cd.static_nd_arrays.get(prop)?;
    let declared: Vec<UnpackedDimension> = match cd.param_sized_props.get(prop) {
        Some(dims) => dims.clone(),
        None => {
            let decls = props.get(&(class_leaf(key), prop))?;
            // Classes of one name: the one whose property type has the
            // position of this property's, in the scope the class is from.
            let span = cd.property_types.get(prop).and_then(data_type_span);
            let scope = key.split_once("::").map(|(scope, _)| scope);
            let rank = |d: &&StaticProp<'_>| {
                let owned =
                    Some(d.owner) == scope || Some(d.owner) == cd.declaring_module.as_deref();
                (span.is_some() && data_type_span(d.data_type) == span, owned)
            };
            let best = decls.iter().map(|d| rank(&d)).max()?;
            let decl = decls.iter().find(|d| rank(d) == best)?;
            let mut dims = decl.dims.to_vec();
            if dims.len() < shape.len() {
                dims.extend(typedef_dims(elab, cd, decl.data_type)?);
            }
            dims
        }
    };
    if declared.len() != shape.len() {
        return None;
    }
    let bound = |e| const_eval_i64_with_params(e, Some(&elab.parameters));
    Some(
        (declared.iter().zip(shape))
            .map(|(dim, &(lo, hi))| match dim {
                // One bound tells the direction (`[N-1:0]`), whatever the
                // scope of the other's names.
                UnpackedDimension::Range { left, right, .. }
                    if lo < hi && (bound(right) == Some(lo) || bound(left) == Some(hi)) =>
                {
                    (hi, lo)
                }
                _ => (lo, hi),
            })
            .collect(),
    )
}

/// §6.18, §7.4.5: the unpacked dimensions of the typedef `dt` names, which
/// follow the declarator's own.
fn typedef_dims(
    elab: &ElaboratedModule,
    cd: &ElaboratedClass,
    dt: &DataType,
) -> Option<Vec<UnpackedDimension>> {
    let DataType::TypeReference { name, .. } = dt else {
        return None;
    };
    let typedef = &name.name.name;
    let mut cur = Some(cd);
    for _ in 0..64 {
        let Some(c) = cur.filter(|_| !name.has_scope()) else {
            break;
        };
        if let Some(dims) = c.typedef_unpacked_dims.get(typedef) {
            return Some(dims.clone());
        }
        cur = c
            .extends
            .as_deref()
            .and_then(|b| elab.classes.get(b))
            .map(|b| &**b);
    }
    elab.typedef_unpacked_dims
        .get(&name.qualified())
        .or_else(|| elab.typedef_unpacked_dims.get(typedef))
        .cloned()
}

fn data_type_span(dt: &DataType) -> Option<Span> {
    match dt {
        DataType::IntegerVector { span, .. }
        | DataType::IntegerAtom { span, .. }
        | DataType::Real { span, .. }
        | DataType::Simple { span, .. }
        | DataType::TypeReference { span, .. } => Some(*span),
        _ => None,
    }
}
