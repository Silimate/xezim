//! §6.20.3, §8.25: the packed ranges of class properties and typedefs that
//! `$bits` of a type of the class sizes (`logic [$bits(w_t):0] p;`). The class
//! table has the value of the default specialization in them, so those that a
//! parameter can change are read back from the parsed classes before those are
//! dropped.

mod arguments;
mod bounds;
mod calls;
mod reader;
mod unread;

use crate::static_array_bounds::for_each_class;
pub(crate) use bounds::{
    Named, Text, actual, fold_parts, integer, is_query, put_text_order, selects_number, value_of,
};
use bounds::{bound_number, is_order, literal, own_value, settle_bound, value_text};
pub(crate) use calls::KnownCalls;
use std::cell::{Cell, OnceCell};
use std::sync::Arc;
pub(crate) use unread::{Unread, scopes_of};
use xezim_core::ast::Span;
use xezim_core::ast::decl::{
    ClassDeclaration, ClassItem, ClassMethod, ClassMethodKind, ImportItem, PackageItem, ParamValue,
    ParameterKind,
};
use xezim_core::ast::expr::{ExprKind, Expression};
use xezim_core::ast::types::{
    DataType, IntegerVectorType, PackedDimension, Signing, SimpleType, UnpackedDimension,
};
use xezim_core::elaborate::{
    ElaboratedClass, ElaboratedModule, TypeQueryDims, const_eval_i64_with_params,
    data_type_to_spec_fragment, for_each_sub_expr, for_each_sub_expr_mut, is_type_signed_resolved,
    resolve_type_width, type_query_bound, type_query_dims_of,
};
use xezim_core::hasher::{HashMap, HashSet};
use xezim_core::{SourceDefinition, Value};

/// The bounds as written, by the class that declares them and their places in
/// its source, which the values in the class table keep, and whether a
/// generate block has the class. None where two classes of one name share the
/// places.
type Ranges<'a> = HashMap<(&'a str, Place), Option<([&'a Expression; 2], bool)>>;
type Place = (u32, u32, u32, u32);

/// What the elaborated design doesn't have of the source.
#[derive(Default)]
struct Source<'a> {
    ranges: Ranges<'a>,
    /// The properties with unpacked dimensions, by the name of their class.
    arrays: HashSet<(&'a str, &'a str)>,
    /// §26.6: the exports of each package.
    exports: HashMap<&'a str, Vec<&'a ImportItem>>,
    selects: OnceCell<SelectRanges>,
    unread: Unread,
    typedefs: OnceCell<TypedefKeys>,
}

impl<'a> Source<'a> {
    /// Add the bounds of a range that the class `c` writes, which a generate block has
    /// when `in_block`.
    fn add(&mut self, c: &'a ClassDeclaration, bounds: [&'a Expression; 2], in_block: bool) {
        let at = (c.name.name.as_str(), place(bounds[0].span, bounds[1].span));
        let range = self.ranges.entry(at);
        range
            .and_modify(|r| *r = None)
            .or_insert(Some((bounds, in_block)));
    }

    fn keys(&self, elab: &ElaboratedModule) -> &TypedefKeys {
        self.typedefs.get_or_init(|| TypedefKeys::new(elab))
    }

    fn selects(&self, elab: &ElaboratedModule) -> &SelectRanges {
        self.selects.get_or_init(|| SelectRanges::new(elab))
    }
}

/// Put the packed ranges that `$bits` of a type of the class sizes back into
/// the property types and typedefs of the class table, as written, where a
/// parameter of the class can change them. Also those of a vector class argument
/// or default with an element or a member of a constant, or with another width or
/// sign than 64 bits, which elaboration left a number for.
pub fn record_class_type_ranges<'a>(
    definitions: &'a HashMap<String, SourceDefinition>,
    elab: &mut ElaboratedModule,
) {
    if elab.classes.is_empty() {
        return;
    }
    let selects = OnceCell::new();
    let unread = unread::record(definitions, elab, &selects);
    let mut source = Source {
        selects,
        unread,
        ..Default::default()
    };
    for_each_class(definitions, &mut |_, c, in_block| {
        let params = c.params.iter().flat_map(|p| match &p.kind {
            ParameterKind::Type { assignments } => &assignments[..],
            ParameterKind::Data { .. } => &[],
        });
        let base = c.extends.iter().flat_map(|base| &base.args);
        let base = base.filter_map(|arg| match arg {
            ParamValue::Type(dt) => Some(dt),
            ParamValue::Expr(e) => vector_arg(e),
        });
        for dt in params.filter_map(|p| p.init.as_ref()).chain(base) {
            if matches!(dt, DataType::IntegerVector { .. }) {
                each_range(dt, &mut |left, right| {
                    if !is_number(left) || !is_number(right) {
                        source.add(c, [left, right], in_block);
                    }
                });
            }
        }
        for item in &c.items {
            let dt = match item {
                ClassItem::Property(p) => {
                    let arrays = p.declarators.iter().filter(|d| !d.dimensions.is_empty());
                    let arrays = arrays.map(|d| (c.name.name.as_str(), d.name.name.as_str()));
                    source.arrays.extend(arrays);
                    &p.data_type
                }
                ClassItem::Typedef(td) => &td.data_type,
                _ => continue,
            };
            each_range(dt, &mut |left, right| {
                if reads_type([left, right], &|_| true) {
                    source.add(c, [left, right], in_block);
                }
            });
            if let DataType::TypeReference { type_args, .. } = dt {
                for dt in type_args.iter().filter_map(vector_arg) {
                    each_range(dt, &mut |left, right| {
                        if [left, right]
                            .into_iter()
                            .any(|e| needs_source(e) || reads_part(e) || reads_name(e, &|_| true))
                        {
                            source.add(c, [left, right], in_block);
                        }
                    });
                }
            }
        }
    });
    for def in definitions.values() {
        if let SourceDefinition::Package(p) = def {
            let exports = p.items.iter().filter_map(|item| match item {
                PackageItem::Export(e) => Some(&e.items),
                _ => None,
            });
            source
                .exports
                .insert(&p.name.name, exports.flatten().collect());
        }
    }
    arguments::evaluate(definitions, elab, &source);
    if source.ranges.is_empty() {
        return;
    }
    let sized: HashSet<&str> = source.ranges.keys().map(|(class, _)| *class).collect();
    let classes = elab.classes.iter();
    let classes = classes.filter(|(_, cd)| sized.contains(declared_name(cd)));
    let mut keys: Vec<String> = classes.map(|(key, _)| key.clone()).collect();
    keys.sort_unstable();
    for key in &keys {
        restore_header(elab, key, &source);
    }
    // A typedef put back can size others, also those of a derived class.
    while (keys.iter()).fold(false, |any, key| restore_ranges(elab, key, &source) | any) {}
}

/// The name that the parsed class of `cd` has: a class of a module instance
/// has the path of the instance before it.
fn declared_name(cd: &ElaboratedClass) -> &str {
    cd.name.rsplit('.').next().unwrap_or(&cd.name)
}

