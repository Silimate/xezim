//! §7.4.2, §8.9: the declared direction of every dimension of a static class
//! array. The class table keeps the (low, high) bounds of a multi-dimensional
//! one and the direction of its first dimension only, so the inner directions
//! are read back from the parsed classes before those are dropped. The same
//! goes for the fixed-size rows of a static queue, dynamic or associative
//! array and of a module's associative array (§7.4.5).

use xezim_core::SourceDefinition;
use xezim_core::ast::Span;
use xezim_core::ast::decl::{
    ClassDeclaration, ClassItem, ClassQualifier, DataDeclaration, ModuleItem, PackageItem,
};
use xezim_core::ast::types::{DataType, UnpackedDimension};
use xezim_core::elaborate::{
    CollShape, Dim, ElaboratedClass, ElaboratedModule, const_eval_i64_with_params,
};
use xezim_core::hasher::{HashMap, HashSet};

/// A static class property as written.
struct StaticProp<'a> {
    /// The module, interface, program or package that declares the class.
    owner: &'a str,
    data_type: &'a DataType,
    dims: &'a [UnpackedDimension],
}

type StaticProps<'a> = HashMap<(&'a str, &'a str), Vec<StaticProp<'a>>>;

/// The bounds that stand for the open first dimension of a collection, as in
/// the shape of a module's queue of rows.
const OPEN_DIM: (i64, i64) = (0, 63);

/// The (low, high) bounds of each dimension of a queue, dynamic or associative
/// array of fixed-size rows (`int q[$][3]`). None for any other `shape` and
/// for a bound that depends on a parameter of a class.
fn row_bounds(shape: &CollShape) -> Option<Vec<(i64, i64)>> {
    let (outer, rows) = shape.dims.split_first()?;
    if matches!(outer, Dim::Fixed(_)) || rows.is_empty() {
        return None;
    }
    let rows = rows.iter().map(|dim| match dim {
        Dim::Fixed(bounds) => *bounds,
        _ => None,
    });
    std::iter::once(Some(OPEN_DIM)).chain(rows).collect()
}

/// `record_static_array_bounds` for the associative arrays of modules,
/// interfaces, programs and packages with descending rows (`int m[int][2:0]`),
/// recorded in `unpacked_decl_dims`, where those of a module's queue are.
fn record_assoc_row_bounds(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    let mut found = Vec::new();
    for (name, shape) in &elab.coll_shapes {
        if !matches!(shape.dims.first(), Some(Dim::Assoc(_)))
            || elab.unpacked_decl_dims.contains_key(name.as_str())
        {
            continue;
        }
        let Some(rows) = row_bounds(shape) else {
            continue;
        };
        let leaf = name.rsplit([':', '.']).next().unwrap_or(name);
        let owner = match name.split_once("::") {
            Some((package, _)) => package,
            None => owning_definition(elab, name),
        };
        let mut decls = Vec::new();
        match definitions.get(owner) {
            Some(SourceDefinition::Module(m)) => variables_named(&m.items, leaf, &mut decls),
            Some(SourceDefinition::Interface(i)) => variables_named(&i.items, leaf, &mut decls),
            Some(SourceDefinition::Program(p)) => variables_named(&p.items, leaf, &mut decls),
            Some(SourceDefinition::Package(p)) => {
                for item in &p.items {
                    if let PackageItem::Data(d) = item {
                        declarators_named(d, leaf, &mut decls);
                    }
                }
            }
            _ => {}
        }
        // Generate blocks can declare one name with rows of both directions:
        // the first declaration whose bounds fit is taken.
        let bounds = decls.into_iter().find_map(|(data_type, mut dims)| {
            if dims.len() < rows.len() {
                dims.extend(module_typedef_dims(elab, data_type)?);
            }
            directed_bounds(elab, &dims, &rows)
        });
        if let Some(bounds) = bounds.filter(|b| b.iter().any(|&(l, r)| l > r)) {
            found.push((name.clone(), bounds));
        }
    }
    for (name, bounds) in found {
        elab.unpacked_decl_dims.insert(name, bounds);
    }
}

/// The module or interface that declares the variable `name` (`u1.g[0].m`):
/// that of the innermost instance on its path, else the top module.
fn owning_definition<'a>(elab: &'a ElaboratedModule, name: &str) -> &'a str {
    let mut path = name;
    while let Some((scope, _)) = path.rsplit_once('.') {
        if let Some(inst) = elab.instances.iter().find(|i| *i.path == *scope) {
            return &inst.def_name;
        }
        path = scope;
    }
    &elab.name
}

type Declarator<'a> = (&'a DataType, Vec<UnpackedDimension>);

/// Every declaration of a variable `name` in `items` and their generate
/// blocks, with the dimensions that follow the name.
fn variables_named<'a>(items: &'a [ModuleItem], name: &str, out: &mut Vec<Declarator<'a>>) {
    for item in items {
        match item {
            ModuleItem::DataDeclaration(d) => declarators_named(d, name, out),
            ModuleItem::GenerateRegion(g) => variables_named(&g.items, name, out),
            ModuleItem::GenerateIf(g) => {
                for (_, items) in &g.branches {
                    variables_named(items, name, out);
                }
            }
            ModuleItem::GenerateFor(g) => variables_named(&g.items, name, out),
            ModuleItem::GenerateCase(g) => {
                for arm in &g.arms {
                    variables_named(&arm.items, name, out);
                }
            }
            _ => {}
        }
    }
}

