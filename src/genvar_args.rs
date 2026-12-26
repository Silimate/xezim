//! §8.23, §27.4: a variable or typedef in a loop generate block whose type is
//! nested in a class with arguments (`outer #(i)::inner k;`). Elaboration
//! leaves the genvar in them, so each gets its index from the parsed modules
//! before those are dropped.

use crate::class_type_ranges::{integer, put_names_in_args};
use xezim_core::SourceDefinition;
use xezim_core::ast::decl::ModuleItem;
use xezim_core::ast::types::DataType;
use xezim_core::elaborate::ElaboratedModule;
use xezim_core::hasher::HashMap;

/// The genvars around a declaration, the outer loop's first, by its module and
/// the place of its type.
type Genvars<'a> = HashMap<(&'a str, (u32, u32)), Vec<&'a str>>;

/// Put the index of each loop generate block for its genvar in the arguments
/// of the classes around the types of variables and typedefs.
pub fn record_genvar_args(
    definitions: &HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    let mut genvars = Genvars::default();
    for def in definitions.values() {
        let (name, items) = match def {
            SourceDefinition::Module(m) => (&m.name.name, &m.items),
            SourceDefinition::Interface(i) => (&i.name.name, &i.items),
            SourceDefinition::Program(p) => (&p.name.name, &p.items),
            _ => continue,
        };
        collect(name, items, &mut Vec::new(), &mut genvars);
    }
    if genvars.is_empty() {
        return;
    }
    let instances = elab.instances.iter();
    let instances: HashMap<&str, &str> = instances
        .map(|i| (i.path.as_str(), i.def_name.as_str()))
        .collect();
    // The declaration `key` with the indices in its name for the genvars.
    let indexed = |key: &str, dt: &DataType| {
        let place = nested_type_place(dt)?;
        let mut scopes = std::iter::successors(Some(key), |k| Some(k.rsplit_once('.')?.0));
        let instance = scopes.find_map(|s| Some((s, *instances.get(s)?)));
        let (path, module) = instance.unwrap_or(("", &elab.name));
        let names = genvars.get(&(module, place))?;
        let indices = key[path.len()..].split('[').skip(1);
        let indices: Option<Vec<i64>> =
            indices.map(|s| s.split(']').next()?.parse().ok()).collect();
        let indices = indices.filter(|found| found.len() == names.len())?;
        let mut dt = dt.clone();
        // §23.9: a constant of a block in the loop hides the genvar.
        let blocks = std::iter::successors(Some(key), |k| Some(k.rsplit_once('.')?.0));
        let blocks: Vec<&str> = blocks.take_while(|b| b.len() > path.len()).collect();
        let is_hidden = |name: &str| {
            let mut constants = blocks.iter().map(|b| format!("{b}.{name}"));
            constants.any(|c| elab.parameters.contains_key(&c))
        };
        put_names_in_args(&mut dt, &mut |name| {
            let loop_of = names.iter().position(|n| *n == name)?;
            (!is_hidden(name)).then(|| integer(indices[loop_of]))
        });
        Some((key.to_string(), dt))
    };
    let variables = elab.var_decl_types.iter();
    let variables: Vec<_> = variables.filter_map(|(k, dt)| indexed(k, dt)).collect();
    let typedefs = elab.typedef_types.iter();
    let typedefs: Vec<_> = typedefs.filter_map(|(k, dt)| indexed(k, dt)).collect();
    for (key, dt) in variables {
        elab.var_decl_types.insert(key, dt);
    }
    elab.typedef_types.extend(typedefs);
}

/// Add the declarations in the loop generate blocks among `items` to `out`.
/// `around` has the genvars of the loops that `items` are in.
fn collect<'a>(
    module: &'a str,
    items: &'a [ModuleItem],
    around: &mut Vec<&'a str>,
    out: &mut Genvars<'a>,
) {
    for item in items {
        let dt = match item {
            ModuleItem::DataDeclaration(d) => &d.data_type,
            ModuleItem::TypedefDeclaration(t) => &t.data_type,
            ModuleItem::GenerateFor(g) => {
                around.push(&g.var);
                collect(module, &g.items, around, out);
                around.pop();
                continue;
            }
            ModuleItem::GenerateRegion(g) => {
                collect(module, &g.items, around, out);
                continue;
            }
            ModuleItem::GenerateIf(g) => {
                for (_, items) in &g.branches {
                    collect(module, items, around, out);
                }
                continue;
            }
            ModuleItem::GenerateCase(g) => {
                for arm in &g.arms {
                    collect(module, &arm.items, around, out);
                }
                continue;
            }
            _ => continue,
        };
        if let Some(place) = nested_type_place(dt).filter(|_| !around.is_empty()) {
            out.insert((module, place), around.clone());
        }
    }
}

/// Where `dt` is in the source, when it is a name in a class with arguments.
fn nested_type_place(dt: &DataType) -> Option<(u32, u32)> {
    match dt {
        DataType::TypeReference { name, span, .. }
            if name.scopes.iter().any(|s| !s.type_args.is_empty()) =>
        {
            Some((span.start, span.end))
        }
        _ => None,
    }
}