/// `record_class_type_ranges` for the class `key`. Whether a value was replaced.
fn restore_ranges(elab: &mut ElaboratedModule, key: &str, source: &Source<'_>) -> bool {
    let cd = &elab.classes[key];
    let chain = classes_seen(elab, cd);
    let names = sized_names(&chain);
    let has = |cd: &ElaboratedClass, name: &str| cd.param_types.contains_key(name);
    let is_outside = |name: &str| !has(cd, name) && chain.iter().any(|cd| has(cd, name));
    let mut properties = cd.property_types.clone();
    let mut typedefs = cd.typedef_targets.clone();
    let mut property_args = cd.property_type_args.clone();
    let (found, changed) = (Cell::new(false), Cell::new(false));
    let restore = |left: &mut Expression, right: &mut Expression, is_arg: bool| {
        let at = (declared_name(cd), place(left.span, right.span));
        if is_arg
            && let Some(Some((bounds, _))) = source.ranges.get(&at)
            && bounds
                .iter()
                .any(|bound| source.unread.is_in(&|| scopes_of(elab, cd), bound))
        {
            // A run finds the name, and leaves the argument as it is.
            found.set(true);
            (*left, *right) = (bounds[0].clone(), bounds[1].clone());
            return;
        }
        if let Some(Some((bounds, in_block))) = source.ranges.get(&at)
            && match is_arg {
                // §8.13, §8.23: elaboration knows only the constants of the class itself.
                true => {
                    needs_source(left)
                        || needs_source(right)
                        || (bounds.iter()).any(|bound| reads_name(bound, &is_outside))
                }
                false => reads_type(*bounds, &|name| names.contains(name)),
            }
            && bounds.iter().all(|bound| match is_arg {
                true => source.selects(elab).are_known(bound),
                false => !source.selects(elab).have_offset(bound),
            })
            && let [Some(l), Some(r)] =
                bounds.map(|bound| in_scope(elab, source, &chain, (*in_block, is_arg), bound))
        {
            // Elaboration leaves a range that it can't evaluate as written.
            changed.set(changed.get() || is_number(left) && is_number(right));
            found.set(true);
            (*left, *right) = (l, r);
        }
    };
    let mut args: Vec<&mut Expression> = property_args.values_mut().flatten().collect();
    let mut typedef_args = Vec::new();
    for (types, args) in [
        (&mut properties, &mut args),
        (&mut typedefs, &mut typedef_args),
    ] {
        for dt in types.values_mut() {
            each_range_mut(dt, &mut |left, right| restore(left, right, false));
            if let DataType::TypeReference { type_args, .. } = dt {
                args.extend(type_args);
            }
        }
    }
    for dt in args.into_iter().filter_map(vector_arg_mut) {
        each_range_mut(dt, &mut |left, right| restore(left, right, true));
    }
    for dt in typedef_args.into_iter().filter_map(vector_arg_mut) {
        let (as_was, flags) = (dt.clone(), (found.get(), changed.get()));
        each_range_mut(dt, &mut |left, right| restore(left, right, true));
        // §8.25: the text of the arguments names the class, or else its defaults.
        if data_type_to_spec_fragment(dt).is_none() {
            *dt = as_was;
            found.set(flags.0);
            changed.set(flags.1);
        }
    }
    let changed = changed.get();
    if found.get()
        && let Some(cd) = elab.classes.get_mut(key)
    {
        let cd = Arc::make_mut(cd);
        (cd.property_types, cd.typedef_targets) = (properties, typedefs);
        cd.property_type_args = property_args;
    }
    changed
}

/// §6.20.3, §11.6.1: put the bounds of the vectors that are the defaults of the type
/// parameters of the class `key`, or arguments of its base, back where elaboration has a
/// number for them. It evaluates them with 64 bits, whatever the widths and the signs of
/// the constants are.
fn restore_header(elab: &mut ElaboratedModule, key: &str, source: &Source<'_>) {
    let cd = &elab.classes[key];
    let chain = classes_seen(elab, cd);
    // Whether the vector `dt` changes.
    let restore = |dt: &mut DataType| {
        let mut is_new = false;
        each_range_mut(dt, &mut |left, right| {
            let at = (declared_name(cd), place(left.span, right.span));
            if let Some(Some((bounds, in_block))) = source.ranges.get(&at)
                && let Some([l, r]) = refolded(
                    elab,
                    source,
                    [left, right],
                    *bounds,
                    &|bound| {
                        let bound = in_scope(elab, source, &chain, (*in_block, true), bound)?;
                        Some(arguments::as_int(bound))
                    },
                    &|| scopes_of(elab, cd),
                )
            {
                is_new = true;
                (*left, *right) = (l, r);
            }
        });
        is_new
    };
    let mut defaults = cd.type_param_default_types.clone();
    let mut texts = cd.type_param_defaults.clone();
    let mut is_new = false;
    for (name, dt) in &mut defaults {
        let mut new = dt.clone();
        // §8.25: the text of the default names the specialization.
        if matches!(dt, DataType::IntegerVector { .. })
            && restore(&mut new)
            && let Some(text) = data_type_to_spec_fragment(&new)
        {
            is_new = true;
            *dt = new;
            if let Some(entry) = texts.iter_mut().find(|(n, _)| n == name) {
                entry.1 = text;
            }
        }
    }
    let mut base = cd.extends_param_values.clone();
    let mut base_texts = cd.extends_type_args.clone();
    for (arg, text) in base.iter_mut().zip(&mut base_texts) {
        let mut label = None;
        let dt = match arg {
            ParamValue::Type(dt) if matches!(dt, DataType::IntegerVector { .. }) => dt,
            ParamValue::Type(_) => continue,
            ParamValue::Expr(e) => {
                if let ExprKind::NamedArg(named) = &e.kind {
                    label = Some(named.name.name.clone());
                }
                match vector_arg_mut(e) {
                    Some(dt) => dt,
                    None => continue,
                }
            }
        };
        let mut new = dt.clone();
        if restore(&mut new)
            && let Some(of_type) = data_type_to_spec_fragment(&new)
        {
            is_new = true;
            *dt = new;
            *text = match label {
                Some(label) => format!(".{label}({of_type})"),
                None => of_type,
            };
        }
    }
    if is_new && let Some(cd) = elab.classes.get_mut(key) {
        let cd = Arc::make_mut(cd);
        (cd.type_param_default_types, cd.type_param_defaults) = (defaults, texts);
        let values = base.iter().filter_map(|arg| match arg {
            ParamValue::Expr(e) => Some(e.clone()),
            ParamValue::Type(_) => None,
        });
        cd.extends_args = values.collect();
        (cd.extends_param_values, cd.extends_type_args) = (base, base_texts);
    }
}

/// The range `now` of a vector argument or default with the bounds that its source `bounds`
/// have, where elaboration put a number for one of those. `value` evaluates a bound, and
/// `scopes` has the scopes that a name in it is looked up in. The bounds stay as written
/// where elaboration misreads a constant in them: a run doesn't take a width from those.
/// None when elaboration left the range as it is, or when a bound has no known value.
fn refolded<'n>(
    elab: &ElaboratedModule,
    source: &Source<'_>,
    now: [&Expression; 2],
    bounds: [&Expression; 2],
    value: &dyn Fn(&Expression) -> Option<Expression>,
    scopes: &dyn Fn() -> Vec<&'n str>,
) -> Option<[Expression; 2]> {
    let is_folded = |(now, bound): (&Expression, &Expression)| {
        needs_source(now) || is_number(now) && !is_number(bound)
    };
    if !now.into_iter().zip(bounds).any(is_folded) {
        return None;
    }
    let is_misread = |bound: &Expression| {
        source.unread.is_in(scopes, bound) || source.selects(elab).have_offset(bound)
    };
    if bounds.into_iter().any(is_misread) {
        return Some(bounds.map(Expression::clone));
    }
    match bounds.map(value) {
        [Some(left), Some(right)] => Some([left, right]),
        _ => None,
    }
}

/// Whether `e` is a literal number.
fn is_number(e: &Expression) -> bool {
    matches!(e.kind, ExprKind::Number(_))
}

