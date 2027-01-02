//! §6.20.3, §8.25, §11.6.1: the bounds of a vector argument of a class variable in a
//! module (`C #(logic [P-1:0]) c;`). Elaboration evaluates them with 64 bits, whatever the
//! widths and the signs of the constants are, so they are evaluated again as written.

use super::{
    Around, Place, Source, each_range, each_range_mut, in_place, integer, is_number, place,
};
use super::{bound_number, literal, own_value, reads_name, refolded, vector_arg, vector_arg_mut};
use xezim_core::SourceDefinition;
use xezim_core::ast::decl::{DataDeclaration, ModuleItem};
use xezim_core::ast::expr::{ExprKind, Expression, NumberLiteral};
use xezim_core::ast::types::DataType;
use xezim_core::elaborate::ElaboratedModule;
use xezim_core::hasher::HashMap;

/// The bounds as written, by the module, the name of the variable and their places. None
/// where the module has two for these.
type Bounds<'a> = HashMap<(&'a str, &'a str, Place), Option<[&'a Expression; 2]>>;

/// Put the values of the bounds of the vectors among the class arguments of the variables
/// of module instances in place of the numbers that elaboration has.
pub(super) fn evaluate<'a>(
    definitions: &'a HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
    source: &Source<'a>,
) {
    let mut bounds = Bounds::default();
    for def in definitions.values() {
        let (name, items) = match def {
            SourceDefinition::Module(m) => (&m.name.name, &m.items),
            SourceDefinition::Interface(i) => (&i.name.name, &i.items),
            SourceDefinition::Program(p) => (&p.name.name, &p.items),
            _ => continue,
        };
        collect(name, items, &mut Vec::new(), &mut bounds);
    }
    let instances = elab.instances.iter();
    let instances: HashMap<&str, &str> = instances
        .map(|i| (i.path.as_str(), i.def_name.as_str()))
        .collect();
    let mut found = Vec::new();
    for (key, args) in &elab.class_type_args {
        let mut scopes = std::iter::successors(Some(key.as_str()), |k| Some(k.rsplit_once('.')?.0));
        let module = scopes.find_map(|scope| instances.get(scope).copied());
        let module = module.unwrap_or(&elab.name);
        let variable = key.rsplit('.').next().unwrap_or(key);
        let around = Around {
            name: key,
            module: Some(module),
            package: None,
            in_block: false,
        };
        let mut args = args.clone();
        let mut is_new = false;
        for dt in args.iter_mut().filter_map(vector_arg_mut) {
            each_range_mut(dt, &mut |left, right| {
                // A genvar is a number with a size, which the name of a specialization
                // can't have.
                for e in [&mut *left, &mut *right] {
                    if is_sized(e)
                        && let Some(number) = known_number(e.clone())
                    {
                        is_new = true;
                        *e = number;
                    }
                }
                let at = (module, variable, place(left.span, right.span));
                if let Some(Some(bounds)) = bounds.get(&at)
                    && let Some([l, r]) = refolded(
                        elab,
                        source,
                        [left, right],
                        *bounds,
                        &|bound| {
                            let bound = in_place(elab, source, &[], (around, true), bound)?;
                            known_number(bound)
                        },
                        &|| vec![module],
                    )
                {
                    is_new = true;
                    (*left, *right) = (l, r);
                }
            });
        }
        if is_new {
            found.push((key.clone(), args));
        }
    }
    elab.class_type_args.extend(found);
}

/// Whether `e` is a literal like `32'sd1`.
fn is_sized(e: &Expression) -> bool {
    matches!(&e.kind, ExprKind::Number(n)
        if matches!(**n, NumberLiteral::Integer { size: Some(_), .. }))
}

/// `bound` as a number. None when its value isn't known. One of the whole range of 64 bits or
/// more stays as written.
fn known_number(bound: Expression) -> Option<Expression> {
    let v = own_value(&bound)?;
    Some(match bound_number(&v) {
        Some(n) if v.is_signed || v.width <= 32 || n >= 0 => {
            Expression::new(literal(&integer(n)), bound.span)
        }
        _ => bound,
    })
}

/// The constant `bound` of a default or a base argument with the number that it is, where that
/// has at most 32 bits. Any other one stays: a run evaluates it.
pub(super) fn as_int(bound: Expression) -> Expression {
    let v = own_value(&bound).filter(|v| v.width <= 32);
    match v.as_ref().and_then(bound_number) {
        Some(n) => Expression::new(literal(&integer(n)), bound.span),
        None => bound,
    }
}

/// Add the bounds of the class variables among `items` to `out`. `genvars` has those of the
/// loop generate blocks around `items`: elaboration knows their values, and the design
/// doesn't, so the bounds that read one are left out.
fn collect<'a>(
    module: &'a str,
    items: &'a [ModuleItem],
    genvars: &mut Vec<&'a str>,
    out: &mut Bounds<'a>,
) {
    for item in items {
        match item {
            ModuleItem::DataDeclaration(d) => add(module, d, genvars, out),
            ModuleItem::GenerateFor(g) => {
                genvars.push(&g.var);
                collect(module, &g.items, genvars, out);
                genvars.pop();
            }
            ModuleItem::GenerateRegion(g) => collect(module, &g.items, genvars, out),
            ModuleItem::GenerateIf(g) => {
                for (_, items) in &g.branches {
                    collect(module, items, genvars, out);
                }
            }
            ModuleItem::GenerateCase(g) => {
                for arm in &g.arms {
                    collect(module, &arm.items, genvars, out);
                }
            }
            _ => {}
        }
    }
}

/// Add the bounds in the class arguments of the variables that `d` declares to `out`.
fn add<'a>(module: &'a str, d: &'a DataDeclaration, genvars: &[&str], out: &mut Bounds<'a>) {
    let DataType::TypeReference { type_args, .. } = &d.data_type else {
        return;
    };
    for dt in type_args.iter().filter_map(vector_arg) {
        each_range(dt, &mut |left, right| {
            let reads_genvar = |e| reads_name(e, &|name| genvars.contains(&name));
            if is_number(left) && is_number(right) || reads_genvar(left) || reads_genvar(right) {
                return;
            }
            for v in &d.declarators {
                let at = (module, v.name.name.as_str(), place(left.span, right.span));
                let entry = out.entry(at);
                entry
                    .and_modify(|b| *b = None)
                    .or_insert(Some([left, right]));
            }
        });
    }
}