fn declarators_named<'a>(d: &'a DataDeclaration, name: &str, out: &mut Vec<Declarator<'a>>) {
    let named = d.declarators.iter().filter(|v| v.name.name == name);
    out.extend(named.map(|v| (&d.data_type, v.dimensions.clone())));
}

/// Record the declared (left, right) bounds of each multi-dimensional static
/// class array with a descending dimension (`static int n [2][1:0];`), and of
/// each static collection with such rows (`static int q [$][2:0];`), in
/// `array_prop_decl_dims`, the table the bounds of an instance array are in.
pub fn record_static_array_bounds(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    record_assoc_row_bounds(definitions, elab);
    let mut arrays: Vec<(String, String)> = (elab.classes.iter())
        .flat_map(|(key, cd)| {
            // Fixed arrays, and collections of fixed-size rows.
            let collections = (cd.static_collections.iter().map(|(p, ..)| p))
                .filter(|p| cd.prop_coll_shapes.get(*p).and_then(row_bounds).is_some());
            (cd.static_nd_arrays.keys().chain(collections)).map(|p| (key.clone(), p.clone()))
        })
        .collect();
    if arrays.is_empty() {
        return;
    }
    arrays.sort_unstable();
    let props = {
        let wanted: HashSet<&str> = arrays.iter().map(|(key, _)| class_leaf(key)).collect();
        let mut defs: Vec<_> = definitions.iter().collect();
        defs.sort_unstable_by(|a, b| a.0.cmp(b.0));
        let mut props = StaticProps::default();
        for (_, def) in defs {
            match def {
                SourceDefinition::Module(m) => {
                    collect_items(&m.name.name, &m.items, &wanted, &mut props)
                }
                SourceDefinition::Interface(i) => {
                    collect_items(&i.name.name, &i.items, &wanted, &mut props)
                }
                SourceDefinition::Program(p) => {
                    collect_items(&p.name.name, &p.items, &wanted, &mut props)
                }
                SourceDefinition::Package(p) => {
                    for item in &p.items {
                        if let PackageItem::Class(c) = item {
                            collect_class(&p.name.name, c, &wanted, &mut props);
                        }
                    }
                }
                SourceDefinition::Class(c) => collect_class("", c, &wanted, &mut props),
                SourceDefinition::Typedef(_) | SourceDefinition::Udp(_) => {}
            }
        }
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

/// `collect_class` for every class declared in `items`, the body of the
/// module, interface or program `owner`, and in its generate blocks. Every
/// branch is read, taken or not: `declared_bounds` picks the declaration.
fn collect_items<'a>(
    owner: &'a str,
    items: &'a [ModuleItem],
    wanted: &HashSet<&str>,
    out: &mut StaticProps<'a>,
) {
    for item in items {
        match item {
            ModuleItem::ClassDeclaration(c) => collect_class(owner, c, wanted, out),
            ModuleItem::GenerateRegion(g) => collect_items(owner, &g.items, wanted, out),
            ModuleItem::GenerateIf(g) => {
                for (_, items) in &g.branches {
                    collect_items(owner, items, wanted, out);
                }
            }
            ModuleItem::GenerateFor(g) => collect_items(owner, &g.items, wanted, out),
            ModuleItem::GenerateCase(g) => {
                for arm in &g.arms {
                    collect_items(owner, &arm.items, wanted, out);
                }
            }
            _ => {}
        }
    }
}

/// Add the static properties of class `c`, declared in `owner`, to `out`
/// under (class name, property name), and those of its nested classes. Only
/// a class named in `wanted` is recorded. Classes of one name share an entry.
fn collect_class<'a>(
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
            ClassItem::Class(inner) => collect_class(owner, inner, wanted, out),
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
    // A fixed array, or else a collection of fixed-size rows.
    let shape = match cd.static_nd_arrays.get(prop) {
        Some((shape, _)) => shape.clone(),
        None => row_bounds(cd.prop_coll_shapes.get(prop)?)?,
    };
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
    directed_bounds(elab, &declared, &shape)
}

/// The (low, high) bounds `shape` in the direction that `declared` gives each
/// dimension: (left, right). None if there are more or fewer dimensions.
fn directed_bounds(
    elab: &ElaboratedModule,
    declared: &[UnpackedDimension],
    shape: &[(i64, i64)],
) -> Option<Vec<(i64, i64)>> {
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
    module_typedef_dims(elab, dt)
}

/// `typedef_dims` for a type that no class declares.
fn module_typedef_dims(elab: &ElaboratedModule, dt: &DataType) -> Option<Vec<UnpackedDimension>> {
    let DataType::TypeReference { name, .. } = dt else {
        return None;
    };
    elab.typedef_unpacked_dims
        .get(&name.qualified())
        .or_else(|| elab.typedef_unpacked_dims.get(&name.name.name))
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