/// The class `cd`, its bases and the classes around them, inner scopes first.
pub(crate) fn classes_seen<'a>(
    elab: &'a ElaboratedModule,
    cd: &'a ElaboratedClass,
) -> Vec<&'a ElaboratedClass> {
    let mut seen: Vec<&ElaboratedClass> = Vec::new();
    let mut todo = vec![cd];
    while let Some(cd) = todo.pop() {
        if !seen.iter().any(|c| std::ptr::eq(*c, cd)) {
            seen.push(cd);
            let next = [&cd.enclosing, &cd.extends].into_iter().flatten();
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

/// What has a bound, outside of all classes: names in it are looked up from there.
#[derive(Clone, Copy)]
struct Around<'a> {
    /// The outermost class, or the variable, with the path of its scope before it.
    name: &'a str,
    module: Option<&'a str>,
    package: Option<&'a str>,
    /// Whether a generate block has the class. Which one isn't known.
    in_block: bool,
}

impl<'a> Around<'a> {
    /// The place of the outermost class around `cd`. None when elaboration doesn't have
    /// that one.
    fn of_class(
        elab: &'a ElaboratedModule,
        cd: &'a ElaboratedClass,
        in_block: bool,
    ) -> Option<Self> {
        let mut cd = cd;
        while let Some(outer) = cd.enclosing.as_ref() {
            cd = elab.classes.get(outer)?;
        }
        Some(Self {
            name: &cd.name,
            module: cd.declaring_module.as_deref(),
            package: elab
                .class_decl_pkg
                .get(declared_name(cd))
                .map(String::as_str),
            in_block,
        })
    }
}

/// `in_place` for a bound written in the first of `classes`, which a generate block has
/// when `in_block`.
fn in_scope(
    elab: &ElaboratedModule,
    source: &Source<'_>,
    classes: &[&ElaboratedClass],
    (in_block, is_arg): (bool, bool),
    bound: &Expression,
) -> Option<Expression> {
    let around = Around::of_class(elab, classes[0], in_block)?;
    in_place(elab, source, classes, (around, is_arg), bound)
}

/// §23.9: `bound`, written in the first of `classes` or `around` them, with the values of
/// the constants around the class, and in a type query with their types. A name
/// that is no constant stays. None when the name could read a wrong value. What else
/// isn't known gives None in an argument, which has 64 bits then, but not in the
/// range of a property, which would be one of another type.
fn in_place(
    elab: &ElaboratedModule,
    source: &Source<'_>,
    classes: &[&ElaboratedClass],
    (around, is_arg): (Around<'_>, bool),
    bound: &Expression,
) -> Option<Expression> {
    let mut called: HashSet<String> = HashSet::default();
    for_each_sub_expr(bound, &mut |e| {
        if let ExprKind::Call(call) = &e.kind {
            called.extend(plain_name(&call.func).map(str::to_string));
        }
    });
    let is_member = |cd: &ElaboratedClass, name: &str| {
        cd.typedef_targets.contains_key(name)
            || cd.type_param_names.iter().any(|n| n == name)
            || cd.param_defaults.iter().any(|(n, _)| n == name)
    };
    let stays = |name: &str| {
        classes.iter().any(|cd| is_member(cd, name))
            || called.contains(name)
            || elab.typedef_types.contains_key(name)
            || elab.classes.contains_key(name)
            || elab.packages.contains(name)
    };
    // The place in `classes` and the type of the property that `name` is.
    let property = |name: &str| {
        let is_in =
            |cd: &&ElaboratedClass| is_member(cd, name) || cd.property_types.contains_key(name);
        let at = classes.iter().position(is_in)?;
        let dt = classes[at].property_types.get(name)?;
        (!is_member(classes[at], name)).then_some((at, dt))
    };
    // Its type, when `bound` can have that: it is no array, and no inner class
    // hides a name in it.
    let property_type = |name: &str| {
        let (at, dt) = property(name)?;
        let hidden = |n: &str| classes[..at].iter().any(|cd| is_member(cd, n));
        let class = declared_name(classes[at]);
        (!source.arrays.contains(&(class, name))
            && !is_array_type(elab, classes, dt)
            && !type_names(dt, &hidden))
        .then_some(dt)
    };
    let itself = |_: &str, v: &Value| Some(v.clone());
    let mut result = bound.clone();
    let text_of = |name: Named<'_>| {
        let name = match name {
            Named::Result(name) => return result_text(elab, name),
            Named::Value(name) | Named::Type(name) | Named::Wide(name) => name,
        };
        if let Some(cd) = classes.iter().find(|cd| is_member(cd, name)) {
            return param_text(elab, cd, name);
        }
        let mut text = Cell::new(Text::Open(None));
        constant_around(elab, source, around, name, &|key, v| {
            text.set(constant_text(elab, key));
            Some(v.clone())
        });
        // Without a value, the bound isn't known below.
        *text.get_mut()
    };
    if !put_text_order(&mut result, &text_of) && is_arg {
        return None;
    }
    let (mut is_known, mut has_sizes) = (true, true);
    let mut constant_of = |name: &str, in_query: bool, read: Read<'_>| {
        // `CF.a` and `LIST[1]` are constants of their own.
        let first = name.split(['.', '[', ':']).next().unwrap_or(name);
        if stays(first) && !name.contains("::") {
            return None;
        }
        let value = constant_around(elab, source, around, name, read);
        if in_query && !name.contains("::") && property(first).is_some() {
            is_known &= value == Some(None);
            return None;
        }
        is_known &= value.is_some();
        value.flatten()
    };
    for_each_sub_expr_mut(&mut result, &mut |e| {
        let ExprKind::SystemCall(call) = &mut e.kind else {
            return;
        };
        let query = call.name.as_str();
        let Some((operand, rest)) = call.args.split_first_mut() else {
            return;
        };
        if query != TYPE_OPERATOR && !TYPE_QUERIES.contains(&query) {
            return;
        }
        let whole = type_operand(operand);
        if let Some(dt) = plain_name(whole).and_then(property_type) {
            operand.kind = ExprKind::TypeLiteral(Box::new(dt.clone()));
            return;
        }
        if query == "$bits"
            && let Some(name) = plain_name(whole)
            && !classes.iter().any(|cd| is_member(cd, name))
            && let Some(bits) = typedef_bits(elab, source.keys(elab), around.name, name)
            && (is_arg || bits.is_some())
        {
            has_sizes &= bits.is_some();
            e.kind = literal(&integer(bits.unwrap_or(0)));
            return;
        }
        if query != TYPE_OPERATOR
            && let Some(name) = written_name(whole)
        {
            let dimension = match rest.first() {
                Some(dimension) => const_eval_i64_with_params(dimension, None),
                None => Some(1),
            };
            let answer = |key: &str, v: &Value| {
                query_constant(elab, (query, is_arg), dimension?, key, v).map(integer)
            };
            if let Some(v) = constant_of(&name, true, &answer) {
                e.kind = literal(&v);
                return;
            }
        }
        put_names(operand, &mut |name| constant_of(name, true, &itself));
        if query == "$bits"
            && !matches!(operand.kind, ExprKind::TypeLiteral(_))
            && let Some(v) = own_value(operand)
        {
            e.kind = literal(&integer(v.width.into()));
        }
    });
    put_names(&mut result, &mut |name| constant_of(name, false, &itself));
    for_each_sub_expr_mut(&mut result, &mut |e| {
        if let ExprKind::SystemCall(call) = &mut e.kind
            && call.name == "$__xz_named_cast"
            && let Some(dt) = written_name(&call.args[0])
                .filter(|name| name.contains("::") || !classes.iter().any(|cd| is_member(cd, name)))
                .and_then(|name| integral_typedef(elab, source, (around, is_arg), &name))
        {
            call.name = "$__xz_type_cast".to_string();
            call.args[0].kind = ExprKind::TypeLiteral(Box::new(dt));
        }
    });
    let is_whole = settle_bound(&mut result, is_arg, &|name| is_signed(elab, classes, name));
    is_known &= is_whole || !is_arg;
    (is_known && has_sizes).then_some(result)
}

/// §11.8.1: whether what `name` is in one of `classes`, or else in the design, is
/// signed. None when it is in neither, or a parameter with the type of its value.
/// A type parameter counts as its default.
fn is_signed(
    elab: &ElaboratedModule,
    classes: &[&ElaboratedClass],
    name: Named<'_>,
) -> Option<bool> {
    let result_of = |method: &ClassMethod| match &method.kind {
        ClassMethodKind::Task(_) => None,
        ClassMethodKind::Function(f)
        | ClassMethodKind::PureVirtual(f)
        | ClassMethodKind::Extern(f) => Some(f.return_type.clone()),
    };
    let dt = match name {
        Named::Wide(name) => {
            let dt = (classes.iter()).find_map(|cd| cd.property_types.get(name));
            return dt.map(|dt| is_wide(elab, dt));
        }
        Named::Type(name) => (classes.iter())
            .find_map(|cd| {
                let mut defaults = cd.type_param_default_types.iter();
                let default = defaults.find(|(n, _)| n == name).map(|(_, dt)| dt);
                cd.typedef_targets.get(name).or(default)
            })
            .or_else(|| elab.typedef_types.get(name))
            .cloned(),
        Named::Value(name) | Named::Result(name) => (classes.iter())
            .find_map(|cd| {
                let own = cd
                    .param_types
                    .get(name)
                    .or_else(|| cd.property_types.get(name));
                own.cloned().or_else(|| result_of(cd.methods.get(name)?))
            })
            .or_else(|| elab.functions.get(name).map(|f| f.return_type.clone())),
    }?;
    match &dt {
        DataType::Implicit {
            signing: None,
            dimensions,
            ..
        } if dimensions.is_empty() => None,
        _ => Some(is_type_signed_resolved(&dt, &elab.typedef_types)),
    }
}

/// Whether a value of type `dt` can need more than 64 bits: a string, a vector
/// with such a range, or a typedef that isn't known to be shorter.
pub(crate) fn is_wide(elab: &ElaboratedModule, dt: &DataType) -> bool {
    let bound = |e: &Expression| const_eval_i64_with_params(e, None);
    match dt {
        DataType::IntegerVector { dimensions, .. } => dimensions.iter().any(|d| match d {
            PackedDimension::Range { left, right, .. } => (bound(left).zip(bound(right)))
                .is_some_and(|(left, right)| left.abs_diff(right) >= 64),
            _ => false,
        }),
        DataType::TypeReference {
            name, dimensions, ..
        } => {
            let types = elab.typedefs.iter();
            let mut types = types.filter(|(key, _)| leaf(key) == name.name.name);
            let first = types.next();
            !dimensions.is_empty()
                || type_text(elab, dt, Text::Open(None)) != Text::Not
                || first.is_none_or(|(_, width)| *width > 64)
                || types.any(|(_, width)| *width > 64)
        }
        _ => type_text(elab, dt, Text::Open(None)) == Text::Is,
    }
}

/// Whether a value of type `dt` is a string, or `of_value` when `dt` doesn't tell.
fn type_text(elab: &ElaboratedModule, dt: &DataType, of_value: Text) -> Text {
    type_text_with(dt, of_value, &|name| {
        let types = elab.typedef_types.iter();
        let types = types.filter(|(key, _)| leaf(key) == name);
        types.map(|(_, dt)| dt).collect()
    })
}

/// `type_text` with the typedefs that `types` has for a name.
fn type_text_with<'e>(
    dt: &DataType,
    of_value: Text,
    types: &dyn Fn(&str) -> Vec<&'e DataType>,
) -> Text {
    match dt {
        DataType::Simple { kind, .. } if *kind == SimpleType::String => Text::Is,
        // It has the type of its value.
        DataType::Implicit { dimensions, .. } if dimensions.is_empty() => of_value,
        DataType::TypeReference { name, .. } => {
            let mut texts = types(&name.name.name).into_iter().map(|dt| match dt {
                DataType::TypeReference { .. } => of_value,
                _ => type_text_with(dt, of_value, types),
            });
            let first = texts.next().unwrap_or(of_value);
            match texts.all(|text| text == first) {
                true => first,
                false => of_value,
            }
        }
        _ => Text::Not,
    }
}

/// Whether the parameter `name` of the class `cd` is a string, by its type.
fn param_text(elab: &ElaboratedModule, cd: &ElaboratedClass, name: &str) -> Text {
    let dt = cd.property_types.get(name);
    let dt = dt.or_else(|| cd.param_types.get(name));
    dt.map_or(Text::Open(None), |dt| type_text(elab, dt, Text::Open(None)))
}

/// Whether the functions of the name `name` give a string.
fn result_text(elab: &ElaboratedModule, name: &str) -> Text {
    let functions = elab.functions.iter();
    let functions = functions.filter(|(key, _)| leaf(key) == leaf(name));
    let methods = elab.classes.values();
    let methods = methods.filter_map(|cd| match &cd.methods.get(leaf(name))?.kind {
        ClassMethodKind::Function(f)
        | ClassMethodKind::PureVirtual(f)
        | ClassMethodKind::Extern(f) => Some(&f.return_type),
        ClassMethodKind::Task(_) => None,
    });
    let types = functions.map(|(_, f)| &f.return_type).chain(methods);
    let mut texts = types.map(|dt| type_text(elab, dt, Text::Open(None)));
    let first = texts.next().unwrap_or(Text::Open(None));
    match texts.all(|text| text == first) {
        true => first,
        false => Text::Open(None),
    }
}

/// Whether the constant with the key `key` is a string.
fn constant_text(elab: &ElaboratedModule, key: &str) -> Text {
    let value = elab.parameters.get(key);
    let of_value = value.map_or(Text::Open(None), value_text);
    // An imported constant is there again without its package and its type.
    let is_copied = |from: &str| {
        from.strip_suffix(key)
            .is_some_and(|scope| scope.ends_with("::"))
            && elab.parameters.get(from) == value
    };
    let imported = || {
        let mut types = elab.param_decl_types.iter();
        types.find(|(from, _)| is_copied(from)).map(|(_, dt)| dt)
    };
    let own = elab.param_decl_types.get(key);
    match own.or_else(|| (leaf(key) == key).then(imported).flatten()) {
        // The table has it with as many bits as a string can have there.
        Some(dt @ DataType::TypeReference { .. }) if type_text(elab, dt, of_value) == Text::Is => {
            Text::Open(None)
        }
        Some(dt) => type_text(elab, dt, of_value),
        None => of_value,
    }
}

/// Whether `name`, read in the first of `classes`, is a string. Open when a
/// constant that may not be the one it names tells otherwise.
pub(crate) fn text_of(
    elab: &ElaboratedModule,
    classes: &[&ElaboratedClass],
    name: Named<'_>,
) -> Text {
    let name = match name {
        Named::Result(name) => return result_text(elab, name),
        Named::Value(name) | Named::Type(name) | Named::Wide(name) => name,
    };
    let has = |cd: &&&ElaboratedClass| cd.param_types.contains_key(name);
    if let Some(cd) = classes.iter().find(has) {
        return param_text(elab, cd, name);
    }
    let first = classes.first();
    let package = first.and_then(|cd| elab.class_decl_pkg.get(declared_name(cd)));
    let own = match (package, first.and_then(|cd| cd.name.rsplit_once('.'))) {
        _ if name.contains("::") => name.to_string(),
        (Some(package), _) => format!("{package}::{name}"),
        (None, Some((instance, _))) => format!("{instance}.{name}"),
        (None, None) => name.to_string(),
    };
    if elab.parameters.contains_key(&own) {
        return constant_text(elab, &own);
    }
    let keys = elab.parameters.keys().filter(|key| leaf(key) == leaf(name));
    let mut found = keys.map(|key| constant_text(elab, key));
    let first = found.next().unwrap_or(Text::Not);
    match found.all(|text| text == first) {
        true => first,
        false => Text::Open(None),
    }
}

/// The vector with the width and sign of the integral typedef `name`, which the
/// design has `around` a class.
fn integral_typedef(
    elab: &ElaboratedModule,
    source: &Source<'_>,
    (around, is_arg): (Around<'_>, bool),
    name: &str,
) -> Option<DataType> {
    let key = match typedef_key(elab, source.keys(elab), around.name, name) {
        Some(Some(key)) => key,
        _ if is_arg => return None,
        _ => {
            let instance = around.name.rsplit_once('.');
            let own = instance.map(|(path, _)| format!("{path}.{name}"));
            own.filter(|key| elab.typedef_types.contains_key(key))
                .unwrap_or_else(|| name.to_string())
        }
    };
    if !typedef_sizes(elab, &key)?.is_empty() {
        return None;
    }
    let dt = elab.typedef_types.get(&key)?;
    let width = match dt {
        DataType::IntegerVector { .. } | DataType::IntegerAtom { .. } | DataType::Enum(_) => {
            resolve_type_width(dt, Some(&elab.parameters), Some(&elab.typedefs))
        }
        _ => return None,
    };
    let span = Span::dummy();
    let bound = |n| Box::new(Expression::new(literal(&integer(n)), span));
    let (left, right) = (bound(i64::from(width) - 1), bound(0));
    Some(DataType::IntegerVector {
        kind: IntegerVectorType::Logic,
        signing: is_type_signed_resolved(dt, &elab.typedef_types).then_some(Signing::Signed),
        dimensions: vec![PackedDimension::Range { left, right, span }],
        span,
    })
}

/// `type(e)`, as the parser writes it.
const TYPE_OPERATOR: &str = "$__xz_type_op";

/// §20.6.2, §20.7: the functions that read the type of their operand, not its
/// value.
const TYPE_QUERIES: [&str; 9] = [
    "$bits",
    "$left",
    "$right",
    "$low",
    "$high",
    "$increment",
    "$size",
    "$dimensions",
    "$unpacked_dimensions",
];

/// The operand `e` of a type query without parentheses and `type(...)`.
fn type_operand(e: &Expression) -> &Expression {
    match &e.kind {
        ExprKind::Paren(inner) => type_operand(inner),
        ExprKind::SystemCall(call) if call.name == TYPE_OPERATOR && call.args.len() == 1 => {
            type_operand(&call.args[0])
        }
        _ => e,
    }
}

/// Whether `dt` names a typedef with unpacked dimensions that `classes` or the
/// design has.
fn is_array_type(elab: &ElaboratedModule, classes: &[&ElaboratedClass], dt: &DataType) -> bool {
    let DataType::TypeReference { name, .. } = dt else {
        return false;
    };
    let tables = classes.iter().map(|cd| &cd.typedef_unpacked_dims);
    let mut tables = tables.chain([&elab.typedef_unpacked_dims]);
    tables.any(|t| t.get(&name.name.name).is_some_and(|d| !d.is_empty()))
}

/// The bits of a string in an array constant and of one with a typedef.
const TEXT_WIDTH: u32 = 1024;

/// What the type query `query` gives for the constant `key` with the value `v`
/// (§6.20.2, §20.7).
fn query_constant(
    elab: &ElaboratedModule,
    (query, is_arg): (&str, bool),
    dimension: i64,
    key: &str,
    v: &Value,
) -> Option<i64> {
    let width = i64::from(v.width);
    if query == "$bits" {
        // §6.16: a string has the bits of its characters, but some have more here.
        let is_padded =
            is_arg && constant_text(elab, key) == Text::Open(None) && v.width >= TEXT_WIDTH;
        return (!is_padded).then_some(width);
    }
    if let Some(dims) = array_dims(elab, key) {
        // The table doesn't have the packed dimensions of the elements.
        let dims = TypeQueryDims {
            unpacked: dims.len(),
            dims,
            ..Default::default()
        };
        let query = Some(query).filter(|query| *query != "$dimensions")?;
        return type_query_bound(query, &dims, usize::try_from(dimension).ok()?);
    }
    let dims = match elab.param_decl_types.get(key) {
        Some(dt) => type_query_dims_of(
            dt,
            Some(&elab.parameters),
            Some(&elab.typedefs),
            Some(&elab.typedef_types),
        ),
        None => {
            // An array, a member or an imported name has no type here.
            let name = leaf(key);
            let element = format!("{key}[");
            if key.ends_with(']')
                || elab.parameters.keys().any(|k| k.starts_with(&element))
                || elab.param_decl_types.keys().any(|k| leaf(k) == name)
                || (key.rsplit_once('.')).is_some_and(|k| elab.parameters.contains_key(k.0))
            {
                return None;
            }
            TypeQueryDims {
                dims: vec![(width - 1, 0)],
                ..Default::default()
            }
        }
    };
    let ranges = dims.dims.iter().chain(&dims.whole);
    let bits: i64 = ranges.map(|(l, r)| (l - r).abs() + 1).product();
    if bits != width {
        return None;
    }
    type_query_bound(query, &dims, usize::try_from(dimension).ok()?)
}

/// §7.4.2: the declared bounds of the constant array `key`.
fn array_dims(elab: &ElaboratedModule, key: &str) -> Option<Vec<(i64, i64)>> {
    if let Some(dims) = elab.unpacked_decl_dims.get(key) {
        return Some(dims.to_vec());
    }
    let (low, high, _) = *elab.arrays.get(key)?;
    let is_descending = elab.descending_arrays.contains(key);
    Some(vec![if is_descending {
        (high, low)
    } else {
        (low, high)
    }])
}

/// The keys of the typedefs of the design, by their own names.
pub(crate) struct TypedefKeys {
    keys: HashMap<String, Vec<String>>,
    /// The paths of the module instances.
    instances: HashSet<String>,
}

impl TypedefKeys {
    /// The typedefs of all scopes of `elab`, by the name without the scope.
    pub(crate) fn new(elab: &ElaboratedModule) -> Self {
        let mut keys: HashMap<String, Vec<String>> = HashMap::default();
        for key in elab.typedefs.keys() {
            keys.entry(leaf(key).to_string())
                .or_default()
                .push(key.clone());
        }
        let instances = elab.instances.iter().map(|i| i.path.to_string());
        let instances = instances.collect();
        Self { keys, instances }
    }

    /// The keys of the typedefs `name` in all scopes.
    fn of(&self, name: &str) -> std::slice::Iter<'_, String> {
        let keys = self.keys.get(leaf(name));
        keys.map_or_else(Default::default, |keys| keys.iter())
    }

    /// Whether the constant or typedef `key` is in a module instance below `scope`.
    fn in_instance(&self, scope: &str, key: &str) -> bool {
        let mut path = key;
        while let Some((outer, _)) = path.rsplit_once('.').filter(|p| p.0.len() > scope.len()) {
            if self.instances.contains(outer) {
                return true;
            }
            path = outer;
        }
        false
    }
}

/// §23.9, §26.3: the key of the typedef that `name` is where the class `class` is:
/// one of the module instance or package around it, an imported one or one of the
/// compilation unit. Some(None) when it can be more than one, and None when it is
/// none.
fn typedef_key(
    elab: &ElaboratedModule,
    keys: &TypedefKeys,
    class: &str,
    name: &str,
) -> Option<Option<String>> {
    let has = |key: &String| elab.typedefs.contains_key(key);
    let same = |a: &String, b: &String| {
        let text = |key: &String| {
            let dt = elab.typedef_types.get(key);
            (dt.map(data_type_to_spec_fragment), typedef_sizes(elab, key))
        };
        elab.typedefs.get(a) == elab.typedefs.get(b) && text(a) == text(b)
    };
    if name.contains("::") {
        // Each module instance has the typedefs of its classes.
        let end = format!("::{name}");
        let key = Some(name.to_string()).filter(has)?;
        let mut others = keys.of(name).filter(|key| key.ends_with(&end));
        return Some(others.all(|other| same(other, &key)).then_some(key));
    }
    let cd = elab.classes.get(class);
    let class = cd.map_or(class, |cd| cd.name.as_str());
    let module = cd.and_then(|cd| cd.declaring_module.as_deref());
    let package = match (module, cd) {
        (None, Some(cd)) => elab.class_decl_pkg.get(declared_name(cd)),
        _ => None,
    };
    // The path of the instance, not of a class or a generate block in it.
    let mut path = class;
    let instance = loop {
        match path.rsplit_once('.') {
            Some((outer, _)) if keys.instances.contains(outer) => break outer,
            Some((outer, _)) => path = outer,
            None => break "",
        }
    };
    let scope = match instance {
        "" => String::new(),
        path => format!("{path}."),
    };
    if package.is_none() {
        // Which generate block has the class isn't known.
        let in_block = |key: &String| {
            let rest = key.strip_prefix(&scope).and_then(|k| k.strip_suffix(name));
            rest.is_some_and(|rest| rest.ends_with('.')) && !keys.in_instance(&scope, key)
        };
        if keys.of(name).any(in_block) {
            return Some(None);
        }
    }
    let own = match package {
        Some(package) => Some(format!("{package}::{name}")),
        None => (!scope.is_empty()).then(|| format!("{scope}{name}")),
    };
    if let Some(own) = own.filter(has) {
        return Some(Some(own));
    }
    let around = package.map(String::as_str).or(module);
    let imports = around.and_then(|scope| elab.def_pkg_imports.get(scope));
    let imports = imports.into_iter().flat_map(|imports| imports.iter());
    let imported = |is_named: bool| {
        let packages = imports.clone().filter(move |(_, item)| match item {
            Some(item) => is_named && item == name,
            None => !is_named,
        });
        let keys = packages.map(|(package, _)| format!("{package}::{name}"));
        let keys: Vec<String> = keys.filter(has).collect();
        let first = keys.first()?.clone();
        Some(keys.iter().all(|key| same(key, &first)).then_some(first))
    };
    // The top module has its own ones under their bare names, where others are too.
    let is_top = package.is_none() && scope.is_empty();
    let bare = Some(name.to_string()).filter(has);
    if !is_top {
        let found = imported(true).or_else(|| imported(false));
        let unit = || Some(format!("$unit::{name}")).filter(has).map(Some);
        if let Some(found) = found.or_else(unit) {
            return Some(found);
        }
    }
    let bare = bare?;
    let is_one = keys.of(name).all(|key| same(key, &bare));
    let is_constant = || elab.parameters.keys().any(|key| leaf(key) == name);
    match is_one {
        true => Some(Some(bare)),
        false if is_top => {
            // An imported one or one of the compilation unit is there again.
            let mut scoped = keys.of(name).filter(|key| key.contains("::"));
            let is_own = scoped.clone().all(|key| !same(key, &bare));
            let is_one = is_own || scoped.all(|key| same(key, &bare));
            Some(is_one.then_some(bare))
        }
        false if is_constant() => None,
        false => Some(None),
    }
}

/// §7.4.2: the sizes of the unpacked dimensions of the typedef `key`, with those of
/// the typedef that it names. None when one isn't known.
fn typedef_sizes(elab: &ElaboratedModule, key: &str) -> Option<Vec<i64>> {
    let bound = |e: &Expression| const_eval_i64_with_params(e, None);
    let dims = elab.typedef_unpacked_dims.get(key);
    let sizes = dims.into_iter().flatten().map(|d| match d {
        UnpackedDimension::Range { left, right, .. } => {
            let size = bound(left)?.abs_diff(bound(right)?).checked_add(1);
            i64::try_from(size?).ok()
        }
        UnpackedDimension::Expression { expr, .. } => bound(expr),
        _ => None,
    });
    sizes.collect()
}

/// §20.6.2: the bits of the typedef that `name` is where the class `class` is. None
/// when it is no typedef of the design, and Some(None) when that isn't known.
pub(crate) fn typedef_bits(
    elab: &ElaboratedModule,
    keys: &TypedefKeys,
    class: &str,
    name: &str,
) -> Option<Option<i64>> {
    let mut key = match typedef_key(elab, keys, class, name)? {
        Some(key) => key,
        None => return Some(None),
    };
    let Some(mut sizes) = typedef_sizes(elab, &key) else {
        return Some(None);
    };
    let elements = (sizes.iter()).try_fold(1i64, |n, size| n.checked_mul(*size));
    for _ in 0..64 {
        let Some(DataType::TypeReference {
            name, dimensions, ..
        }) = elab.typedef_types.get(&key)
        else {
            let width = elab.typedefs.get(&key).copied().map(i64::from);
            return Some(
                elements
                    .zip(width)
                    .and_then(|(n, width)| n.checked_mul(width)),
            );
        };
        let of = name.name.name.as_str();
        let scope = key.rfind(['.', ':']).map_or("", |at| &key[..=at]);
        let own = format!("{scope}{of}");
        key = match elab.typedefs.contains_key(&own) {
            _ if !dimensions.is_empty() || name.has_scope() => return Some(None),
            _ if of.contains('.') => of.to_string(),
            true if !scope.is_empty() => own,
            _ => match typedef_key(elab, keys, class, of) {
                Some(Some(key)) => key,
                _ => return Some(None),
            },
        };
        // Elaboration can have read another typedef of that name.
        match typedef_sizes(elab, &key) {
            Some(of_target) if sizes.ends_with(&of_target) => sizes = of_target,
            _ => return Some(None),
        }
    }
    Some(None)
}

/// The name with a scope whose bits `e` queries: `$bits(pk::t)`.
pub(crate) fn queried_in_scope(e: &Expression) -> Option<String> {
    let ExprKind::SystemCall(call) = &e.kind else {
        return None;
    };
    let ([operand], "$bits") = (&call.args[..], call.name.as_str()) else {
        return None;
    };
    match &type_operand(operand).kind {
        ExprKind::TypeLiteral(dt) => match &**dt {
            DataType::TypeReference {
                name, dimensions, ..
            } if name.scopes.len() == 1 && dimensions.is_empty() => {
                let scope = name.scopes[0].name.name.as_str();
                Some(format!("{scope}::{}", name.name.name))
            }
            _ => None,
        },
        _ => written_name(type_operand(operand)).filter(|name| name.contains("::")),
    }
}

/// Whether the design's table has the typedef that `name` is where the class
/// `class` is under the bare name, as a run reads it. Also when it is none.
pub(crate) fn typedef_is_bare(
    elab: &ElaboratedModule,
    keys: &TypedefKeys,
    class: &str,
    name: &str,
) -> bool {
    let Some(key) = typedef_key(elab, keys, class, name) else {
        return true;
    };
    key.is_some_and(|key| {
        let is_same = |a: Option<&DataType>, b: Option<&DataType>| {
            a.map(data_type_to_spec_fragment) == b.map(data_type_to_spec_fragment)
        };
        key == name
            || elab.typedefs.get(&key) == elab.typedefs.get(name)
                && typedef_sizes(elab, &key) == typedef_sizes(elab, name)
                && is_same(elab.typedef_types.get(&key), elab.typedef_types.get(name))
    })
}

/// Whether a cast, a query or a type written out in `e` names a type that
/// `is_other` accepts. Not the operand of a `$bits`.
pub(crate) fn names_type(e: &Expression, is_other: &dyn Fn(&str) -> bool) -> bool {
    let mut found = false;
    for_each_sub_expr(e, &mut |e| {
        found |= match &e.kind {
            ExprKind::TypeLiteral(dt) => type_names(dt, is_other),
            ExprKind::SystemCall(call)
                if is_named_cast(e) || is_query(e) && call.name != "$bits" =>
            {
                let operand = call
                    .args
                    .first()
                    .and_then(|e| written_name(type_operand(e)));
                operand.is_some_and(|name| is_other(&name))
            }
            _ => false,
        };
    });
    found
}

/// What to read of the constant with a key and a value.
type Read<'r> = &'r dyn Fn(&str, &Value) -> Option<Value>;

/// What `read` gives for the constant `name` that `around` sees: that of the generate
/// block, module instance, package or compilation unit around it, or an imported one.
/// Some(None) when it is no constant, and None when the value isn't known.
fn constant_around(
    elab: &ElaboratedModule,
    source: &Source<'_>,
    around: Around<'_>,
    name: &str,
    read: Read<'_>,
) -> Option<Option<Value>> {
    let constant = |key: &str| constant(elab, key, read);
    let imported = |scope: &str| {
        let seen = HashSet::default();
        Imports {
            elab,
            source,
            name,
            read,
            seen,
        }
        .imported(scope)
    };
    let of_unit = || constant(&format!("$unit::{name}")).or_else(|| constant(name));
    let mut found = Vec::new();
    if name.contains("::") {
        found.extend(constant(name));
    } else if let Some(package) = around.package {
        let own = constant(&format!("{package}::{name}"));
        found.extend(own.or_else(|| imported(package)).or_else(of_unit));
    } else if let Some(module) = around.module {
        // The generate blocks around a variable, then the module instance.
        let mut path = around.name;
        let (own, scope) = loop {
            path = path.rsplit_once('.').map_or("", |(outer, _)| outer);
            let scope = match path {
                "" => String::new(),
                path => format!("{path}."),
            };
            let own = constant(&format!("{scope}{name}"));
            if own.is_some() || path.is_empty() || source.keys(elab).instances.contains(path) {
                break (own, scope);
            }
        };
        found.extend(own.or_else(|| imported(module)));
        if around.in_block {
            // Which block has the class isn't known.
            let blocks = elab.parameters.iter().filter(|(key, _)| {
                let rest = key.strip_prefix(&scope).and_then(|k| k.strip_suffix(name));
                rest.is_some_and(|rest| rest.ends_with('.'))
                    && !source.keys(elab).in_instance(&scope, key)
            });
            found.extend(blocks.filter_map(|(key, _)| constant(key)));
        }
    } else {
        found.extend(of_unit());
    }
    match found.split_first() {
        Some((first, rest)) => {
            let first = first.clone().filter(|_| rest.iter().all(|v| v == first));
            first.map(Some)
        }
        // A bit of a constant, not an element of an array.
        None if name.ends_with(']') => {
            let array = leaf(name.rsplit_once('[')?.0);
            let mut constants = elab.parameters.keys();
            let of_array = |key: &String| key.rsplit_once('[').is_some_and(|k| leaf(k.0) == array);
            (!constants.any(of_array)).then_some(None)
        }
        // A genvar, or a name that a run would look for in other scopes.
        None if name.contains('.') => None,
        None if name.contains("::") => Some(None),
        None if around.in_block => None,
        None => {
            let mut constants = elab.parameters.keys();
            (!constants.any(|key| leaf(key) == name)).then_some(None)
        }
    }
}

/// The constant's own name in its key `key`.
fn leaf(key: &str) -> &str {
    key.rsplit(['.', ':']).next().unwrap_or(key)
}

/// What `read` gives for the constant with the key `key`, if there is one:
/// Some(None) when elaboration leaves its value for the start.
fn constant(elab: &ElaboratedModule, key: &str, read: Read<'_>) -> Option<Option<Value>> {
    if elab
        .deferred_param_exprs
        .iter()
        .any(|(name, _)| name == key)
    {
        return Some(None);
    }
    elab.parameters.get(key).map(|v| read(key, v))
}

/// §26.3, §26.6: the search for a constant in imported packages.
struct Imports<'a, 'r> {
    elab: &'a ElaboratedModule,
    source: &'r Source<'a>,
    name: &'r str,
    read: Read<'r>,
    /// The packages whose exports were read: packages can import each other.
    seen: HashSet<&'a str>,
}

impl<'a> Imports<'a, '_> {
    /// `constant` for a name that the module or package `scope` imports: an
    /// explicit import comes before the wildcard ones.
    fn imported(&mut self, scope: &str) -> Option<Option<Value>> {
        let imports = self.elab.def_pkg_imports.get(scope)?.iter();
        let imports = imports.map(|(package, item)| (package.as_str(), item.as_deref()));
        let (all, explicit) = imports.partition(|(_, item)| item.is_none());
        self.first_of(explicit).or_else(|| self.first_of(all))
    }

    /// `constant` for a name that `package` has or exports.
    fn member(&mut self, package: &'a str) -> Option<Option<Value>> {
        let key = format!("{package}::{}", self.name);
        if let Some(own) = constant(self.elab, &key, self.read) {
            return Some(own);
        }
        let exports = self.source.exports.get(package)?;
        if !self.seen.insert(package) {
            return None;
        }
        let (every, named): (Vec<_>, Vec<_>) = (exports.iter())
            .map(|e| (e.package.name.as_str(), e.item.as_ref().map(|n| &*n.name)))
            .partition(|(from, _)| *from == "*");
        self.first_of(named).or_else(|| {
            // `export *::*` has what the package imports.
            every.first().and_then(|_| self.imported(package))
        })
    }

    /// What the `packages` have that give the name, or all their names. None
    /// is known when they differ.
    fn first_of(&mut self, packages: Vec<(&'a str, Option<&'a str>)>) -> Option<Option<Value>> {
        let first = self.name.split(['.', '[']).next();
        let mut found = Vec::new();
        for (package, item) in packages {
            if item.is_none() || item == first {
                found.extend(self.member(package));
            }
        }
        let is_one = found.windows(2).all(|two| two[0] == two[1]);
        Some(found.pop()?.filter(|_| is_one))
    }
}

/// Put the constant that `value` has for a name in `e` in its place, see
/// `written_name`.
pub(crate) fn put_names(e: &mut Expression, value: &mut dyn FnMut(&str) -> Option<Value>) {
    for_each_sub_expr_mut(e, &mut |e| {
        if let ExprKind::TypeLiteral(dt) = &mut e.kind {
            each_range_mut(dt, &mut |left, right| {
                put_names(left, value);
                put_names(right, value);
            });
            put_names_in_args(dt, value);
        } else if let ExprKind::Specialization(d) = &mut e.kind {
            d.type_args_text = map_names(&d.type_args_text, &mut |name| {
                let v = value(name).filter(|v| !v.is_real && v.width <= 64)?;
                v.to_i64().map(|n| n.to_string())
            });
        } else if let Some(v) = name_with_indices(e, value).and_then(|name| value(&name)) {
            e.kind = literal(&v);
        } else if let ExprKind::SystemCall(call) = &mut e.kind
            && call.name == "$__xz_named_cast"
            && let Some(v) = plain_name(&call.args[0]).and_then(&mut *value)
        {
            // §6.24.1: `N'(x)` casts to a size, not to a type.
            call.name = "$__xz_size_cast".to_string();
            call.args[0].kind = literal(&v);
        }
    });
}

/// `put_names` in the class arguments of the type `dt`.
pub(crate) fn put_names_in_args(dt: &mut DataType, value: &mut dyn FnMut(&str) -> Option<Value>) {
    if let DataType::TypeReference {
        name, type_args, ..
    } = dt
    {
        let args = name.scopes.iter_mut().flat_map(|s| &mut s.type_args);
        args.chain(type_args).for_each(|arg| put_names(arg, value));
    }
}

/// The place in the source of the range with these bounds.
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

/// `e` as the constants are spelled: `N`, `package::N`, `CF.a` or `LIST[1]`. An
/// index without a known value is left out.
fn written_name(e: &Expression) -> Option<String> {
    match &e.kind {
        ExprKind::Ident(h) if h.root.is_none() => {
            let names: Vec<&str> = h.path.iter().map(|s| s.name.name.as_str()).collect();
            Some(names.join("."))
        }
        ExprKind::MemberAccess(m) => {
            let dot = if m.scoped { "::" } else { "." };
            Some(format!("{}{dot}{}", written_name(&m.expr)?, m.member.name))
        }
        ExprKind::Index { expr, index } => {
            let index = own_value(index).and_then(|v| v.to_i64());
            let index = index.map_or(String::new(), |i| i.to_string());
            Some(format!("{}[{index}]", written_name(expr)?))
        }
        _ => None,
    }
}

/// `written_name` with what `value` has for the names in the indices of `e`.
fn name_with_indices(
    e: &mut Expression,
    value: &mut dyn FnMut(&str) -> Option<Value>,
) -> Option<String> {
    let mut base = &mut *e;
    loop {
        base = match &mut base.kind {
            ExprKind::Index { expr, index } => {
                put_names(index, value);
                expr
            }
            ExprKind::MemberAccess(m) => &mut m.expr,
            _ => break,
        };
    }
    written_name(e)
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

/// The vector type that the class argument `arg` is.
fn vector_arg(arg: &Expression) -> Option<&DataType> {
    match &arg.kind {
        ExprKind::NamedArg(d) => vector_arg(d.expr.as_deref()?),
        ExprKind::TypeLiteral(dt) if matches!(**dt, DataType::IntegerVector { .. }) => Some(dt),
        _ => None,
    }
}

/// `vector_arg`, for changing it.
fn vector_arg_mut(arg: &mut Expression) -> Option<&mut DataType> {
    match &mut arg.kind {
        ExprKind::NamedArg(d) => vector_arg_mut(d.expr.as_deref_mut()?),
        ExprKind::TypeLiteral(dt) if matches!(**dt, DataType::IntegerVector { .. }) => Some(dt),
        _ => None,
    }
}

/// Whether the bound `e` has an element, a member or the dimensions of a constant.
fn reads_part(e: &Expression) -> bool {
    let mut found = false;
    for_each_sub_expr(e, &mut |e| {
        found |= match &e.kind {
            ExprKind::Ident(h) => h.path.len() > 1,
            ExprKind::Index { .. } | ExprKind::RangeSelect(_) | ExprKind::MemberAccess(_) => true,
            _ => is_query(e) || is_named_cast(e),
        };
    });
    found
}

/// Whether `e` is a cast to a type, or a size, with a name.
fn is_named_cast(e: &Expression) -> bool {
    matches!(&e.kind, ExprKind::SystemCall(call) if call.name == "$__xz_named_cast")
}

/// Whether elaboration left something in the bound `e` that only its source tells:
/// what a number that it put stands for, or the type of a cast.
fn needs_source(e: &Expression) -> bool {
    let mut found = selects_number(e);
    for_each_sub_expr(e, &mut |e| found |= is_order(e) || is_named_cast(e));
    found
}

/// §7.4.1, §11.5.1: the ranges that a bound selects from the value of a constant
/// or class parameter, whose bits it counts from 0.
#[derive(Default)]
pub(crate) struct SelectRanges {
    /// Whether the bits of each, by its name without the scope, or of a member of
    /// it, start at another number: None when that isn't known, or not the same in
    /// all scopes.
    offsets: HashMap<String, Option<bool>>,
    /// The dimensions of each constant array. The design doesn't have the type of
    /// an element.
    arrays: HashMap<String, usize>,
    /// §7.2: the class parameters and constants that aren't known to be, or to have
    /// elements that are, an integer or a string. A run doesn't read the assignment
    /// pattern of a struct as one.
    structs: HashSet<String>,
}

impl SelectRanges {
    /// Collect `offsets`, `arrays` and `structs` from the constants and typedefs of
    /// the design and of its classes. They are kept by the name without its scope,
    /// since a bound doesn't say which scope it is written in. So `merge` keeps what
    /// all scopes with a name have in common, and None where they differ.
    pub(crate) fn new(elab: &ElaboratedModule) -> Self {
        // Whether the range of each typedef counts from another number than 0. One
        // that names another typedef has the range of that one, which can come later
        // in the map. So each pass reads the result of the pass before it, until
        // nothing changes. Typedefs that name each other end at 64 passes.
        let mut types: HashMap<&str, Option<bool>> = HashMap::default();
        for _ in 0..64 {
            let mut next = HashMap::default();
            let design = elab.typedef_types.iter();
            for (name, dt) in design.map(|(key, dt)| (leaf(key), dt)) {
                merge(&mut next, name, has_offset(&types, dt));
            }
            for cd in elab.classes.values() {
                for (name, dt) in &cd.typedef_targets {
                    merge(&mut next, name, has_offset(&types, dt));
                }
                // Each specialization can bind another type to it.
                let params = cd.type_param_names.iter();
                params.for_each(|name| merge(&mut next, name, None));
            }
            let is_last = next == types;
            types = next;
            if is_last {
                break;
            }
        }
        // The constants with a type: those of the design, then those of the classes.
        let mut offsets = HashMap::default();
        for (key, dt) in &elab.param_decl_types {
            merge(&mut offsets, leaf(key), has_offset(&types, dt));
        }
        for cd in elab.classes.values() {
            let params = cd.param_order.iter();
            let params = params.filter_map(|p| Some((p, cd.property_types.get(p)?)));
            for (name, dt) in params.chain(&cd.param_types) {
                merge(&mut offsets, name, has_offset(&types, dt));
            }
        }
        // The constants without one, whose bits aren't known to count from 0.
        let keys = || elab.parameters.keys();
        let scoped: HashSet<&str> = keys()
            .filter(|k| k.contains("::"))
            .map(|k| leaf(k))
            .collect();
        for key in keys() {
            if elab.param_decl_types.contains_key(key) || elab.unpacked_decl_dims.contains_key(key)
            {
                continue;
            }
            let of = key.rsplit_once('.').map(|(of, _)| of);
            let is_part = key.ends_with(']')
                || of.is_some_and(|of| of.ends_with(']') || elab.parameters.contains_key(of));
            // An imported constant is here again without its package.
            let is_copy = leaf(key) == key && scoped.contains(key.as_str());
            if !is_part && !is_copy {
                merge(&mut offsets, leaf(key), None);
            }
        }
        let mut arrays = HashMap::default();
        for (key, dims) in &elab.unpacked_decl_dims {
            let count: &mut usize = arrays.entry(leaf(key).to_string()).or_insert(dims.len());
            *count = dims.len().min(*count);
        }
        let offsets = offsets.into_iter();
        let mut of_types: HashMap<&str, Vec<&DataType>> = HashMap::default();
        let of_classes = elab.classes.values().flat_map(|cd| &cd.typedef_targets);
        let design = elab.typedef_types.iter().map(|(key, dt)| (leaf(key), dt));
        for (name, dt) in design.chain(of_classes.map(|(name, dt)| (leaf(name), dt))) {
            of_types.entry(name).or_default().push(dt);
        }
        let constants = elab.classes.values().flat_map(|cd| &cd.param_types);
        let structs = constants.filter(|(_, dt)| !is_scalar(&of_types, dt, 0));
        Self {
            offsets: offsets.map(|(name, is)| (name.to_string(), is)).collect(),
            arrays,
            structs: structs.map(|(name, _)| name.clone()).collect(),
        }
    }

    /// Whether `e` selects only bits that count from 0, and elements.
    pub(crate) fn are_known(&self, e: &Expression) -> bool {
        self.all_selects(e, &|is_offset| is_offset == Some(false))
    }

    /// Whether `e` has the value of one of `structs`, or a part of it.
    pub(crate) fn reads_struct(&self, e: &Expression) -> bool {
        let mut found = false;
        let mut values = e.clone();
        for_each_sub_expr_mut(&mut values, &mut |e| match &mut e.kind {
            ExprKind::SystemCall(call) if call.name == "$bits" => call.args.clear(),
            ExprKind::Ident(h) => found |= self.structs.contains(&h.path[0].name.name),
            _ => {}
        });
        found
    }

    /// Whether `e` selects bits that don't count from 0.
    pub(crate) fn have_offset(&self, e: &Expression) -> bool {
        !self.all_selects(e, &|is_offset| is_offset != Some(true))
    }

    /// Whether `is_good` accepts the offset of what each select in `e` is from.
    fn all_selects(&self, e: &Expression, is_good: &dyn Fn(Option<bool>) -> bool) -> bool {
        let mut is_all = true;
        for_each_sub_expr(e, &mut |e| is_all &= self.is_select(e, is_good));
        is_all
    }

    /// `are_known` for the select `e` alone.
    fn is_known(&self, e: &Expression) -> bool {
        self.is_select(e, &|is_offset| is_offset == Some(false))
    }

    /// Whether `is_good` accepts the offset of what `e` selects from, if it does.
    fn is_select(&self, e: &Expression, is_good: &dyn Fn(Option<bool>) -> bool) -> bool {
        match &e.kind {
            ExprKind::Ident(h) => h.path.iter().enumerate().all(|(at, part)| {
                let count = part.selects.len();
                let name = h.path[0].name.name.as_str();
                count == 0 || is_good(self.is_offset(name, at > 0, count - 1, true))
            }),
            ExprKind::Index { expr, .. } => is_good(self.is_base_offset(expr, true)),
            ExprKind::RangeSelect(d) => is_good(self.is_base_offset(&d.expr, false)),
            _ => true,
        }
    }

    /// `is_offset` for what a select of an index, or of a range, is from.
    fn is_base_offset(&self, base: &Expression, is_index: bool) -> Option<bool> {
        let base = type_operand(base);
        // See `selects_number` and `put_vector`.
        if let ExprKind::Number(_) = &base.kind {
            return Some(false);
        }
        let name = written_name(base)?;
        let name = name.rsplit("::").next()?;
        let (constant, member) = name.split_once('.').unwrap_or((name, ""));
        let (constant, indices) = constant.split_once('[').unwrap_or((constant, ""));
        let depth = indices.matches(']').count();
        self.is_offset(constant, !member.is_empty(), depth, is_index)
    }

    /// Whether what a select reads after `depth` indices of the constant `name`,
    /// or in a member of it, counts from another number than 0.
    fn is_offset(&self, name: &str, in_member: bool, depth: usize, is_index: bool) -> Option<bool> {
        let of_name = self.offsets.get(name).copied();
        match self.arrays.get(name) {
            Some(count) => {
                let is_element = !in_member && is_index && depth < *count;
                (is_element && matches!(of_name, None | Some(Some(false)))).then_some(false)
            }
            None if depth > 0 => of_name.flatten().filter(|is_offset| *is_offset),
            None => of_name.flatten(),
        }
    }
}

/// Whether `dt` is an integer or a string, with the typedefs `types`.
fn is_scalar(types: &HashMap<&str, Vec<&DataType>>, dt: &DataType, depth: usize) -> bool {
    match dt {
        DataType::Struct(_) => false,
        DataType::TypeReference { name, .. } => {
            let of_name = types.get(leaf(&name.name.name));
            depth < 64
                && of_name.is_some_and(|of| of.iter().all(|dt| is_scalar(types, dt, depth + 1)))
        }
        _ => true,
    }
}

/// Add what one declaration of `name` tells to `found`.
fn merge<'a>(found: &mut HashMap<&'a str, Option<bool>>, name: &'a str, is_offset: Option<bool>) {
    let of_name = found.entry(name).or_insert(is_offset);
    if *of_name != is_offset {
        *of_name = None;
    }
}

/// Whether the bits of `dt` or of a member of it count from another number than 0,
/// with what `types` has for the typedefs. None when that isn't known.
fn has_offset(types: &HashMap<&str, Option<bool>>, dt: &DataType) -> Option<bool> {
    match dt {
        // It has the type of its value.
        DataType::Implicit { dimensions, .. } if dimensions.is_empty() => None,
        DataType::IntegerVector { dimensions, .. } | DataType::Implicit { dimensions, .. } => {
            match &dimensions[..] {
                [] => Some(false),
                [PackedDimension::Range { right, .. }] => {
                    const_eval_i64_with_params(right, None).map(|right| right != 0)
                }
                [_] => None,
                _ => Some(true),
            }
        }
        DataType::Enum(et) if !et.dimensions.is_empty() => Some(true),
        DataType::Enum(et) => match &et.base_type {
            Some(base) => has_offset(types, base),
            None => Some(false),
        },
        DataType::Struct(su) if !su.dimensions.is_empty() => Some(true),
        DataType::Struct(su) => {
            let mut members = su.members.iter().map(|m| has_offset(types, &m.data_type));
            members.try_fold(false, |any, is_offset| Some(any | is_offset?))
        }
        DataType::TypeReference {
            name, dimensions, ..
        } => match dimensions.is_empty() {
            true => types.get(leaf(&name.name.name)).copied().flatten(),
            false => Some(true),
        },
        DataType::IntegerAtom { .. } => Some(false),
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
