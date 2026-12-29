//! §20.6.2, §8.25: `$bits` of a class type parameter in the ranges a class
//! declares. The range was folded once, for the class's default type or as
//! one bit, whatever type a specialization bound.

fn t_lines(src: &str) -> Vec<String> {
    let sim = xezim::simulate(src, 100).expect("simulate");
    sim.output
        .iter()
        .map(|o| o.message.clone())
        .filter(|l| l.starts_with("T|"))
        .collect()
}

/// `src` with its functions `f` returning x: an object with the outer argument
/// `f()` then has no known value for that parameter.
fn with_unknown_f(src: &str) -> String {
    let results = ["9", "12", "W"].map(|v| format!("int f(); return {v};"));
    let unknown = (results.iter()).fold(src.to_string(), |src, f| {
        src.replace(f.as_str(), "integer f(); return 'x;")
    });
    assert_ne!(unknown, src);
    unknown
}

/// §20.6.2, §8.25: a method local, formal or return type sized by `$bits` of a
/// type parameter has the width of the type each specialization binds, in
/// static, plain and displaying methods; `$bits(T)` also bounds bit- and
/// part-selects of a formal (§11.5.1).
#[test]
fn class_type_param_bits_locals() {
    let expected = [
        "T|321704 1286506 60402",
        "T|16 24924916 23a",
        "T|w 76543210 32",
        "T|7654",
        "T|w 123456789abcdef0fedcba9876543210 128",
        "T|123456789abcdef0",
        "T|w 10 6",
        "T|2",
        "T|8024 32096 12015",
        "T|321704 1286506 60402",
        "T|16 24924916 23a",
        "T|w 76543210 32",
        "T|7654",
        "T|w 123456789abcdef0fedcba9876543210 128",
        "T|123456789abcdef0",
        "T|w 10 6",
        "T|2",
        "T|8024 32096 12015",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_locals.sv")),
        expected
    );
}

/// §8.25, §7.4.1, §8.9: properties, class typedefs, collection elements and
/// static properties sized by `$bits` of a type parameter, with several
/// specializations alive at once.
#[test]
fn class_type_param_bits_properties() {
    let expected = [
        "T|f5 15 def5 def5 1ffff 1ffff",
        "T|f5 f5 f5 05f5 de06",
        "T|8 16 16 17 16",
        "T|9abcdef5 0def5 123456789abcdef5 123456789abcdef5 1ffffffffffffffff 1ffffffffffffffff",
        "T|9abcdef5 9abcdef5 9abcdef5 000000059abcdef5 1234567800000006",
        "T|32 64 64 65 64",
        "T|15 5 2f5 2f5 7ff 7ff",
        "T|15 15 15 0b5 2e6",
        "T|5 10 10 11 10",
        "T|1abcdef5 0def5 123456789abcdef5 123456789abcdef5 1ffffffffffffffff 1ffffffffffffffff",
        "T|9abcdef5 9abcdef5 9abcdef5 ffffffffffffffff 0000000000000009",
        "T|32 64 64 65 64",
        "T|f5 15 def5 def5 1ffff 1ffff",
        "T|f5 f5 f5 05f5 de06",
        "T|8 16 16 17 16",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_properties.sv")),
        expected
    );
}

/// §8.25, §8.13: the parameter bound through `extends` or by an enclosing
/// parameterized class. Objects built inside one shared the method bodies
/// compiled for the first of them.
#[test]
fn class_type_param_bits_derived_and_nested() {
    let expected = [
        "T|ff ffff ffffffff fff",
        "T|ff ffff 7",
        "T|ff ffff 7",
        "T|00000000000000e1 0000000000009ce1 00000000d0369ce1 0000000000000ce1",
        "T|00000000000000e1 0000000000009ce1 00000000d0369ce1 0000000000000ce1",
        "T|00000000000000e1 0000000000009ce1 0000000000000001",
        "T|00000000000000e1 0000000000009ce1 0000000000000001",
        "T|4806 9606 1806",
        "T|ffffffff ff ffff 1ff",
        "T|00000000d0369ce1 00000000000000e1 0000000000009ce1 00000000000000e1",
        "T|19206 6402 9606 5406 3202",
        "T|def6 9abcdef6 ef5",
        "T|9abcdef5 123456789abcdef5",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_derived_and_nested.sv")),
        expected
    );
}

/// §13.4.1, §13.5: `return e;` is evaluated in the width and takes the sign of
/// a class-sized return type; a task that suspends keeps its formals' widths.
#[test]
fn class_type_param_bits_return_and_formals() {
    let expected = [
        "T|000000000000fffffffc",
        "T|fffffffffffffffffffc",
        "T|fffffffffffffffffffc",
        "T|fffffffffffffffffffc",
        "T|fffffffffffffffffffc",
        "T|fffffffffffffffffffc",
        "T|000000008f 0000008f8f",
        "T|003456788f 8f3456788f",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_return_and_formals.sv")),
        expected
    );
}

/// §6.20, §8.25: class constants and header parameters computed from `$bits(T)`,
/// own and inherited.
#[test]
fn class_type_param_bits_class_constants() {
    let expected = [
        "T|1808 6632 1808 3416 6605",
        "T|808 3232 808 1616",
        "T|809 1617",
        "T|1f",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_class_constants.sv")),
        expected
    );
}

/// §6.20.3: a type parameter whose default names another parameter of the class
/// (`type T = logic [W-1:0]`, `type U = T`).
#[test]
fn class_type_param_bits_dependent_default() {
    let expected = [
        "T|44 44 44 44 300 44 | 8 8 8",
        "T|44 44 44 44 300 44 | 6 6 6",
        "T|300 300 300 300 300 300 | 32 32 32",
        "T|-4 -4 -4 -4 44 -4 | 4 4 4",
        "T|44 44 44 44 300 44 | 6 6 6",
        "T|4 4 4 4 44 4 | 3 3 3",
        "T|45 45 301 -3 45 5",
        "T|46 46 302 -2 46 6",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_dependent_default.sv")),
        expected
    );
}

/// §6.18, §20.6.2: the default type is a typedef of a module below the top, which
/// `$bits(T)` in an expression read as 32 bits.
#[test]
fn class_type_param_bits_module_types() {
    let expected = [
        "T|81612 161608 161612",
        "T|81612 161608 161612",
        "T|16 8 8 ff",
        "T|17",
        "T|32 16 16 ffff",
        "T|04e8",
        "T|32 16 16 ffff",
        "T|04e8",
        "T|fff",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_module_types.sv")),
        expected
    );
}

/// §8.13, §8.25: `$bits` of an inherited class typedef in the ranges of a derived
/// class, whose name sorts before or after its base's.
#[test]
fn class_type_param_bits_inherited_typedefs() {
    let expected = [
        "T|9abcdef0 2f0 9abcdef0 def0 9abcdef0",
        "T|9abcdef0 09abcdef0 09abcdef0 32 32 32",
        "T|2f0 6f0 1ef0 10 10 10",
        "T|6543210f 37 210f 21",
        "T|9abcdef0 32 10f 10",
        "T|1ef0 14 29",
        "T|09abcdef0 1ef0",
        "T|9abcdef0 09abcdef0 09abcdef0 32 32 32",
        "T|2f0 6f0 1ef0 10 10 10",
        "T|6543210f 37 210f 21",
        "T|9abcdef0 32 10f 10",
        "T|1ef0 14 29",
        "T|09abcdef0 1ef0",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_inherited_typedefs.sv")),
        expected
    );
}

/// §6.20.4, §18.5: a constraint reads the class constants of the object's own
/// specialization, as does a method of a class that extends one.
#[test]
fn class_type_param_bits_constants_in_constraints() {
    let expected = [
        "T|1 1 8 6 5",
        "T|1 1 10 10 5",
        "T|1 1 43 22 32",
        "T|1 1 11 6 8",
        "T|1 2",
        "T|1 2",
        "T|lv 14",
        "T|1 1 23 14 16 14",
        "T|1 23 14 12 18",
        "T|5 22 16 14",
        "T|1 1 8 6 5",
        "T|1 1 10 10 5",
        "T|1 1 43 22 32",
        "T|1 1 11 6 8",
        "T|1 2",
        "T|1 2",
        "T|lv 14",
        "T|1 1 23 14 16 14",
        "T|1 23 14 12 18",
        "T|5 22 16 14",
    ];
    assert_eq!(
        t_lines(include_str!(
            "class_type_param_bits_constants_in_constraints.sv"
        )),
        expected
    );
}

/// §8.23, §8.25, §26.3: a type argument named in a package or class scope.
#[test]
fn class_type_param_bits_scoped_type_arguments() {
    let expected = [
        "T|5 5 10 10",
        "T|13 13 26 26",
        "T|16 16 32 32",
        "T|13 13 26 1313",
        "T|16 32 5 10",
        "T|9 9 18 18",
        "T|64 64 128 128",
        "T|13 13 5 10 16 16",
        "T|13 13 26",
    ];
    assert_eq!(
        t_lines(include_str!(
            "class_type_param_bits_scoped_type_arguments.sv"
        )),
        expected
    );
}

/// §18.5, §20.6.2: `$bits` of a class type or of a type written out, in a
/// constraint and in a method, own and inherited, with a type argument scoped
/// in another specialization (`q #(int)::w_t`).
#[test]
fn class_type_param_bits_type_queries_in_expressions() {
    let expected = [
        "T|x 1 32 35 64 34",
        "T|y 1 5 8 10 7",
        "T|e 1 16 19 32 18",
        "T|z 1 8 11 16 10",
        "T|64 35 65, 10 8 11, 32 19 33, 16 11 17, 3219",
        "T|q0 64 64",
        "T|q1 64 64",
        "T|q3 7 7",
    ];
    assert_eq!(
        t_lines(include_str!(
            "class_type_param_bits_type_queries_in_expressions.sv"
        )),
        expected
    );
}

/// §6.18, §8.23, §8.25: two classes and the module each declare a type of one
/// name; `$bits` reads the one in scope, also through a type argument.
#[test]
fn class_type_param_bits_same_named_typedefs() {
    let expected = [
        "T|64 65 64064096 64064 64",
        "T|10 11 10010015 10010 10",
        "T|33 34 33033065 33033 33",
        "T|6 7 6006011 6006 6",
        "T|6 6",
        "T|64 64 64",
        "T|33 33 33",
        "T|6 6 6",
        "T|3 3 3",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_same_named_typedefs.sv")),
        expected
    );
}

/// §7.2.1, §8.25: a packed struct of the class with members of a type parameter
/// and of a class typedef that one sizes.
#[test]
fn class_type_param_bits_struct_members() {
    let expected = [
        "T|96 96 6 6 65 65",
        "T|15 15 8 8 11 11",
        "T|960665 150811",
        "T|64 10",
        "T|960665 150811",
        "T|96 6 65",
        "T|96 6 65",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_struct_members.sv")),
        expected
    );
}

/// §18.3, §18.5: a random property and its constraint sized by `$bits(T)`.
#[test]
fn class_type_param_bits_constraints() {
    let expected = ["T|10 10 10 16 5", "T|10 10 10 16 5", "T|10 10 10 16 5"];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_constraints.sv")),
        expected
    );
}

/// §13.5, §11.8.1: an `inout` formal sized by a class parameter has its own
/// width in the method, not the actual's, and only its bits are copied back:
/// tasks and functions, object and static calls, interpreted and compiled.
#[test]
fn class_type_param_bits_inout_formals() {
    let expected = [
        "T|a0 0004 0004 0004 000f 0004 0004 0004 000a 5 5 5",
        "T|b0 0004 0004 0004 000f 0004 0004 0004 0002 5 5 5",
        "T|c0 0004 0004 0104 0007 0104 0104 0104 000a -3 5 5",
        "T|static0 0004 0004 0004 0004 0004 0004 5 5",
        "T|a1 0004 0004 0004 000f 0004 0004 0004 000a 5 5 5",
        "T|b1 0004 0004 0004 000f 0004 0004 0004 0002 5 5 5",
        "T|c1 0004 0104 0204 0007 0204 0204 0204 020a -3 261 261",
        "T|static1 0004 0004 0004 0004 0004 0004 5 5",
        "T|st2 0004 0204 0304 000f 0304 0304 0304 040a 5 517 517",
        "T|wide 0002fffffff1",
        "T|wide 0002fffffff1",
        "T|calls 0 00063a82",
        "T|calls 17 0005fbab",
        "T|calls 34 000a411c",
        "T|calls 51 0009106d",
        "T|calls 68 000ea4d6",
        "T|calls 85 000ac39f",
        "T|calls 102 000d0738",
        "T|calls 119 000ea919",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_inout_formals.sv")),
        expected
    );
}

/// §8.7, §8.25: objects built two to four deep by property initializers and by
/// constructors, whose arguments the parameters of the object building them
/// give (`In #(U)`, `In #(logic [K-1:0], $bits(U))`).
#[test]
fn class_type_param_bits_builder_chains() {
    let expected = [
        "T|1 ff 3f ff ff ff ff a,b 8|ff ff ff ff ff ff d 8|ffff ff ffff ffff ffff ffff d 16|3f 7f 3f 3f 3f 3f d 6|ff ff ff ff ff ff d 8",
        "T|2 ff 1f ff ff ff ff a,b 8|ff ff ff ff ff ff d 8|ffff ff ffff ffff ffff ffff d 16|1f 3f 1f 1f 1f 1f d 5|ff ff ff ff ff ff d 8",
        "T|3 ffff 7f ffff ffff ffff ffff a,b 16|ffff ff ffff ffff ffff ffff d 16|ffffffff ff ffffffff ffffffff ffffffff ffffffff d 32|7f ff 7f 7f 7f 7f d 7|ffff ff ffff ffff ffff ffff d 16",
        "T|4 ffff 1f ffff ffff ffff ffff a,b 16|ffff ff ffff ffff ffff ffff d 16|ffffffff ff ffffffff ffffffff ffffffff ffffffff d 32|1f 3f 1f 1f 1f 1f d 5|ffff ff ffff ffff ffff ffff d 16",
        "T|5 3f 7 3f 3f 3f 3f a,b 6|3f ff 3f 3f 3f 3f d 6|fff ff fff fff fff fff d 12|7 f 7 7 7 7 d 3|3f ff 3f 3f 3f 3f d 6",
        "T|6 3f 1f 3f 3f 3f 3f a,b 6|3f ff 3f 3f 3f 3f d 6|fff ff fff fff fff fff d 12|1f 3f 1f 1f 1f 1f d 5|3f ff 3f 3f 3f 3f d 6",
        "T|7 7 1ff 7 7 7 7 a,b 3|7 ff 7 7 7 7 d 3|3f ff 3f 3f 3f 3f d 6|1ff 3ff 1ff 1ff 1ff 1ff d 9|7 ff 7 7 7 7 d 3",
        "T|8 7 1f 7 7 7 7 a,b 3|7 ff 7 7 7 7 d 3|3f ff 3f 3f 3f 3f d 6|1f 3f 1f 1f 1f 1f d 5|7 ff 7 7 7 7 d 3",
        "T|9 3f 3ff 3f 3f 3f 3f a,b 6|3f ff 3f 3f 3f 3f d 6|fff ff fff fff fff fff d 12|3ff 7ff 3ff 3ff 3ff 3ff d 10|3f ff 3f 3f 3f 3f d 6",
        "T|10 3f 1f 3f 3f 3f 3f a,b 6|3f ff 3f 3f 3f 3f d 6|fff ff fff fff fff fff d 12|1f 3f 1f 1f 1f 1f d 5|3f ff 3f 3f 3f 3f d 6",
        "T|11 1ff 7 1ff 1ff 1ff 1ff a,b 9|1ff ff 1ff 1ff 1ff 1ff d 9|3ffff ff 3ffff 3ffff 3ffff 3ffff d 18|7 f 7 7 7 7 d 3|1ff ff 1ff 1ff 1ff 1ff d 9",
        "T|12 1ff 1f 1ff 1ff 1ff 1ff a,b 9|1ff ff 1ff 1ff 1ff 1ff d 9|3ffff ff 3ffff 3ffff 3ffff 3ffff d 18|1f 3f 1f 1f 1f 1f d 5|1ff ff 1ff 1ff 1ff 1ff d 9",
        "T|13 1f 7f 1f 1f 1f 1f a,b 5|1f ff 1f 1f 1f 1f d 5|3ff ff 3ff 3ff 3ff 3ff d 10|7f ff 7f 7f 7f 7f d 7|1f ff 1f 1f 1f 1f d 5",
        "T|14 1f 7f 1f 1f 1f 1f a,b 5|1f ff 1f 1f 1f 1f d 5|3ff ff 3ff 3ff 3ff 3ff d 10|7f ff 7f 7f 7f 7f d 7|1f ff 1f 1f 1f 1f d 5",
        "T|15 ffff ff ffff ffff ffff ffff d 16 | 7f 3fff 7f 7f 7f 7f d 7 | 1608 714 0000",
        "T|16 ffffffff ffff ffffffff ffffffff ffffffff ffffffff d 32 | ff 7fffff ff ff ff ff d 8 | 3216 823 0000",
        "T|17 fff 3f fff fff fff fff d 12 | f 1ff f f f f d 4 | 1206 409 0000",
        "T|18 3f 7 3f 3f 3f 3f d 6 | 3ff fff 3ff 3ff 3ff 3ff d 10 | 603 1012 0000",
        "T|19 fff 3f fff fff fff fff d 12 | 7ff ffff 7ff 7ff 7ff 7ff d 11 | 1206 1116 0000",
        "T|val -5 123456789abcdef01122 7fff",
        "T|val -5 f0000000000000000001 1f",
        "T|val -5 123456789abcdef01122 ffffffff",
        "T|val -5 f0000000000000000001 1f",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_builder_chains.sv")),
        expected
    );
}

/// §8.13, §8.25: arguments of an `extends` clause that query the width of a
/// type parameter (`extends In #(logic [$bits(U)+K-1:0], $bits(U))`).
#[test]
fn class_type_param_bits_extends_arguments() {
    let expected = [
        "T|a 1f 1fffffffff 37 3705 | 7 7ff 11 1103",
        "T|b 1f 1fffffffffffffffff 69 6905 | f fffff 20 2004",
        "T|c f fffff 20 2004 | 1f 1fffffffff 37 3705",
        "T|d 7f 7ffff 19 1907 | 3ff fffffff 28 2810",
        "T|e ffff ffff 16 1616 | ff ff 8 808",
        "T|f ffffffff ffff 16 1632 | ffff ff 8 816",
        "T|h0 7 3f 6 603 | f 3ff 10 1004 | f 3ff 10 1004",
        "T|h1 7 7 3 303 | 3f 7 3 306 | f ffff 16 1604",
        "T|h2 3f 3fff 14 1406 | 7f 7fffff 23 2307 | 7f 7ffff 19 1907",
        "T|h3 ff ff 8 808 | ffff ff 8 816 | 1ff 1fffffffff 37 3709",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_extends_arguments.sv")),
        expected
    );
}

/// §8.9, §8.25: an object that a static method builds into a static property, or
/// any method into its return variable, has the arguments of that declaration:
/// a `string` formal of a type parameter keeps its text.
#[test]
fn class_type_param_bits_static_builds() {
    let expected = [
        "T|int 5 9",
        "T|byte 6 7",
        "T|mine 1 2",
        "T|one 3 4 0",
        "T|queue 3 4 0",
        "T|array 3 4 0",
        "T|alias 3 4 0",
        "T|plain 3 4 0",
        "T|make 3 4 0",
        "T|smake 3 4 0",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_static_builds.sv")),
        expected
    );
}

/// §13.5, §11.6.1, §11.8.2: an actual is evaluated at the width of a formal
/// declared with a type parameter or a class typedef of one, in every kind of
/// call; a type without a width (string, real, handle) leaves it as it is.
#[test]
fn class_type_param_bits_actuals() {
    let expected = [
        "T|new 260 2500 260 -240 260",
        "T|f 260 2500 452 -240",
        "T|op 4000 130 -251 -250 260",
        "T|op -140 406 4 0",
        "T|g 260260260 260452240",
        "T|m 260 260 260 2500",
        "T|s 260 2500 452",
        "T|own 260260260 260260260 260520260",
        "T|v 520 260",
        "T|now 260",
        "T|later 452",
        "T|set 260 452 4294967045",
        "T|io 265 2499 263",
        "T|queue 260 1",
        "T|user 260260521216",
        "T|user 260260009216",
        "T|str a long one a long one!",
        "T|real 2.50 4.00 1.25",
        "T|obj 1",
        "T|vif 4",
        "T|f 299 12250 474 -201",
        "T|op 4000 149 -251 -250 299",
        "T|op -140 406 43 0",
        "T|g 299299260 299474201",
        "T|m 260 260 299 12250",
        "T|s 299 12250 474",
        "T|own 299299299 299299299 299598299",
        "T|v 598 299",
        "T|now 299",
        "T|later 474",
        "T|set 299 474 4294967045",
        "T|io 304 12249 302",
        "T|queue 299 1",
        "T|user 299299599316",
        "T|user 299299087316",
        "T|str a long one a long one!",
        "T|real 2.50 43.00 1.25",
        "T|obj 1",
        "T|vif 4",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_actuals.sv")),
        expected
    );
}

/// §13.5, §11.6.1, §6.18: an actual is evaluated at the width of a formal
/// declared with a typedef, which each class resolves in its own scope; the
/// width does not reach the operands of a comparison.
#[test]
fn class_type_param_bits_typedef_actuals() {
    let expected = [
        "T|m 260 1004 260452 -240 1004",
        "T|b 6500 300 260 260",
        "T|v 260 520 260260",
        "T|same 260 4",
        "T|t 260004",
        "T|d -239740",
        "T|set 260 2500",
        "T|use 4260261006760",
        "T|free 260196 260",
        "T|part 0",
        "T|m 299 1043 299986 -201 1043",
        "T|b 55250 300 299 299",
        "T|v 299 598 299299",
        "T|same 299 11",
        "T|t 299043",
        "T|d -200701",
        "T|set 299 12250",
        "T|use 43299300055549",
        "T|free 299218 299",
        "T|part 0",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_typedef_actuals.sv")),
        expected
    );
}

/// §8.13, §8.25: classes without parameters that extend different
/// specializations of one base don't share what its methods are compiled to.
#[test]
fn class_type_param_bits_fixed_bases() {
    let expected = [
        "T|e f 270 271 1350 27118200270",
        "T|e v 18200 32323312 18219200 1817829",
        "T|e c 270271 270270",
        "T|e t 270 18200 270 270",
        "T|f f 14 15 70 1500024014",
        "T|f v 24 8080903 25024 4",
        "T|f c 14015 14014",
        "T|f t 14 24 14 14",
        "T|g f -242 -212 -1209 -21200232242",
        "T|g v -232 9091009 -230720 280290",
        "T|g c -242241 -242242",
        "T|g t -242 -232 -242 -242",
        "T|h f -242 -212 -1209 -21200232242",
        "T|h v -232 9091009 -230720 280290",
        "T|h c -242241 -242242",
        "T|h t -242 -232 -242 -242",
        "T|i f 14 15 70 1500024014",
        "T|i v 24 8080904 25024 8013",
        "T|i c 14015 14014",
        "T|i t 14 24 14 14",
        "T|j f 270 271 1350 27100792270",
        "T|j v 792 10101112 793792 1817829",
        "T|j c 270271 270270",
        "T|j t 270 792 270 270",
        "T|k f 270 271 1350 27118200270",
        "T|k v 18200 16161705 18219200 24030",
        "T|k c 270271 270270",
        "T|k t 270 18200 270 270",
        "T|l f 6 7 30 700000006",
        "T|l v 0 3030405 1000 24030",
        "T|l c 6007 6006",
        "T|l t 6 0 6 6",
        "T|n f 270 271 1350 27118200270",
        "T|n v 18200 32323333 18219200 18218234",
        "T|n c 270271 270270",
        "T|n t 270 18200 270 270",
        "T|o f 270 271 1350 27100280270",
        "T|o v 280 9091010 281280 792803",
        "T|o c 270271 270270",
        "T|o t 270 280 270 270",
        "T|me f 270 271 1350 27118200270",
        "T|me v 18200 32323312 18219200 1817829",
        "T|me c 270271 270270",
        "T|me t 270 18200 270 270",
        "T|mf f 14 15 70 1500024014",
        "T|mf v 24 8080903 25024 4",
        "T|mf c 14015 14014",
        "T|mf t 14 24 14 14",
        "T|base -212 -242 270",
        "T|mid 2732 2709",
        "T|static 270 14 -242 270",
        "T|value 1212 505 808 1816 24 24",
        "T|any a text longer than eight 1.25 7 18200",
        "T|id another text 130.50 7 18200",
        "T|new 270 14 -242 -242 270 270",
        "T|e f 388 389 1940 38937107388",
        "T|e v 37107 32323312 37145107 243256",
        "T|e c 388389 388388",
        "T|e t 388 37107 388 388",
        "T|f f 132 133 660 13300243132",
        "T|f v 243 8080903 244243 3007",
        "T|f c 132133 132132",
        "T|f t 132 243 132 132",
        "T|g f -124 -370 -619 -36999757124",
        "T|g v 243 9091009 244243 243253",
        "T|g c -124123 -124124",
        "T|g t -124 243 -124 -124",
        "T|h f -124 -370 -619 -36999757124",
        "T|h v 243 9091009 244243 243253",
        "T|h c -124123 -124124",
        "T|h t -124 243 -124 -124",
        "T|i f 132 133 660 13300243132",
        "T|i v 243 8080904 244243 3008",
        "T|i c 132133 132132",
        "T|i t 132 243 132 132",
        "T|j f 388 389 1940 38900243388",
        "T|j v 243 10101112 244243 243256",
        "T|j c 388389 388388",
        "T|j t 388 243 388 388",
        "T|k f 388 389 1940 38871571388",
        "T|k v -28429 16161705 -28390893 19025",
        "T|k c 388389 388388",
        "T|k t 388 -28429 388 388",
        "T|l f 4 5 20 500003004",
        "T|l v 3 3030405 4003 19025",
        "T|l c 4005 4004",
        "T|l t 4 3 4 4",
        "T|n f 388 389 1940 38937107388",
        "T|n v 37107 32323333 37145107 37144141",
        "T|n c 388389 388388",
        "T|n t 388 37107 388 388",
        "T|o f 388 389 1940 38900243388",
        "T|o v 243 9091010 244243 243254",
        "T|o c 388389 388388",
        "T|o t 388 243 388 388",
        "T|me f 388 389 1940 38937107388",
        "T|me v 37107 32323312 37145107 243256",
        "T|me c 388389 388388",
        "T|me t 388 37107 388 388",
        "T|mf f 132 133 660 13300243132",
        "T|mf v 243 8080903 244243 3007",
        "T|mf c 132133 132132",
        "T|mf t 132 243 132 132",
        "T|base -370 -124 388",
        "T|mid 3912 3889",
        "T|static 388 132 -124 388",
        "T|value 1212 505 808 243 19 243",
        "T|any a text longer than eight 1.25 7 -28429",
        "T|id another text 171.50 7 -28429",
        "T|new 388 132 -124 -124 388 388",
        "T|e f 264 265 1320 26513703264",
        "T|e v 13703 32323312 13717703 1416428",
        "T|e c 264265 264264",
        "T|e t 264 13703 264 264",
        "T|f f 8 9 40 900135008",
        "T|f v 135 8080903 136135 7003",
        "T|f c 8009 8008",
        "T|f t 8 135 8 8",
        "T|g f -248 -230 -1239 -23000121248",
        "T|g v -121 9091009 -119609 391401",
        "T|g c -248247 -248248",
        "T|g t -248 -121 -248 -248",
        "T|h f -248 -230 -1239 -23000121248",
        "T|h v -121 9091009 -119609 391401",
        "T|h c -248247 -248248",
        "T|h t -248 -121 -248 -248",
        "T|i f 8 9 40 900135008",
        "T|i v 135 8080904 136135 7012",
        "T|i c 8009 8008",
        "T|i t 8 135 8 8",
        "T|j f 264 265 1320 26500391264",
        "T|j v 391 10101112 392391 1416428",
        "T|j c 264265 264264",
        "T|j t 264 391 264 264",
        "T|k f 264 265 1320 26513703264",
        "T|k v 13703 16161705 13717703 7013",
        "T|k c 264265 264264",
        "T|k t 264 13703 264 264",
        "T|l f 0 1 0 100007000",
        "T|l v 7 3030405 7 7013",
        "T|l c 1 0",
        "T|l t 0 7 0 0",
        "T|n f 264 265 1320 26513703264",
        "T|n v 13703 32323333 13717703 13716737",
        "T|n c 264265 264264",
        "T|n t 264 13703 264 264",
        "T|o f 264 265 1320 26500391264",
        "T|o v 391 9091010 392391 391402",
        "T|o c 264265 264264",
        "T|o t 264 391 264 264",
        "T|me f 264 265 1320 26513703264",
        "T|me v 13703 32323312 13717703 1416428",
        "T|me c 264265 264264",
        "T|me t 264 13703 264 264",
        "T|mf f 8 9 40 900135008",
        "T|mf v 135 8080903 136135 7003",
        "T|mf c 8009 8008",
        "T|mf t 8 135 8 8",
        "T|base -230 -248 264",
        "T|mid 2672 2649",
        "T|static 264 8 -248 264",
        "T|value 1212 505 808 1415 7 135",
        "T|any a text longer than eight 1.25 7 13703",
        "T|id another text 193.50 7 13703",
        "T|new 264 8 -248 -248 264 264",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_fixed_bases.sv")),
        expected
    );
}

/// §8.13, §8.25: result, local and struct types, defaults and class types of an
/// inherited method are those of the specialization that the class extends.
#[test]
fn class_type_param_bits_fixed_base_types() {
    let expected = [
        "T|1 34080 290016 308000 290016",
        "T|2 1942569 16530921 17556009 16530921",
        "T|3 70100018 6100028 70100065 6100028",
        "T|4 188 700 700",
        "T|5 191 0 705",
        "T|6 188 -4 700 -4",
        "T|7 1 1 1 1",
        "T|8 34 290 290 291",
        "T|9 5 15",
        "T|10 44511 299999 299999",
        "T|11 290 34",
        "T|1 152311 407991 448247 407991",
        "T|2 8681736 23255496 25550088 23255496",
        "T|3 90600018 1000030 90600065 1000030",
        "T|4 137 905 905",
        "T|5 72 9 1610",
        "T|6 393 9 905 9",
        "T|7 1 1 1 1",
        "T|8 152 408 408 409",
        "T|9 10 30",
        "T|10 44511 299999 299999",
        "T|11 408 152",
        "T|1 28147 28019 28147 28019",
        "T|2 1604388 1597092 1604388 1597092",
        "T|3 76000273 12065556 858997727767360 12065556",
        "T|4 247 -265 -265",
        "T|5 511 0 13825",
        "T|6 247 -9 -265 -9",
        "T|7 1 2 2 2",
        "T|8 28 28 28 29",
        "T|9 30 90",
        "T|10 44511 299999 299999",
        "T|11 28 28",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_fixed_base_types.sv")),
        expected
    );
}

/// §8.25, §11.6.1: an element of a queue, an array or an associative array is
/// computed at the width of the object's specialization in a compiled method.
#[test]
fn class_type_param_bits_element_widths() {
    let expected = [
        "T|o 0612 0612 0612 2331 2331 2331",
        "T|o 7",
        "T|d 2 2 2 3 3 3",
        "T|d 7",
        "T|c1 0612 0612 0612 2331 2331 2331",
        "T|c1 7",
        "T|c2 212 212 212 1307 1307 1307",
        "T|c2 31",
        "T|c3 00000612 00000612 00000612 2331 2331 2331",
        "T|c3 7",
        "T|c4 2 2 2 3 3 3",
        "T|c4 7",
        "T|c5 212 212 212 1307 1307 1307",
        "T|c5 31",
        "T|t 7 7 7 7 7",
        "T|o 27d4 27d4 27d4 15294 15294 15294",
        "T|o 7",
        "T|d 4 4 4 6 6 6",
        "T|d 7",
        "T|c1 27d4 27d4 27d4 15294 15294 15294",
        "T|c1 7",
        "T|c2 3d4 3d4 3d4 1982 1982 1982",
        "T|c2 31",
        "T|c3 000027d4 000027d4 000027d4 15294 15294 15294",
        "T|c3 7",
        "T|c4 4 4 4 6 6 6",
        "T|c4 7",
        "T|c5 3d4 3d4 3d4 1982 1982 1982",
        "T|c5 31",
        "T|t 7 7 7 7 7",
        "T|o 2aa0 2aa0 2aa0 -16400 49136 49136",
        "T|o 31",
        "T|d 0 0 0 0 0 0",
        "T|d 7",
        "T|c1 2aa0 2aa0 2aa0 -16400 49136 49136",
        "T|c1 31",
        "T|c2 2a0 2a0 2a0 1008 1008 1008",
        "T|c2 7",
        "T|c3 00052aa0 00052aa0 00052aa0 507888 507888 507888",
        "T|c3 7",
        "T|c4 0 0 0 0 0 0",
        "T|c4 7",
        "T|c5 2a0 2a0 2a0 1008 1008 1008",
        "T|c5 7",
        "T|t 7 7 7 7 7",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_element_widths.sv")),
        expected
    );
}

/// §11.6.1, §13.5, §5.7.1: an actual of a function that a compiled method or
/// process calls through the interpreter has its formal's width, whatever
/// declares it: a typedef, a packed struct, `[W-1:0]`, `box#(W)::vec_t`.
#[test]
fn class_type_param_bits_free_calls() {
    let expected = [
        "T|260 260 260 260",
        "T|260 260 160 262",
        "T|260260 260012 260265 260267",
        "T|3845 3846 272 2000",
        "T|8 8 520 0",
        "T|260 260 260 260 260",
        "T|260 260 260 260",
        "T|4095 4095 511 511 -1 40951",
        "T|2600 2600 2600 2500",
        "T|260",
        "T|260 260 260 260",
        "T|260 260 160 262",
        "T|260260 260012 260265 260267",
        "T|3845 3846 272 2000",
        "T|8 8 520 0",
        "T|260 260 260 260 260",
        "T|260 260 260 260",
        "T|4095 4095 511 511 511 40951",
        "T|2600 2600 2600 2500",
        "T|260",
        "T|260 260 260 260",
        "T|52",
        "T|262 262 262 262",
        "T|262 262 156 264",
        "T|262262 262012 262267 262269",
        "T|3846 3847 262 1992",
        "T|12 12 524 0",
        "T|262 262 262 262 262",
        "T|262 262 262 262",
        "T|4095 4095 511 511 -1 40951",
        "T|2620 2620 2620 2491",
        "T|262",
        "T|262 262 262 262",
        "T|262 262 156 264",
        "T|262262 262012 262267 262269",
        "T|3846 3847 262 1992",
        "T|12 12 524 0",
        "T|262 262 262 262 262",
        "T|262 262 262 262",
        "T|4095 4095 511 511 511 40951",
        "T|2620 2620 2620 2491",
        "T|262",
        "T|262 262 262 262",
        "T|52",
        "T|338 338 338 338",
        "T|338 338 4 340",
        "T|338338 338012 338343 338345",
        "T|3884 3885 338 1688",
        "T|164 164 676 0",
        "T|338 338 338 338 338",
        "T|338 338 338 338",
        "T|4095 4095 511 511 -1 40951",
        "T|3380 3380 3380 2111",
        "T|338",
        "T|338 338 338 338",
        "T|338 338 4 340",
        "T|338338 338012 338343 338345",
        "T|3884 3885 338 1688",
        "T|164 164 676 0",
        "T|338 338 338 338 338",
        "T|338 338 338 338",
        "T|4095 4095 511 511 511 40951",
        "T|3380 3380 3380 2111",
        "T|338",
        "T|338 338 338 338",
        "T|52",
        "T|260 260 260 260012 262 8 2600",
        "T|260 260 260 8 260 8 260",
        "T|262 262 262 262012 264 12 2620",
        "T|262 262 262 12 262 12 262",
        "T|264 264 264 264012 266 16 2640",
        "T|264 264 264 16 264 16 264",
        "T|266 266 266 266012 268 20 2660",
        "T|266 266 266 20 266 20 266",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_free_calls.sv")),
        expected
    );
}

/// §23.9, §26.3, §13.5: a constant in the bounds of a method's formal is the one
/// that the scope declaring the class sees, whatever else has its name.
#[test]
fn class_type_param_bits_declaring_scope() {
    let expected = [
        "T|top.n12.genblk1 2047",
        "T|top.s12 2047 400 400 400 16 400 | 400 10401 2047 2001 | 400 400 511 400",
        "T|top.s12 2047 400 400 400 16 400 | 400 10401 2047 2001 | 400 400 511 400",
        "T|top.s12 t 2047 400 2047 400",
        "T|top.s4 15 0 16 0 400 0 | 0 10001 15 1 | 400 0 511 400",
        "T|top.s4 15 0 16 0 400 0 | 0 10001 15 1 | 400 0 511 400",
        "T|top.s4 t 15 0 15 0",
        "T|top.s3 7 0 0 0 16 0 | 0 10001 7 1 | 400 0 511 400",
        "T|top.s3 7 0 0 0 16 0 | 0 10001 7 1 | 400 0 511 400",
        "T|top.s3 t 7 0 7 0",
        "T|top 400 400 400 400 511 | 2047 400 | 400 0 800 31 | 400400",
        "T|top 400 400 400 400 511 | 2047 400 | 400 0 800 31 | 400400",
        "T|top t 400",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_declaring_scope.sv")),
        expected
    );
}

/// §6.20.3, §8.25, §23.9: a constant in the default of a type parameter is the
/// one that the class sees, and one in an argument is that of the code using
/// the class, whatever else has its name. Verilator 5.046 fails on the design
/// with an internal error, so the values are worked out from the standard.
#[test]
fn class_type_param_bits_type_argument_scope() {
    let expected = [
        "T|10 default 952 952 1904 952 952 10 300",
        "T|10 argument 952 952 1904 952 952 10 300",
        "T|10 others 2047 2047 11 | 24 24 5 | 952 952 10",
        "T|10 derived 952 952 10 | 440 440 9 | 952 952 10",
        "T|10 second 952 1904 4095 4095",
        "T|10 package 24 24 5 | 952 952 10 | 56 56 6",
        "T|10 members 952 952 10 | 24 24 5",
        "T|10 default 952 952 1904 952 952 10 300",
        "T|10 argument 952 952 1904 952 952 10 300",
        "T|10 others 2047 2047 11 | 24 24 5 | 952 952 10",
        "T|10 derived 952 952 10 | 440 440 9 | 952 952 10",
        "T|10 second 952 1904 4095 4095",
        "T|10 package 24 24 5 | 952 952 10 | 56 56 6",
        "T|10 members 952 952 10 | 24 24 5",
        "T|12 default 3000 3000 6000 3000 3000 12 300",
        "T|12 argument 3000 3000 6000 3000 3000 12 300",
        "T|12 others 8191 8191 13 | 24 24 5 | 3000 3000 12",
        "T|12 derived 3000 3000 12 | 952 952 11 | 3000 3000 12",
        "T|12 second 3000 6000 16383 16383",
        "T|12 package 24 24 5 | 3000 3000 12 | 56 56 6",
        "T|12 members 3000 3000 12 | 24 24 5",
        "T|12 default 3000 3000 6000 3000 3000 12 300",
        "T|12 argument 3000 3000 6000 3000 3000 12 300",
        "T|12 others 8191 8191 13 | 24 24 5 | 3000 3000 12",
        "T|12 derived 3000 3000 12 | 952 952 11 | 3000 3000 12",
        "T|12 second 3000 6000 16383 16383",
        "T|12 package 24 24 5 | 3000 3000 12 | 56 56 6",
        "T|12 members 3000 3000 12 | 24 24 5",
        "T|top 24 24 5 | 8 8 4 | 24 24 5",
        "T|top 24 24 5 | 8 8 4 | 24 24 5",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_type_argument_scope.sv")),
        expected
    );
}

/// §6.22.1, §8.25, §13.5: arguments that name one type in different ways (a
/// typedef, a class typedef, the vector itself) select one specialization, whose
/// objects share what is worked out for a formal, whichever is called first.
#[test]
fn class_type_param_bits_shared_specialization() {
    let expected = [
        "T|a 511 000 9 1022 511",
        "T|b 511 000 9 1022 511",
        "T|c 511 000 9 1022 511",
        "T|d 511 000 9 1022 511",
        "T|e -1 000 9 -2 -1",
        "T|f -1 000 9 -2 -1",
        "T|g 511 000 9 1022 511",
        "T|h 511 000 9 1022 511",
        "T|a 510 1c0 9 1021 511",
        "T|b 510 1c0 9 1021 511",
        "T|c 510 1c0 9 1021 511",
        "T|d 510 1c0 9 1021 511",
        "T|e -2 1c0 9 -3 -1",
        "T|f -2 1c0 9 -3 -1",
        "T|g 510 1c0 9 1021 511",
        "T|h 510 1c0 9 1021 511",
    ];
    assert_eq!(
        t_lines(include_str!(
            "class_type_param_bits_shared_specialization.sv"
        )),
        expected
    );
}

/// §11.5.1, §5.7.1, §8.25: a part-select of a formal of type `T` whose bounds are
/// sized literals (`d[3'd7:3'd0]`) ended the run with an internal error.
#[test]
fn class_type_param_bits_sized_select_bounds() {
    let expected = ["T|0 c8a 1", "T|1 c9a 0", "T|2 caa 0"];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_sized_select_bounds.sv")),
        expected
    );
}

/// §23.9, §8.9, §8.25: `new` gives a class member or a local the arguments of its
/// own declaration, not those of a module variable of that name; a class whose
/// property of type `T` is a virtual interface keeps one set of statics.
#[test]
fn class_type_param_bits_member_scope() {
    let expected = [
        "T|members -60 2500 452 -60",
        "T|locals 2500 2500 static 2500",
        "T|inherited -60 module 2500 2500",
        "T|members -50 2510 462 -50",
        "T|locals 2510 2510 static 2510",
        "T|inherited -50 module 2510 2510",
        "T|interface 1 2 3 3",
        "T|vector 1 2 3 3",
        "T|interface 4 5 6 6",
        "T|direct 7 7",
        "T|direct 21 21",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_member_scope.sv")),
        expected
    );
}

/// §23.9, §8.25: an element of a collection that a method declares (`q[0] = new`)
/// has the arguments of that declaration, not those of the class property of
/// that name.
#[test]
fn class_type_param_bits_local_elements() {
    let expected = [
        "T|ca 8 2",
        "T|mm 8 2",
        "T|ff 8 2",
        "T|fa 8 2",
        "T|fi 8 2",
        "T|fs 8 2",
        "T|st 8 2",
        "T|bl 8 2",
        "T|th 32 1 8 2",
        "T|ob 32 3",
        "T|ml 16 0",
        "T|go 10 10 1023 11 10 2047",
        "T|mf 9 4",
        "T|ca 8 2",
        "T|tm 9 4",
        "T|sub 11 11 11 11",
        "T|slf 8 2",
        "T|sb 8 2",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_local_elements.sv")),
        expected
    );
}

/// §27.6, §23.6, §8.25: an object built through the name of a generate block
/// (`h[2].ha = new`), by code of the running instance or from above it, has the
/// arguments of its declaration, and so has an element of a collection there.
#[test]
fn class_type_param_bits_generate_scope() {
    let expected = [
        "T|in 232 8 232 8 8 488",
        "T|iq 232 1 4095 12 232 1",
        "T|nq 488 3 232 1 4095 1",
        "T|tk 232 8 232 8 488",
        "T|fx 232 8 8 1",
        "T|tq 232 1 4095 12 232 1",
        "T|in 232 8 232 8 8 488",
        "T|iq 232 1 31 5 232 1",
        "T|nq 488 3 232 1 31 1",
        "T|tk 232 8 232 8 488",
        "T|fx 232 8 8 1",
        "T|tq 232 1 31 5 232 1",
        "T|top 40 6 40 6",
        "T|sib 1 15 1",
        "T|sib 2 255 2",
        "T|sib 1 15 1",
        "T|sib 2 255 2",
        "T|dn 232 8",
        "T|dq 232",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_generate_scope.sv")),
        expected
    );
}

/// §8.23, §8.25: an object of a class nested in a parameterized class
/// (`P #(10)::N n;`) has the parameters of that specialization, and a base-class
/// method reads its own parameter, not a derived class's of that name.
/// Verilator 5.046 fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_nested_class() {
    let expected = [
        "T|top 1023 2047 1008",
        "T|top 511 932 63 608 127 703",
        "T|top 1023 1023",
        "T|P 255 2047 1023 4095",
        "T|P 808 8308 8208 8402",
        "T|Q 511 31 127 63",
        "T|R 255 2047 1023 4095",
        "T|R 808 8308 8208 8402",
        "T|D 405 3",
        "T|make 1023",
        "T|sub 31 255 63 127 31 31",
    ];
    assert_eq!(
        t_lines(include_str!("class_type_param_bits_nested_class.sv")),
        expected
    );
}

/// `t_lines` with every method interpreted.
fn interpreted_t_lines(src: &str) -> Vec<String> {
    t_lines_with("XEZIM_COMPILE_METHODS", src)
}

/// The lines when each method is compiled at its first call.
fn compiled_t_lines(src: &str) -> Vec<String> {
    t_lines_with("XEZIM_METHOD_TIER", src)
}

/// The lines of a run with the environment variable `var` set to 0.
fn t_lines_with(var: &str, src: &str) -> Vec<String> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    // Tests run at the same time in one process.
    let run = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let pid = std::process::id();
    let name = format!("xezim_class_type_param_bits_{pid}_{run}.sv");
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, src).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "--simulate", "-s", "top"])
        .arg(&path)
        .env(var, "0")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines = stdout.lines().filter(|l| l.starts_with("T|"));
    lines.map(str::to_string).collect()
}

/// §8.9, §8.25: a static reached through a handle (`o.n`, `o.cnt()`, `o.q`) is
/// that of the object's own specialization, in a class that extends another
/// specialization of it or is one itself.
#[test]
fn class_type_param_bits_handle_static() {
    let expected = [
        "T|n 2 3 2 14 8 4 14",
        "T|c 21 31 21 142 81 41 142",
        "T|q 1 1 2 1 1 2",
        "T|a 2 3 7 8 4 7",
        "T|w 8002 32003 64007 64008 16004 64007",
        "T|wr 57 3 57 14 97 77 14",
        "T|sc 57 3 771",
        "T|n 59 6 59 18 10 81 18",
        "T|c 592 62 592 182 101 812 182",
        "T|q 2 2 2 1 2 2",
        "T|a 2 3 9 10 4 9",
        "T|w 8002 32003 8009 8010 16004 8009",
        "T|wr 59 6 59 18 99 79 18",
        "T|sc 59 6 792",
        "T|n 61 9 61 22 12 83 22",
        "T|c 613 93 613 222 121 833 222",
        "T|q 3 3 2 1 3 2",
        "T|a 2 3 11 12 4 11",
        "T|w 8002 32003 32011 32012 16004 32011",
        "T|wr 61 9 61 22 101 81 22",
        "T|sc 61 9 813",
        "T|n 63 12 63 28 105 85 28",
        "T|c 634 124 634 284 1052 854 284",
        "T|q 4 4 4 2 4 4",
        "T|a 2 3 7 8 4 7",
        "T|w 8002 32003 64007 64008 16004 64007",
        "T|wr 57 12 57 28 97 77 28",
        "T|sc 57 12 774",
        "T|sg 59 135 135",
        "T|sg 61 127 127",
        "T|t2 15 33 6 | 33 6",
        "T|t2 18 44 12 | 44 12",
        "T|ow 2 3 10 10",
        "T|ow 45 3 10",
        "T|ow 51 6 51 51",
        "T|ow 42 6 42",
        "T|v 2 3 7",
        "T|v 4 6 9",
        "T|out 135 127 44 61",
    ];
    let src = include_str!("class_type_param_bits_handle_static.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.25, §23.9: the parameters that a class passes on in a method
/// (`item #(G, S, M)`) keep their type and value, a real, a string, a
/// negative or a 64-bit one, when the object's class has one of the same name
/// as one of them. Such a specialization is the same as one written out.
#[test]
fn class_type_param_bits_values_passed_on() {
    let expected = [
        "T|base a 2.75 base f000000000000001 -5 4",
        "T|base b 5.50 base! f000000000000002 -20 4",
        "T|base c 2.75 none 00000000fffffff0 4 32",
        "T|base d 1.50 base 0ffffffffffffffe -9 32",
        "T|base e -2.75 none 0000000000000000 15 32",
        "T|derived a 2.75 base f000000000000001 -5 7",
        "T|derived b 5.50 base! f000000000000002 -35 7",
        "T|derived c 2.75 none 00000000fffffff0 7 32",
        "T|derived d 1.50 base 0ffffffffffffffe -12 32",
        "T|derived e -2.75 none 0000000000000000 15 32",
        "T|renamed a 2.75 base f000000000000001 -5 4",
        "T|renamed b 5.50 base! f000000000000002 -20 4",
        "T|renamed c 2.75 none 00000000fffffff0 4 32",
        "T|renamed d 1.50 base 0ffffffffffffffe -9 32",
        "T|renamed e -2.75 none 0000000000000000 15 32",
        "T|real a -1.25 real_base f000000000000001 -5 5",
        "T|real b -2.50 real_base! f000000000000002 -25 1",
        "T|real c -1.25 none 00000000fffffff0 5 32",
        "T|real d 1.50 real_base 0ffffffffffffffe -10 32",
        "T|real e 1.25 none 0000000000000000 15 32",
        "T|shared 2 1 1",
    ];
    let src = include_str!("class_type_param_bits_values_passed_on.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.23, §23.9: `leaf #(4) m;` in a base class names the class seen there,
/// not a nested `leaf` of the object's class. Verilator 5.046 fails on this
/// design; the values are worked out by hand.
#[test]
fn class_type_param_bits_same_name_below() {
    let expected = ["T|base 4 5 8 6 9", "T|derived 4 5 8 6 9", "T|own 503501"];
    let src = include_str!("class_type_param_bits_same_name_below.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.23, §8.25: the class in the type of a formal or of the result of a
/// method is looked up where the method is declared, whatever class calls it.
/// Verilator 5.046 fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_called_method_types() {
    let expected = [
        "T|module 903 3 7 907 4",
        "T|plain 903 905 3 7 907 4",
        "T|static 902 902 902",
        "T|nested 903 905 3 7 907 4",
    ];
    let src = include_str!("class_type_param_bits_called_method_types.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.20, §8.23, §8.25: the arguments of the class around a nested one
/// (`outer #(W, S, G)::inner a;`) that name string, real and 64-bit
/// parameters of a module, or are such literals, keep their values.
#[test]
fn class_type_param_bits_module_values() {
    let expected = [
        "T|property 8 keeper 0.50 0000000000000003 8",
        "T|property 8 given -2.25 0000000000000003 8",
        "T|scoped 5 five 4.50 f000000000000009 8",
        "T|named 6 five! 0.50 0000000000000003 8",
        "T|literal -3 text 1.25 0000000000000003 8",
        "T|computed 6 five? 9.00 0ffffffffffffff6 8",
        "T|typedef 5 five 4.50 f000000000000009 16",
        "T|queue 5 five 4.50 f000000000000009 16",
    ];
    let src = include_str!("class_type_param_bits_module_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.23, §8.25: an argument of the class around a nested one that is the
/// result of a function (`outer #(f())::inner o;`) sizes that object's types.
/// One without a known value leaves their widths open, also those that its known
/// arguments give, and those of no other declaration. Verilator 5.046
/// fails on the classes `user` and `passing`; their values are worked out by
/// hand.
#[test]
fn class_type_param_bits_open_outer() {
    let mut expected = [
        "T|open 300 300 300",
        "T|known 7 63 7 63 63",
        "T|passed 300 300 44 | 4 12 44 | 300 300 44 | 300",
        "T|passed 8 44 300 44 | 4 12 44 | 44 300 44 | 44",
        "T|own 300 300 44 300 300 4",
        "T|item 63",
    ];
    let src = include_str!("class_type_param_bits_open_outer.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    expected[1] = "T|known 65535 63 7 63 63";
    expected[2] = "T|passed 300 300 44 | 300 300 44 | 300 300 44 | 300";
    expected[4] = "T|own 300 300 300 300 300 300";
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §5.9, §6.20.2: a string argument of a class nested in one with parameters
/// keeps its text, where that has the name of a parameter and characters of
/// more than one byte.
#[test]
fn class_type_param_bits_default_text() {
    let expected = ["T|W = µm é", "T|W = µm é"];
    let src = include_str!("class_type_param_bits_default_text.sv");
    // A recorded message has one character for each byte.
    let bytes = |l: &String| l.chars().map(|c| c as u8).collect::<Vec<_>>();
    let recorded = t_lines(src).iter().map(bytes).collect::<Vec<_>>();
    assert_eq!(recorded, expected.map(str::as_bytes));
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.23, §8.25: an object whose outer argument is the result of a function
/// cuts nothing to the default's width, however the type that names the
/// parameter is declared: a property, typedef, collection element, local,
/// static method or argument of another class. With a known argument, the class
/// has statics of its own, too. Verilator 5.046 fails on the
/// class `pass` and gives `c` of `known` another width; those values are worked
/// out by hand.
#[test]
fn class_type_param_bits_open_object() {
    let mut expected = [
        "T|known 244 244 244 244 244 244 244 | 244 244 244 | -56 244 244 244 244 literal 52",
        "T|open 500 500 500 500 500 500 500 | 500 500 500 | 200 500 500 500 500 literal 52",
        "T|passed 244 244 244 | 500 500 500",
        "T|known 244 244 244 244 244 244 244",
        "T|default 52 52 52 52",
        "T|count 1",
        "T|count 1",
        "T|count 2",
    ];
    let src = include_str!("class_type_param_bits_open_object.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    expected[6] = "T|count 2";
    expected[7] = "T|count 3";
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.10, §8.25, §9.3.2: static methods that an object with an unknown outer
/// argument calls, with a call of a class with a known type, a delay and other
/// processes in between.
#[test]
fn class_type_param_bits_open_statics() {
    let expected = [
        "T|open 500 116 500 500 | 500 116 500 500 | 500 116 500",
        "T|known 244 116 244 244 | 244 116 244 244 | 244 116 244",
        "T|default 52 116 52 52",
        "T|slow open 500 500 500 116 500 500",
        "T|slow known 244 244 244 116 244 244",
        "T|slow default 52 52 52 116 52",
        "T|shared open 500 500",
        "T|shared default 52 52",
        "T|shared open 500 500",
        "T|shared default 52 52",
    ];
    let src = include_str!("class_type_param_bits_open_statics.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §7.2.1, §8.9, §8.25: a static and a packed struct member of type `T`, used
/// first by an object with an unknown outer argument or first by one of the
/// default type.
#[test]
fn class_type_param_bits_open_order() {
    let expected = [
        "T|open first 500 500 | 52 52",
        "T|open first 500 500 | 52 52",
        "T|default first 52 52 | 500 500",
        "T|default first 52 52 | 500 500",
    ];
    let src = include_str!("class_type_param_bits_open_order.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.14, §8.25: an inherited property built in a derived class that has
/// a parameter with the name of the base's keeps the width the base gives it,
/// declared with the type or with a typedef of it.
#[test]
fn class_type_param_bits_inherited_property() {
    let expected = [
        "T|other 200 200 200 200",
        "T|same 200 200 200 200 own 0",
        "T|two up 200 200 200 200 own 8 | 200 200",
        "T|other 232 232 232 232",
        "T|same 232 232 232 232 own 0",
        "T|two up 232 232 232 232 own 8 | 232 232",
        "T|outside 232 232",
    ];
    let src = include_str!("class_type_param_bits_inherited_property.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.23: `extends inner #(J)` between two classes nested in one with a
/// parameter gives `J` to the parameter of `inner`, and the outer one keeps its
/// value. Verilator 5.046 fails on this design; the values are those it gives
/// for the same classes with `W` as a parameter of each.
#[test]
fn class_type_param_bits_nested_extends() {
    let expected = [
        "T|inner 200 8 W=8 K=4",
        "T|no args 200 0 W=8 K=3",
        "T|literal 200 8 W=8 K=5",
        "T|passed 200 8 W=8 K=4",
        "T|two up 200 72 W=8 K=7",
        "T|by name 200 8 W=8 K=5",
        "T|inner 232 8 W=8 K=4",
        "T|no args 232 0 W=8 K=3",
        "T|literal 232 8 W=8 K=5",
        "T|passed 232 8 W=8 K=4",
        "T|two up 232 104 W=8 K=7",
        "T|by name 232 8 W=8 K=5",
    ];
    let src = include_str!("class_type_param_bits_nested_extends.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §7.2.1, §7.8, §8.25: an element of an associative array of `T` has the sign
/// of `T`, and a member of type `T` of a static packed struct its width.
#[test]
fn class_type_param_bits_known_elements() {
    let expected = [
        "T|nested 1000 1000 14 | -24 -24 14",
        "T|plain 1000 1000 14",
        "T|default 40 40 10",
    ];
    let src = include_str!("class_type_param_bits_known_elements.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.10, §8.25: a method of an object with an unknown outer argument cuts what
/// it writes to a property, static or packed struct member of a class with
/// known arguments, and leaves the layout of that struct right for later. The
/// elements of a static array that it shares with the default are whole.
#[test]
fn class_type_param_bits_open_caller() {
    let expected = [
        "T|written by it 44 44 44",
        "T|by its own method 44 44",
        "T|from outside 44",
        "T|static elements 52 52 | 500 500",
        "T|static elements 52 52",
    ];
    let src = include_str!("class_type_param_bits_open_caller.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.25, §13.5: the `output T` and `inout T` of a task, with a delay or
/// without, are whole in an object whose outer argument is unknown.
#[test]
fn class_type_param_bits_open_task_output() {
    let expected = [
        "T|open 300 301 300 303 304 305",
        "T|known 44 45 44 47 48 49",
        "T|open from outside 301 300",
        "T|known from outside 45 44",
    ];
    let src = include_str!("class_type_param_bits_open_task_output.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.23: `extends` through a typedef of a class nested in the same one,
/// with its argument by order or by name, keeps the outer argument. Verilator
/// 5.046 fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_extends_typedef() {
    let expected = ["T|by order 100 4 W=8 K=4", "T|by name 100 4 W=8 K=4"];
    let src = include_str!("class_type_param_bits_extends_typedef.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.25: a property inherited from a base with parameters `T` and `N`
/// is built with those, under a derived class that has a `T` and an `N` too.
#[test]
fn class_type_param_bits_same_name_base() {
    let expected = [
        "T|default 104 104 104 104 own 232 in base 104",
        "T|narrow 104 104 104 104 own 8 in base 104",
        "T|passed on 8 8 8",
        "T|from outside 104 8",
    ];
    let src = include_str!("class_type_param_bits_same_name_base.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.8, §8.25, §11.4.2: `target = new` gives the object the arguments that the
/// property's declaration writes, read in the class that declares it, whichever
/// way the target reaches it: through handles, elements, a typedef, a base with
/// a parameter of the same name or a call. The target is evaluated once.
#[test]
fn class_type_param_bits_new_targets() {
    let expected = [
        "T|element 100 104 100 100",
        "T|copied 100 104 100 100",
        "T|typedef 100 104 100 100",
        "T|this 100 104 100 100",
        "T|two handles 100 104 100 100",
        "T|two handles, element 100 104 100 100",
        "T|array of handles 100 104 100 100",
        "T|type parameter 100 104 100 100",
        "T|array of it 1000",
        "T|value parameter 100 104 100 100",
        "T|static 100 104 100 100",
        "T|derived 100 104 100 100",
        "T|derived, own method 100 104 100 100",
        "T|same name 100 104 100 100",
        "T|same name, queue 100 104 100 100",
        "T|nested 100 104 100 100",
        "T|sibling 100 104 100 100 | 100 104 100 100",
        "T|handle of type parameter 100 104 100 100",
        "T|real 2.75",
        "T|index 100 104 100 100 i 1",
        "T|call 1 100 104 100 100",
    ];
    let src = include_str!("class_type_param_bits_new_targets.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §7.5, §8.25: `new[n]` for a row of an array of arrays gives the row its size,
/// and `new(i)` for an element of the row builds an object with the arguments of
/// the declaration.
#[test]
fn class_type_param_bits_rows() {
    let expected = [
        "T|dynamic 2 3 id 46 cut 44 7",
        "T|typedef 2 3 id 7 cut 44",
        "T|fixed 4 id 8 cut 44",
        "T|queue 6 id 9 cut 44",
        "T|by key 4 id 10 cut 44",
        "T|three 3 4 id 11 cut 44",
        "T|own method 2 3 id 46 cut 44",
        "T|static 2 5 6 44",
    ];
    let src = include_str!("class_type_param_bits_rows.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.18, §8.13: `extends` through a typedef of a nested class keeps a computed
/// argument and the string next to it. Verilator 5.046 fails on this design; the
/// values are worked out by hand.
#[test]
fn class_type_param_bits_extends_computed() {
    let expected = [
        "T|by name 4 W=9 K=5 q",
        "T|by order 4 W=9 K=5 q",
        "T|text only 4 W=9 K=3 a,b",
        "T|direct 4 W=9 K=5 q",
    ];
    let src = include_str!("class_type_param_bits_extends_computed.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.25: a method that uses no property, called through a null handle, has the
/// types that the declaration of the handle gives. Other simulators stop at such
/// a call (§8.4).
#[test]
fn class_type_param_bits_null_handle() {
    let expected = [
        "T|variable 44 44 44",
        "T|property 40 40 40",
        "T|inherited 100 100 100",
    ];
    let src = include_str!("class_type_param_bits_null_handle.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §23.9: a property, or a variable of a module, a block or the compilation
/// unit, with the name of its class hides the class in `cfg.two[1] = new`;
/// `cfg#(8)::shared` still names the class. Verilator 5.046 rejects the
/// declarations; the values are worked out by hand.
#[test]
fn class_type_param_bits_named_like_class() {
    let expected = [
        "T|property 1 cut 104",
        "T|property 2 cut 104",
        "T|inherited 4 cut 104",
        "T|inherited 5 cut 104",
        "T|unit, class 3 cut 104",
        "T|unit, module 8 cut 104",
        "T|null handle 9 cut 104",
        "T|task 7 cut 104",
        "T|module 10 cut 104",
        "T|queue 11 cut 104",
        "T|class 12 cut 232",
        "T|block 13 cut 40",
        "T|submodule 6 cut 488",
    ];
    let src = include_str!("class_type_param_bits_named_like_class.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.11.1, §8.9: an object with an unknown outer argument keeps the value set
/// and the sign of the elements of a static array.
#[test]
fn class_type_param_bits_open_two_state() {
    let expected = ["T|open 321 321 | -5 -5", "T|known 321 321 | -5 -5"];
    let src = include_str!("class_type_param_bits_open_two_state.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.18, §20.6.2: a typedef's argument that asks for the width of a parameter
/// (`item #(T, $bits(T))`) has that width in an object built through it.
#[test]
fn class_type_param_bits_typedef_query() {
    let expected = [
        "T|own method 44 7 7 | 44 7 7 | 44 8 8",
        "T|from outside 44 7 7 | 44 7 7 | 44 8 8",
        "T|inherited 12 5 5 | 12 5 5 | 44 6 6",
    ];
    let src = include_str!("class_type_param_bits_typedef_query.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.18, §8.13: `extends` through a typedef whose argument has no text (a
/// call, a concatenation) still passes the outer parameters on. Verilator 5.046
/// fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_extends_textless() {
    let expected = [
        "T|system call 232",
        "T|call 232",
        "T|by name 232",
        "T|by order 232 K=5",
    ];
    let src = include_str!("class_type_param_bits_extends_textless.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.24.1, §8.25, §10.7, §13.5: an unsigned value given to a signed type of
/// unknown width keeps its value, and a cast to a signed vector its sign. The
/// values are those of Verilator 5.046.
#[test]
fn class_type_param_bits_open_signed() {
    let expected = [
        "T|elements 496 1 | 15 1",
        "T|formals 15 496 | 15 496",
        "T|loop 496 15",
        "T|known 496 15 496 1",
        "T|cast -5 -5",
    ];
    let src = include_str!("class_type_param_bits_open_signed.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §23.9, §26.3: a variable hides a class of its name only from code that can
/// see it. Verilator 5.046 rejects the package; its values are worked out by hand.
#[test]
fn class_type_param_bits_hidden_class() {
    let expected = [
        "T|unit 5 cut 104, variable 7",
        "T|number 1000",
        "T|package 4 cut 104",
    ];
    let src = include_str!("class_type_param_bits_hidden_class.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.25: through a null handle that a base class declares with its own
/// parameter, a method has the type that `extends` gives. Other simulators stop
/// at such a call (§8.4).
#[test]
fn class_type_param_bits_null_inherited() {
    let expected = [
        "T|by value 44 44 44",
        "T|by type 44 44 44",
        "T|from outside 44 44",
    ];
    let src = include_str!("class_type_param_bits_null_inherited.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §23.9: a null local or formal hides a property of a base class with its
/// name, and so does a local queue. Other simulators stop at a call through a null handle (§8.4).
#[test]
fn class_type_param_bits_null_local() {
    let expected = ["T|local 12 formal 12 property 44", "T|queue 12"];
    let src = include_str!("class_type_param_bits_null_local.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    let src = &with_unknown_f(src);
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §23.9: a class of a module, an interface or a generate block sees the
/// variables declared there, whichever module calls it. Verilator 5.046 rejects
/// such a variable in an interface; the values are worked out by hand.
#[test]
fn class_type_param_bits_hidden_in_module() {
    let expected = [
        "T|instances 40 1000 104",
        "T|again 104 40 1000",
        "T|interface 104",
        "T|block 232",
    ];
    let src = include_str!("class_type_param_bits_hidden_in_module.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.10, §23.9: a method of a class of a module, a static one too, uses the
/// variables of its own instance and not the caller's. The values are those of
/// Verilator 5.046, for which the variable needs a name that no class has.
#[test]
fn class_type_param_bits_module_static() {
    let expected = [
        "T|static 40 1000 104",
        "T|written 1 2 3",
        "T|own 1: 40 1000 104",
        "T|items 1 2 3",
        "T|own 2: 40 1000 104",
        "T|items 2 3 4",
        "T|own 3: 40 1000 104",
        "T|items 3 4 5",
        "T|own 4: 40 1000 104",
        "T|items 4 5 6",
        "T|own 5: 40 1000 104",
        "T|items 5 6 7",
    ];
    let src = include_str!("class_type_param_bits_module_static.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §23.10.2.2: a named argument of `extends` that has no text keeps its
/// name. Verilator 5.046 fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_extends_named() {
    let expected = [
        "T|only 200 8 W=8 K=8 J=4 S=none",
        "T|first 200 200 W=8 K=16 J=9 S=z",
        "T|last 200 200 W=8 K=8 J=9 S=none",
        "T|direct 200 200 W=8 K=16 J=9 S=z",
    ];
    let src = include_str!("class_type_param_bits_extends_named.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §8.25: an argument of `extends` that calls a static method or joins
/// strings has its value, not the default of the parameter. Verilator 5.046
/// fails on this design; the values are worked out by hand.
#[test]
fn class_type_param_bits_extends_static_call() {
    let expected = [
        "T|plain 200 200 K=8 S=ab",
        "T|direct 200 W=8 K=16 S=none made 1",
        "T|named 200 W=8 K=8 S=ab made 1",
        "T|default 0 W=8 K=3 S=none made 1",
    ];
    let src = include_str!("class_type_param_bits_extends_static_call.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.13, §23.9: the names in an argument of `extends` are those that the class
/// sees, not those of the code that calls `new`. The values are Verilator
/// 5.046's.
#[test]
fn class_type_param_bits_extends_caller_names() {
    let expected = [
        "T|block 10 11 12 17 14",
        "T|cut 672 1696 1696 100000 1696",
        "T|whole 100000 100000 100000",
        "T|method 10 11 12 17 14",
        "T|cut 672 1696 1696 100000 1696",
        "T|whole 100000 100000 100000",
    ];
    let src = include_str!("class_type_param_bits_extends_caller_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §23.9: a method of a class of a module reads, writes and calls the same
/// object through a variable, also if the caller has one of the name. The values
/// are those of Verilator 5.046, for which the class `held` needs another name.
#[test]
fn class_type_param_bits_module_calls() {
    let expected = [
        "T|a 7 8",
        "T|b 9 10",
        "T|static 11 12",
        "T|objects 11 12 100",
        "T|other 13 14",
    ];
    let src = include_str!("class_type_param_bits_module_calls.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.25, §23.9: `d = new` builds the class that the `d` of its own scope is
/// declared with, after a function that has a local, formal or return variable
/// of the name. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_function_local() {
    let expected = [
        "T|plain 15 20 1000000",
        "T|with new 15 20 1000000",
        "T|recursive 15 20 1000000",
        "T|calls 1530 20 1000000",
        "T|return 15 20 1000000",
        "T|disable 15 20 1000000",
        "T|formal 15 20 1000000",
        "T|result 20 1000000",
        "T|typedef 10 1000",
        "T|function 1000000",
        "T|task 15 20 1000000",
        "T|again 100",
    ];
    let src = include_str!("class_type_param_bits_function_local.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §6.21, §8.25: a variable has its class again after a nested block that
/// declares another one of the name. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_nested_block() {
    let expected = [
        "T|arguments 20 1000000",
        "T|call 20 1000000",
        "T|class 20 1000000",
        "T|plain 20 1000000",
        "T|loop 20 1000000",
        "T|formal 20 1000000",
        "T|middle 15",
        "T|outer 20 1000000",
        "T|module 20 1000000",
        "T|one 20 1000000",
        "T|one later 20 1000000",
        "T|two 20 1000000",
        "T|plain 20 1000000",
        "T|two later 20 1000000",
    ];
    let src = include_str!("class_type_param_bits_nested_block.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.25, §13.3: the formal of a task keeps its class through a delay, whatever
/// the caller or another process declares. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_task_formal() {
    let expected = [
        "T|process 20 1000000",
        "T|other 5",
        "T|process later 20 1000000",
        "T|default 10 1000",
        "T|other 5",
        "T|module 20 1000000",
        "T|other 5",
        "T|called 20 1000000",
        "T|called later 20 1000000",
        "T|caller 5",
        "T|function between 20 1000000",
        "T|module called 20 1000000",
        "T|module caller 5",
        "T|called 20 1000000",
        "T|other 5",
        "T|called later 20 1000000",
        "T|caller 5",
    ];
    let src = include_str!("class_type_param_bits_task_formal.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
}

/// §8.7, §23.9: a compiled method builds the class of the variable that is in
/// scope, not of a property it hides. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_hidden_property() {
    let expected = [
        "T|1000000 1000000 1000000",
        "T|1000000 1000005 1000005",
        "T|1000000 1000000 1000000",
        "T|1000000 1000005 1000005",
    ];
    let src = include_str!("class_type_param_bits_hidden_property.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.7, §23.9: a function compiled into its caller builds the classes of its
/// own handles. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_inlined_handle() {
    let expected = [
        "T|formal 20 1000000",
        "T|plain 20 1000000",
        "T|local 20 1000000",
        "T|block 20 1000000",
        "T|caller 5",
        "T|formal 20 1000000",
        "T|plain 20 1000000",
        "T|local 20 1000000",
        "T|block 20 1000000",
        "T|module 20 1000000",
        "T|caller 5 5",
        "T|after block 20 1000000",
    ];
    let src = include_str!("class_type_param_bits_inlined_handle.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.7, §23.9: `d = new` builds the class of the `d` in scope, after a block
/// that only declares another one. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_inner_declaration() {
    let expected = [
        "T|wide formal plain 2147483647",
        "T|formal plain 131071",
        "T|local plain 255",
        "T|wide formal wide 2147483647",
        "T|formal wide 131071",
        "T|local wide 255",
        "T|wide own 2147483647",
        "T|wide formal outer 2147483647",
        "T|formal outer 131071",
        "T|local outer 255",
        "T|outer own 131071",
        "T|wide formal nested 2147483647",
        "T|formal nested 131071",
        "T|local nested 255",
        "T|own 15",
        "T|wide formal wide 2147483647",
        "T|formal wide 131071",
        "T|local wide 255",
        "T|wide own 2147483647",
        "T|wide formal outer 2147483647",
        "T|formal outer 131071",
        "T|local outer 255",
        "T|outer own 131071",
        "T|wide formal nested 2147483647",
        "T|formal nested 131071",
        "T|local nested 255",
        "T|own 15",
    ];
    let src = include_str!("class_type_param_bits_inner_declaration.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.7, §23.9: a subroutine builds the class of a variable of its module,
/// whatever its caller declares. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_module_target() {
    let expected = [
        "T|module plain 255",
        "T|element plain 131071",
        "T|module nested 255",
        "T|element nested 131071",
        "T|own 4095",
        "T|module block 255",
        "T|element block 131071",
        "T|child 9 hidden 511",
        "T|child 9 hidden own 15",
        "T|child 20 hidden 1048575",
        "T|child 20 hidden own 15",
        "T|child 9 top 511",
        "T|module nested 255",
        "T|element nested 131071",
        "T|own 4095",
        "T|module block 255",
        "T|element block 131071",
        "T|child 9 hidden 511",
        "T|child 9 hidden own 15",
        "T|child 20 hidden 1048575",
        "T|child 20 hidden own 15",
        "T|child 9 top 511",
    ];
    let src = include_str!("class_type_param_bits_module_target.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25: the arguments of a local's class with constant expressions in their
/// bounds. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_constant_bounds() {
    let expected = [
        "T|local 127 127",
        "T|formal 127 127",
        "T|block 127 127",
        "T|wide formal 131071 15",
        "T|product 255",
        "T|property 15",
        "T|own 15",
        "T|local 127 127",
        "T|formal 127 127",
        "T|block 127 127",
        "T|wide formal 131071 15",
        "T|product 255",
        "T|property 15",
        "T|own 15",
    ];
    let src = include_str!("class_type_param_bits_constant_bounds.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.10, §8.7: `d[i] = new` builds the element class of the `d` in scope. The
/// values are Verilator 5.046's.
#[test]
fn class_type_param_bits_element_target() {
    let expected = [
        "T|queue alone 20 1048575",
        "T|queue in arrays 20 1048575",
        "T|array in arrays 20 1048575",
        "T|queue in handle 20 1048575",
        "T|array in handle 20 1048575",
        "T|inner 0 255",
        "T|outer 0 63",
        "T|hides 0 255",
        "T|property 0 4095",
        "T|both 0 511 63",
        "T|caller 0 8191",
        "T|inner 1 255",
        "T|outer 1 63",
        "T|hides 1 255",
        "T|property 1 4095",
        "T|both 1 511 63",
        "T|caller 1 8191",
    ];
    let src = include_str!("class_type_param_bits_element_target.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.7, §23.9: each file has its `d = new` at the same place, for a local, for
/// the variable of a module, or in one of two packages. The values are
/// Verilator 5.046's.
#[test]
fn class_type_param_bits_equal_places() {
    let file = |kind: &str, name: &str, outside: &str, local: &str| {
        format!(
            "{kind} {name}; {outside}\n  function automatic void set();\n    {local:22}\n    \
             d = new;\n    $display(\"T|{name} %0d\", d.keep(2147483647));\n  endfunction\nend{kind}\n"
        )
    };
    let in_module = "word #(logic [7:0]) d;";
    let files = [
        include_str!("class_type_param_bits_equal_places.sv").to_string(),
        file("module", "one", in_module, "word #(logic [3:0]) d;"),
        file("module", "two", in_module, "word #(logic [8:0]) d;"),
        file("module", "six", in_module, ""),
        file("package", "p1", "", "word #(logic [4:0]) d;"),
        file("package", "p2", "", "word #(logic [5:0]) d;"),
    ];
    let places: Vec<_> = files[1..].iter().map(|f| f.find("d = new")).collect();
    assert!(places[..3].iter().all(|p| *p == places[0]));
    assert_eq!(places[3], places[4]);
    let sim = xezim::simulate_multi(
        &files,
        100,
        Some("top"),
        &[],
        &[],
        None,
        false,
        None,
        None,
        &[],
        &[],
        None,
        &[],
        0,
        u64::MAX,
        None,
        &[],
        None,
        None,
        None,
        None,
        false,
    )
    .expect("simulate");
    let lines: Vec<_> = sim.output.iter().map(|o| o.message.as_str()).collect();
    let expected = [
        "T|one 15",
        "T|two 511",
        "T|six 255",
        "T|p1 31",
        "T|p2 63",
        "T|own 131071",
        "T|one 15",
        "T|two 511",
        "T|six 255",
        "T|p1 31",
        "T|p2 63",
        "T|own 131071",
    ];
    assert_eq!(lines, expected);
}

/// §8.13, §8.23, §8.25: an `extends` argument that calls a static method of a
/// specialized class. The values follow from these clauses; no other simulator
/// gave them.
#[test]
fn class_type_param_bits_extends_specialized_call() {
    let expected = [
        "T|8 255, 13 8191, 4 15, 12 4095",
        "T|16 65535, 7 127, 9 511, 10 1023",
        "T|6 63, 14 16383, 16 65535",
        "T|8 255, 13 8191, 4 15, 12 4095",
        "T|16 65535, 7 127, 9 511, 10 1023",
        "T|6 63, 14 16383, 16 65535",
        "T|child 6 63",
        "T|child 12 4095",
    ];
    let src = include_str!("class_type_param_bits_extends_specialized_call.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §6.20.2: the values of the child's parameters in such a call. They
/// follow from the clauses, as above.
#[test]
fn class_type_param_bits_extends_argument_values() {
    let expected = [
        "T|-6 none, 22 none",
        "T|1311768467463790320 none, -5000000000 none",
        "T|50 none, 150 none",
        "T|67 <Q, (Q)>, 1 <a\"b>, 1 <a, b>, 1 <a)b(>",
        "T|-6 none, 52 none, 34 none",
    ];
    let src = include_str!("class_type_param_bits_extends_argument_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.10.2.2: the object of a target whose type has an empty argument,
/// `word #(.W(), .T(logic [7:0])) p;`, knows its other arguments. The values are
/// Verilator 5.046's, except for `k` of `holder #(9)`: Verilator gives it the
/// default type, of 4 bits, but `logic [N:0]` has 10.
#[test]
fn class_type_param_bits_empty_argument() {
    let expected = [
        "T|8 8 00 ff ff, 8 5 00 1f 1f, 5 4 0 f f, 8 4 0 f f",
        "T|8 7 00 7f 7f, 8 8 00 ff ff, 8 6 00 3f 3f",
        "T|8 6 3f, 5 4 f, 8 7 00 7f 7f, 8 8 00 ff ff",
        "T|8 8 00 ff ff, 8 9 000 1ff 1ff, 9 4 0 f f, 8 4 0 f f",
        "T|8 7 00 7f 7f, 8 8 00 ff ff, 8 6 00 3f 3f",
        "T|8 10 3ff, 9 4 f, 8 11 200 7ff 7ff, 8 8 00 ff ff",
        "T|8 8 00 ff ff, 8 5 00 1f 1f, 5 4 0 f f, 8 4 0 f f",
        "T|8 7 00 7f 7f, 8 8 00 ff ff, 8 6 00 3f 3f",
        "T|8 6 3f, 5 4 f, 8 7 00 7f 7f, 8 8 00 ff ff",
        "T|8 8 00 ff ff, 8 9 000 1ff 1ff, 9 4 0 f f, 8 4 0 f f",
        "T|8 7 00 7f 7f, 8 8 00 ff ff, 8 6 00 3f 3f",
        "T|8 10 3ff, 9 4 f, 8 11 200 7ff 7ff, 8 8 00 ff ff",
        "T|8 9 000 1ff 1ff",
    ];
    let src = include_str!("class_type_param_bits_empty_argument.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.13, §8.25: a class that gives its base a type sized by its own parameter,
/// `class named #(int M = 7) extends store #(.T(logic [M-1:0]));`, by name or by
/// position. The properties, locals and arguments of the base have that width,
/// and bases with the same type share their statics. The values are Verilator
/// 5.046's.
#[test]
fn class_type_param_bits_child_bound() {
    let expected = [
        "T|n 8 7 00 7f 7f 7f 00, 8 9 000 1ff 1ff 1ff 000",
        "T|p 8 7 00 7f 7f 7f 00, 8 9 000 1ff 1ff 1ff 000",
        "T|b 7 7 00 7f 7f 7f 00, 9 9 000 1ff 1ff 1ff 000",
        "T|a 8 8 00 ff ff ff 00, 8 10 200 3ff 3ff 3ff 200",
        "T|e 8 10 200 3ff 3ff 3ff 200, 8 12 200 7ff fff 3ff 200",
        "T|f 8 6 00 3f 3f 3f 00",
        "T|o 8 9 000 1ff 1ff 1ff 000",
        "T|n 8 7 00 7f 7f 7f 00, 8 9 000 1ff 1ff 1ff 000",
        "T|p 8 7 00 7f 7f 7f 00, 8 9 000 1ff 1ff 1ff 000",
        "T|b 7 7 00 7f 7f 7f 00, 9 9 000 1ff 1ff 1ff 000",
        "T|a 8 8 00 ff ff ff 00, 8 10 200 3ff 3ff 3ff 200",
        "T|e 8 10 200 3ff 3ff 3ff 200, 8 12 200 7ff fff 3ff 200",
        "T|f 8 6 00 3f 3f 3f 00",
        "T|o 8 9 000 1ff 1ff 1ff 000",
        "T|made 2 2, 3 3, 1 1",
        "T|made 2 2, 3",
        "T|made 1 2 1 1",
        "T|last 7f 1ff",
        "T|w 00ffff 00ffff 00ffff",
    ];
    let src = include_str!("class_type_param_bits_child_bound.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.9, §8.25, §10.9.2: a pattern for a static array of packed structs that
/// the class's parameters size gives each member its width in that object, also
/// for an array of the enclosing class's struct (§8.23). The values are
/// Verilator 5.046's.
#[test]
fn class_type_param_bits_static_struct_patterns() {
    let expected = [
        "T|12 m abcdef 123456 654321, s abcdef 123456 654321",
        "T|12 g abcdef 654321 123456 234567",
        "T|12 g abcdef 654321, m 234567",
        "T|12 m abcdef 24",
        "T|12 m abc0def 1230456 7654321, s 0abcdef 0123456 7654321",
        "T|12 g abc0def 7654321 1230456 1234567",
        "T|12 g abc0def 7654321, m 1234567",
        "T|12 m abc0def 28",
        "T|5 m e6f 1d6 321, s 78f 476 321",
        "T|5 g e6f 321 1d6 567",
        "T|5 g e6f 321, m 567",
        "T|5 m e6f 12",
        "T|3 m 27 1e 21, s 27 1e 21",
        "T|3 g 27 21 1e 27",
        "T|3 g 27 21, m 27",
        "T|3 m 27 6",
        "T|12 m abcdef 123456 654321, s abcdef 123456 654321",
        "T|12 g abcdef 654321 123456 234567",
        "T|12 g abcdef 654321, m 234567",
        "T|12 m abcdef 24",
        "T|12 p fbcde1 24",
        "T|12 p fbcde1 0055a7",
        "T|12 p fbcde1 24",
        "T|12 p fbcde1 0055a7",
    ];
    let src = include_str!("class_type_param_bits_static_struct_patterns.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.4.1, §8.25, §10.9.1: arrays of `T [1:0]` and `logic [1:0][W-1:0]` take
/// patterns, stores and streams at the width of the object's type. The values
/// are Verilator 5.046's.
#[test]
fn class_type_param_bits_packed_row_patterns() {
    let expected = [
        "T|12 bcdef1 a5a5a7 bcdef1a5a5a7, bcdef1 a5a5a7 bcdef1a5a5a7",
        "T|12 bcdef1 bcdef1, 24 24",
        "T|12 234567 234567, 234567 234567",
        "T|5 2f1 1a7 bc5a7, 2f1 1a7 bc5a7",
        "T|5 2f1 2f1, 10 10",
        "T|5 167 167, 167 167",
        "T|3 31 27 c67, 31 27 c67",
        "T|3 31 31, 6 6",
        "T|3 27 27, 27 27",
        "T|12 bcdef1 a5a5a7 bcdef1a5a5a7, bcdef1 a5a5a7 bcdef1a5a5a7",
        "T|12 bcdef1 bcdef1, 24 24",
        "T|12 234567 234567, 234567 234567",
    ];
    let src = include_str!("class_type_param_bits_packed_row_patterns.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25: storage of type `C#(W)::t` where the enclosing class gets `W`
/// from a function call. A value that fits the type reads back unchanged. The
/// values are Verilator 5.046's.
#[test]
fn class_type_param_bits_open_scoped_type() {
    let expected = [
        "T|5 5 5 5",
        "T|5 6, 7 5",
        "T|5 5, 5 5",
        "T|5 6, 6 7",
        "T|5 5",
        "T|cd4 cd4 cd4 cd4",
        "T|cd4 cd5, cd6 cd4",
        "T|cd4 cd4, cd4 cd4",
        "T|cd4 cd5, cd5 cd6",
        "T|cd4 cd4",
        "T|5 5 5 5",
        "T|5 6, 7 5",
        "T|5 5, 5 5",
        "T|5 6, 6 7",
        "T|5 5",
        "T|cd4 cd4 cd4 cd4",
        "T|cd4 cd5, cd6 cd4",
        "T|cd4 cd4, cd4 cd4",
        "T|cd4 cd5, cd5 cd6",
        "T|cd4 cd4",
    ];
    let src = include_str!("class_type_param_bits_open_scoped_type.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.24.1, §8.25: a cast to a class typedef of `C#(W)::t`, a typedef sized by
/// `$bits(T)` as a type argument, and a shift of a `T [1:0]` element (§11.6.1).
/// The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_scoped_casts() {
    let expected = [
        "T|12 cast ef1 1",
        "T|12 arg ef1 ef1",
        "T|12 shift e6f788 5e6f78",
        "T|5 cast 11 1",
        "T|5 arg 11 11",
        "T|5 shift 388 178",
        "T|3 cast 1 1",
        "T|3 arg 1 1",
        "T|3 shift 08 18",
        "T|12 cast 005 1",
        "T|12 arg 005 005",
        "T|12 shift 000028 000002",
        "T|nested 5 1",
        "T|nested cd4 1",
        "T|nested 5 1",
        "T|nested cd4 1",
    ];
    let src = include_str!("class_type_param_bits_scoped_casts.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.24.1, §8.25: `T'(v)` for class typedefs of `C#(W)::t`: a typedef of a
/// typedef, signed, a packed struct, an enum, a type parameter, a constraint
/// (§18.5) and a covergroup (§19.5). The values are Verilator 5.046's, but the
/// coverage is §19.11's, which it doesn't report.
#[test]
fn class_type_param_bits_cast_types() {
    let expected = [
        "T|12 alias ef1 12",
        "T|12 signed -271 1",
        "T|12 struct def1, enum ef1",
        "T|12 param ef1 -271",
        "T|12 concat 00ef1ef2",
        "T|12 random 1 0000ef1 f78",
        "T|5 alias 11 5",
        "T|5 signed -15 1",
        "T|5 struct 0f1, enum 11",
        "T|5 param 71 113",
        "T|5 concat 00000232",
        "T|5 random 1 0000011 18",
        "T|3 alias 1 3",
        "T|3 signed 1 0",
        "T|3 struct 71, enum 1",
        "T|3 param 1 1",
        "T|3 concat 0000000a",
        "T|3 random 1 0000001 0",
        "T|12 alias 005 12",
        "T|12 signed 5 0",
        "T|12 struct 0005, enum 005",
        "T|12 param 005 5",
        "T|12 concat 00005006",
        "T|12 random 1 0000005 2",
        "T|12 cover 50.0 50.0",
        "T|12 cover 100.0 100.0",
        "T|5 cover 50.0 50.0",
        "T|5 cover 100.0 100.0",
        "T|3 cover 50.0 50.0",
        "T|3 cover 100.0 100.0",
    ];
    let src = include_str!("class_type_param_bits_cast_types.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.19, §8.23, §8.25: `C#(W)::t` as the type of a local that a method
/// returns, a static property and a queue, `C#($bits(T))::t` also in a nested
/// class, and the label that `%p` gives an enum of `C#(W)`. The values are
/// Verilator 5.046's, which prints the number of the enum (§21.2.1.7).
#[test]
fn class_type_param_bits_scoped_locals() {
    let expected = [
        "T|12 local ef1 ef1 ef1",
        "T|12 store ef1 ef1, ef1 ef2 ef3",
        "T|12 enum ONE 001",
        "T|5 local 11 11 11",
        "T|5 store 11 11, 11 12 13",
        "T|5 enum ONE 01",
        "T|3 local 1 1 1",
        "T|3 store 1 1, 1 2 3",
        "T|3 enum ONE 1",
        "T|12 local 005 005 005",
        "T|12 store 005 005, 005 006 007",
        "T|12 enum ONE 001",
        "T|12 nested ef1 ef2, ef1 ef2",
    ];
    let src = include_str!("class_type_param_bits_scoped_locals.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25: in a class whose enclosing class gets its arguments from a
/// function call, a value that fits its type reads back unchanged from a
/// variable, a pattern or a method, and equals the same value after a cast
/// (§6.24.1). The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_open_values() {
    let expected = [
        "T|5 5 5 5",
        "T|1 1 1 1",
        "T|5 ef1 5 2",
        "T|5 ef1, 5 ef1, 5 ef1",
        "T|1 1 1",
        "T|cd4 cd4 cd4 cd4",
        "T|1 1 1 1",
        "T|cd4 5a7 cd4 2",
        "T|cd4 5a7, cd4 5a7, cd4 5a7",
        "T|1 1 1",
        "T|5 5 5 5",
        "T|1 1 1 1",
        "T|5 ef1 5 2",
        "T|5 ef1, 5 ef1, 5 ef1",
        "T|1 1 1",
        "T|cd4 cd4 cd4 cd4",
        "T|1 1 1 1",
        "T|cd4 5a7 cd4 2",
        "T|cd4 5a7, cd4 5a7, cd4 5a7",
        "T|1 1 1",
    ];
    let src = include_str!("class_type_param_bits_open_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §23.9: `cfg::p` names a static property of the class `cfg` where a
/// variable `cfg` of another class is visible, and `cfg.p` the variable's. The
/// values are Verilator 5.046's.
#[test]
fn class_type_param_bits_scope_operator() {
    let expected = [
        "T|module 1 100, 3 100",
        "T|module 4 4 1",
        "T|method 7 4, 7 4",
    ];
    let src = include_str!("class_type_param_bits_scope_operator.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.15, §8.25: a bit of an element of `super.s`, where the class has a
/// static array `s` of its own, is laid out by the base class's declaration
/// in the specialization extended (§7.4.1). The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_super_elements() {
    let expected = [
        "T|fixed 111111 004 004 004 200 004000 004",
        "T|param 111111 004 004 004 200 004000 004",
        "T|fixed 111111 020 020 020 040 020000 020",
        "T|param 111111 020 020 020 040 020000 020",
        "T|fixed 111111 100 100 100 008 100000 100",
        "T|param 111111 100 100 100 008 100000 100",
        "T|fixed 111111 800 800 800 001 800000 800",
        "T|param 111111 800 800 800 001 800000 800",
    ];
    let src = include_str!("class_type_param_bits_super_elements.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25, §13.4.3: a call of a function as an argument of the enclosing
/// class sizes the object's variables, results, collection elements and what an
/// expression makes of them, also when its value is the default's, and leaves the
/// types that other parameters size alone. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_function_outer() {
    let expected = [
        "T|known 0 ff, bc bc",
        "T|wide 0123456789abcdeffedcba9876543210 0123456789abcdeffedcba9876543210 0123456789abcdeffedcba9876543210",
        "T|bound 44 2, 2 100",
        "T|bound 2 100",
        "T|bits 4 900 800 800",
        "T|same 0 1 ff f",
        "T|same 0 0001 8",
        "T|other 0 1 3ffff 1ff",
        "T|other 0 000000000 18",
    ];
    let src = include_str!("class_type_param_bits_function_outer.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25, §11.2.1, §27.4: an argument of the enclosing class is any constant
/// expression, evaluated in the instance, generate block or class of the
/// declaration. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_outer_arguments() {
    let expected = [
        "T|class 7 7",
        "T|class 15 15",
        "T|own function 14 14 14 14",
        "T|package function 23 23 23 23",
        "T|class function 11 11 11 11",
        "T|bits of a type 13 13 13 13",
        "T|bits of a signal 11 11 11 11",
        "T|array query 12 12 12 12",
        "T|member 12 12 12 12",
        "T|element 11 11 11 11",
        "T|enum name 11 11 11 11",
        "T|bits in an interface 7 7 7 7",
        "T|bits of a port 10 10 10 10",
        "T|clog2 10 10 10 10",
        "T|own function 15 15 15 15",
        "T|package function 24 24 24 24",
        "T|class function 12 12 12 12",
        "T|bits of a type 14 14 14 14",
        "T|bits of a signal 12 12 12 12",
        "T|array query 13 13 13 13",
        "T|member 13 13 13 13",
        "T|element 12 12 12 12",
        "T|enum name 11 11 11 11",
        "T|bits in an interface 9 9 9 9",
        "T|bits of a port 11 11 11 11",
        "T|clog2 11 11 11 11",
        "T|genvar 10 10 10 10",
        "T|localparam 13 13 13 13",
        "T|call with a genvar 23 23 23 23",
        "T|genvar 11 11 11 11",
        "T|localparam 14 14 14 14",
        "T|call with a genvar 24 24 24 24",
        "T|genvar 11 11 11 11",
        "T|localparam 14 14 14 14",
        "T|call with a genvar 25 25 25 25",
        "T|genvar 12 12 12 12",
        "T|localparam 15 15 15 15",
        "T|call with a genvar 26 26 26 26",
    ];
    let src = include_str!("class_type_param_bits_outer_arguments.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §20.6.2, §20.7: the size of an input port as an argument of the
/// enclosing class, in two instances. A value that fits its type reads back
/// unchanged. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_outer_port_width() {
    let expected = [
        "T|d 1e 1e 1e",
        "T|e 25 25 25",
        "T|d 3fe 3fe 3fe",
        "T|e 405 405 405",
    ];
    let src = include_str!("class_type_param_bits_outer_port_width.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §10.7: an element of a local array of a type parameter has the width,
/// sign and value set of the type bound to it; a string, a real or an unpacked
/// struct stays whole. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_local_arrays() {
    let expected = [
        "T|byte 44 -1 44 44 16",
        "T|byte 45 46",
        "T|five_t 12 -1 12 12 10",
        "T|five_t 13 14",
        "T|logic [6:0] 44 127 44 44 14",
        "T|logic [6:0] 45 46",
        "T|pair_t 44 255 44 44 16",
        "T|pair_t 45 46",
        "T|int unsigned 300 4294967295 300 300 64",
        "T|int unsigned 301 302",
        "T|longint 300 -1 300 300 128",
        "T|longint 301 302",
        "T|logic [99:0] 300 1267650600228229401496703205375 300 300 200",
        "T|logic [99:0] 301 302",
        "T|keep text 2.50 7 seven",
    ];
    let src = include_str!("class_type_param_bits_local_arrays.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §8.25: a packed range sized by `$bits` of a typedef of the class or
/// of its base, or of a vector that a parameter sizes, has the size of each
/// specialization, and one of the module's typedef that of the instance. The
/// values are Verilator 5.046's.
#[test]
fn class_type_param_bits_typedef_ranges() {
    let expected = [
        "T|bits 13 32 12 32 24 25 24",
        "T|full 1fff ffffffff fff ffffffff ffffff 1ffffff fff fff ffffff",
        "T|vector ffffff 1fff 1fff",
        "T|fits 5 6 7 9 11 12",
        "T|bits 6 8 5 8 10 11 10",
        "T|full 3f ff 1f ff 3ff 7ff 1f 1f 3ff",
        "T|vector 3ff 3f 3f",
        "T|fits 5 6 7 9 11 12",
        "T|bits 5 12 4 12 8 9 8",
        "T|full 1f fff f fff ff 1ff f f ff",
        "T|vector ff 1f 1f",
        "T|fits 5 6 7 9 11 12",
        "T|module 7f 7",
        "T|module 3ff 10",
    ];
    let src = include_str!("class_type_param_bits_typedef_ranges.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25, §13.4.3, §23.9: a name in an argument of the enclosing class is
/// that of the declaration's own scope, also a constant whose value is first
/// known when the simulation starts, and a string stays a string. The values
/// are Verilator 5.046's, with the argument written without `C #(..)::`.
#[test]
fn class_type_param_bits_outer_names() {
    let expected = [
        "T|late 6 3f",
        "T|later 12 fff",
        "T|reads_late 7 7f",
        "T|call 12 fff",
        "T|imported 7 7f",
        "T|function abc 3 1",
        "T|literal abc 3 2",
        "T|concatenation abcd 4 1",
        "T|late in a block 6 3f",
        "T|late in a loop 6 3f",
        "T|both 1 8 ff",
        "T|both 2 9 1ff",
        "T|late in a class 6 3f",
        "T|reads_late in a class 7 7f",
        "T|bits 10 3ff",
        "T|of 12 fff",
        "T|nested 22 3fffff",
        "T|bits 11 7ff",
        "T|of 13 1fff",
        "T|nested 24 ffffff",
    ];
    let src = include_str!("class_type_param_bits_outer_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §23.9, §27.4: a genvar in an argument of the enclosing class has the value of
/// its own iteration, in nested loops, in typedefs and for collections, unless
/// a constant of an inner block hides it. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_outer_genvars() {
    let expected = [
        "T|plain 8 ff",
        "T|sum 28 fffffff",
        "T|queue 8 ff",
        "T|row 8 ff",
        "T|plain 9 1ff",
        "T|sum 29 1fffffff",
        "T|queue 9 1ff",
        "T|row 9 1ff",
        "T|localparam 23 7fffff",
        "T|hidden 9 1ff",
        "T|hidden 9 1ff",
        "T|plain 8 ff",
        "T|sum 48 00ffffffffff",
        "T|queue 8 ff",
        "T|row 8 ff",
        "T|plain 9 1ff",
        "T|sum 49 000ffffffffff",
        "T|queue 9 1ff",
        "T|row 9 1ff",
        "T|localparam 23 7fffff",
        "T|hidden 9 1ff",
        "T|hidden 9 1ff",
        "T|both 5 1f",
        "T|call 5 1f",
        "T|first 1 1",
        "T|both 6 3f",
        "T|call 6 3f",
        "T|first 1 1",
        "T|both 9 1ff",
        "T|call 9 1ff",
        "T|first 2 3",
        "T|both 10 3ff",
        "T|call 10 3ff",
        "T|first 2 3",
        "T|down 6 3f",
        "T|down 5 1f",
        "T|down 4 f",
    ];
    let src = include_str!("class_type_param_bits_outer_genvars.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.9: a packed range sized by `$bits` of a type of the class and by a
/// constant has that of the class's package or instance, also where another
/// scope has a class of the same name.
#[test]
fn class_type_param_bits_range_scopes() {
    let expected = [
        "T|pa, 12 fff 7fff",
        "T|pb, 12 1fff 3ffff",
        "T|pa, default f 7f",
        "T|pb, default 1f 3ff",
        "T|instance, 12 15 36 16 7fff fffffffff ffff",
        "T|instance, default 7 12 16 7f fff ffff",
        "T|instance, 12 17 60 16 1ffff fffffffffffffff ffff",
        "T|instance, default 9 20 16 1ff fffff ffff",
    ];
    let src = include_str!("class_type_param_bits_range_scopes.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §8.25, §10.7: where an argument of the enclosing class has no value,
/// an element has the default's width as a scalar has, and so has a type named
/// through another class. The values are Verilator 5.046's for the default.
#[test]
fn class_type_param_bits_open_elements() {
    let expected = [
        "T|local c c c c c c 1c 1c",
        "T|member c c c c c c c",
        "T|bits 4 4 4 4",
    ];
    let src = include_str!("class_type_param_bits_open_elements.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.9, §26.3, §27.6: a packed range sized by `$bits` of a type of the
/// class and by an imported constant, one of the compilation unit, of a
/// generate block or of a structure or an array, or by a function, has the size
/// of the specialization. A constant of that name in a child instance or in a
/// block beside the class doesn't count.
#[test]
fn class_type_param_bits_range_constants() {
    let expected = [
        "T|function 13 12",
        "T|top 17",
        "T|unit 15 14",
        "T|package 19",
        "T|instance 15 7",
        "T|import 15 7",
        "T|enum 14 6",
        "T|field 18 10",
        "T|element 17 9",
        "T|bit 13 5",
        "T|ones 15",
        "T|block 16",
        "T|instance 18 10",
        "T|import 15 7",
        "T|enum 14 6",
        "T|field 18 10",
        "T|element 17 9",
        "T|bit 13 5",
        "T|ones 18",
        "T|block 19",
        "T|wildcard 20 14",
    ];
    let src = include_str!("class_type_param_bits_range_constants.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §20.6.2, §20.7, §6.24.1, §23.9: a type query of a constant in such a range
/// reads the type of the constant (`$bits(K)` of 8 bits is 8), and a size cast
/// (`M'(35)`) its value. A property hides a constant of its name.
#[test]
fn class_type_param_bits_range_queries() {
    let expected = [
        "T|properties 15 24 16",
        "T|inherited 21 18",
        "T|left 14",
        "T|bits 19 44 20 20",
        "T|parts 23 15 76 44",
        "T|values 18 112 19",
        "T|expressions 27 20 33",
        "T|casts 17 15",
        "T|queries 19 19 43 16 11 16 14",
        "T|arrays 14 15 16",
        "T|ones 19 23 19",
        "T|bits 19 44 20 20",
        "T|parts 23 15 76 44",
        "T|values 18 112 19",
        "T|expressions 27 20 33",
        "T|casts 21 47",
        "T|queries 19 19 43 16 11 16 14",
        "T|arrays 14 15 16",
        "T|ones 19 23 19",
    ];
    let src = include_str!("class_type_param_bits_range_queries.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §5.7.1, §7.4.2, §8.25: an element of a constant array in such a range has the
/// index that its based literal, its negative number or its constant names. The
/// values are Verilator 5.046's.
#[test]
fn class_type_param_bits_range_elements() {
    let expected = [
        "T|based 10 4 2 7 9",
        "T|named 10 9 11 10 4",
        "T|bounds 5 6 6 6",
        "T|bits 8 32 2 1",
        "T|based 10 4 2 7 9",
        "T|named 10 9 11 10 4",
        "T|bounds 5 6 6 6",
        "T|bits 8 32 2 1",
        "T|ones 22 16",
    ];
    let src = include_str!("class_type_param_bits_range_elements.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §11.6.1, §11.8.2, §6.20.2, §8.25: a constant in such a range has its declared
/// width and sign: an operand that nothing else sizes is cut to its own width
/// (`$clog2(Q + 3'd2)` of a 3-bit 7 is 0), and one in an expression has the width
/// and the sign of that (`P ** 4`). The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_range_values() {
    let expected = [
        "T|concatenation 4 9 1 255 3 10 3 10 9",
        "T|operand 1 2 3 4 4 12",
        "T|sign 13 17 1 13 17 15 10 14 3",
        "T|context 16 49 9 16 9 7 32 32",
        "T|compare 1 3 3 3 3 1 1 3",
        "T|wide 3 70 11 2 2 3 3 2",
        "T|select 3 6 4 16 50 3",
        "T|concatenation 4 9 1 255 3 10 3 10 9",
        "T|operand 1 2 3 4 4 4",
        "T|sign 13 17 1 13 17 15 2 14 3",
        "T|context 16 49 9 16 9 7 32 49",
        "T|compare 1 3 3 3 3 1 1 1",
        "T|wide 3 70 11 2 2 3 3 2",
        "T|select 3 6 4 16 50 3",
    ];
    let src = include_str!("class_type_param_bits_range_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §11.4.10, §11.8.1, §11.8.2, §8.25: in such a range the number of bits to shift
/// by is unsigned (`1 << 1'sd1` is 2), and a signed constant is extended with zeros
/// beside an operand that is unsigned, with a name of the class or without. A
/// vector class argument reads them so too. The values are Verilator 5.046's.
#[test]
fn class_type_param_bits_range_signs() {
    let expected = [
        "T|shift 2 1 2 4 4 2 12",
        "T|one bit 14 14 13 8 14",
        "T|bits 13 13 19 13 13",
        "T|names 18 16 15 25 25 17 17",
        "T|signed 17 21 29 29 13 13 23",
        "T|nested 26 13 13 3 7 7 2",
        "T|argument 15 27 27 39 1",
        "T|shift 2 1 2 4 4 2 5",
        "T|one bit 14 14 13 8 14",
        "T|bits 14 14 12 14 13",
        "T|names 19 16 16 18 18 18 18",
        "T|signed 18 20 22 22 22 14 23",
        "T|nested 26 14 14 3 7 7 2",
        "T|argument 8 20 20 40 1",
        "T|module 3 31 32",
        "T|top 20 52 13",
    ];
    let src = include_str!("class_type_param_bits_range_signs.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §8.25, §11.6.1, §11.8.2: so has a constant in the bounds of a vector
/// that is a class argument or the default of a type parameter: the values of
/// the type were cut to fewer bits. They are Verilator 5.046's.
#[test]
fn class_type_param_bits_argument_values() {
    let expected = [
        "T|argument deff 1eff deff 0deff 1eff eff",
        "T|argument bits 16 13 16 17 14 12",
        "T|default deff 1eff deff 0deff 1eff",
        "T|default bits 16 13 16 17 14",
        "T|inside 4deff deff 4deff cdeff 0deff 5eff",
        "T|inside bits 19 16 19 20 17 15",
    ];
    let src = include_str!("class_type_param_bits_argument_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.2, §7.4.2, §8.25, §23.9: a value that fits a vector class argument keeps its
/// bits where an element or a member of a constant sizes the vector, also in a
/// class of a module instance, an interface or a package. There the bound read 0
/// for it. The lines but `fits` have the exact sizes, Verilator 5.046's.
#[test]
fn class_type_param_bits_argument_places() {
    let expected = [
        "T|module 3 element 000000000000321f 00000a987654321f 000000000000121f 000000000004321f",
        "T|module 3 member 000000000000321f 000000987654321f 000000000000121f",
        "T|module 3 other 000000000000321f 000000000000001f 000000000014321f",
        "T|module 3 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
        "T|module 9 element 001cba987654321f 00000a987654321f 000000000004321f 000000000004321f",
        "T|module 9 member 001cba987654321f 000000987654321f 000000000004321f",
        "T|module 9 other 000000000000321f 000000000000121f 000000000054321f",
        "T|module 9 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
        "T|interface 3 element 000000000000321f 00000a987654321f 000000000000121f 000000000004321f",
        "T|interface 3 member 000000000000321f 000000987654321f 000000000000121f",
        "T|interface 3 other 000000000000321f 000000000000001f 000000000014321f",
        "T|interface 3 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
        "T|interface 9 element 001cba987654321f 00000a987654321f 000000000004321f 000000000004321f",
        "T|interface 9 member 001cba987654321f 000000987654321f 000000000004321f",
        "T|interface 9 other 000000000000321f 000000000000121f 000000000054321f",
        "T|interface 9 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
        "T|package 3 element 000000000000321f 00000a987654321f 000000000000121f 000000000004321f",
        "T|package 3 member 000000000000321f 000000987654321f 000000000000121f",
        "T|package 3 other 000000000000321f 000000000000001f 000000000014321f",
        "T|package 3 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
        "T|package 9 element 001cba987654321f 00000a987654321f 000000000004321f 000000000004321f",
        "T|package 9 member 001cba987654321f 000000987654321f 000000000004321f",
        "T|package 9 other 000000000000321f 000000000000121f 000000000054321f",
        "T|package 9 fits 0000000000001fff 0000000fffffffff 000000000007ffff 000000000007ffff 000000000007ffff 000000000000ffff 00000000000003ff 0000000000ffffff",
    ];
    let src = include_str!("class_type_param_bits_argument_places.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.23, §13.5.4, §20.6.2, §8.25: so does one with a type query or a function call
/// in the bound, and `$bits` of an array typedef counts the elements. The `calls`
/// are values that fit, the others are Verilator 5.046's.
#[test]
fn class_type_param_bits_argument_queries() {
    let expected = [
        "T|module 3 calls 0000000000003fff 00000000000001ff 00000000000000ff 000000000000ffff 23",
        "T|module 9 calls 0000000000003fff 00000000000001ff 00000000000000ff 000000000000ffff 29",
        "T|queries 3 128 128 5 000000000000021f 000000000004321f fedcba987654321f",
        "T|queries 9 32 32 11 000000000014321f 000000000254321f 000000000054321f",
        "T|queries 20 36 36 22 00000a987654321f 000000187654321f 000000000000321f",
        "T|package 3 calls 0000000000003fff 00000000000001ff 00000000000000ff 000000000000ffff 23",
        "T|package 9 calls 0000000000003fff 00000000000001ff 00000000000000ff 000000000000ffff 29",
    ];
    let src = include_str!("class_type_param_bits_argument_queries.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.2, §8.25, §13.5, §23.9: an actual that fits a method formal keeps its bits
/// where `$bits` of a class type and an element, a member or a constant of the
/// module instance, the interface or the package size the formal. The formal had
/// the bits for 0, or for another module's constant of the name.
#[test]
fn class_type_param_bits_formal_places() {
    let expected = [
        "T|module functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|module static 000000000002abcd 000000000002abcd",
        "T|module tasks 000000000002abcd 000000000002abcd",
        "T|module static task 000000000002abcd",
        "T|module functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|module static 000000000002abcd 000000000002abcd",
        "T|module tasks 000000000002abcd 000000000002abcd",
        "T|module static task 000000000002abcd",
        "T|interface functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|interface static 000000000002abcd 000000000002abcd",
        "T|interface tasks 000000000002abcd 000000000002abcd",
        "T|interface static task 000000000002abcd",
        "T|interface functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|interface static 000000000002abcd 000000000002abcd",
        "T|interface tasks 000000000002abcd 000000000002abcd",
        "T|interface static task 000000000002abcd",
        "T|package functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|package static 000000000002abcd 000000000002abcd",
        "T|package tasks 000000000002abcd 000000000002abcd",
        "T|package static task 000000000002abcd",
        "T|package functions 000000000002abcd 000000000002abcd 000000000002abcd 000000000000abcd 000000000002abcd",
        "T|package static 000000000002abcd 000000000002abcd",
        "T|package tasks 000000000002abcd 000000000002abcd",
        "T|package static task 000000000002abcd",
    ];
    let src = include_str!("class_type_param_bits_formal_places.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §26.3, §26.6: packages that import each other, or themselves, don't end the
/// run where such a range has a name that none of them declares. A constant
/// that an imported package doesn't export is not visible.
#[test]
fn class_type_param_bits_range_imports() {
    let expected = [
        "T|two 18 14",
        "T|three 18 21",
        "T|itself 18 19",
        "T|exported 18 23",
    ];
    let src = include_str!("class_type_param_bits_range_imports.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.10, §8.25, §11.4.12.1: a local of a static method declared with a type
/// parameter has the width, sign and value set of the type that the call's
/// specialization binds, in the interpreted calls and in the compiled ones
/// that follow them.
#[test]
fn class_type_param_bits_static_locals() {
    let expected = [
        "T|0 00000000f212 000000076549 000000076549 000076543b2a 000000fc65b2 000000076549 000076535e63 000000076549",
        "T|0 010000000012 000000000549 000000000549 00000000542a 00000000b9b2 000000000549 000000005163 000000000549",
        "T|0 00fffffff212 0dcba9876549 0dcba9876549 546e5d4c3b2a d6c5f92c65b2 0dcba9876549 59a5f4cb5e63 0dcba9876549",
        "T|0 010000000012 000000000549 000000000549 00000000542a 00000000b9b2 000000000549 000000005163 000000000549",
        "T|0 000000000212 000000006549 000000006549 00000032a32a 0000000d85b2 000000006549 00000032c663 000000006549",
        "T|0 010000000012 000000000149 000000000149 00000000028a 000000002cee 000000000149 0000000003c3 000000000149",
        "T|0 000000076549 000000076549 00000000542a 000000000149 000000000549 000000000149 000000000549 000000876549",
        "T|0 000000000499 000000005499 000000000149 000000000049 000000007654 010000000654 0000765ba073 000000005973",
        "T|39 00000000f212 000000076549 000000076549 000076543b2a 000000fc65b2 000000076549 000076535e63 000000076549",
        "T|39 010000000012 000000000549 000000000549 00000000542a 00000000b9b2 000000000549 000000005163 000000000549",
        "T|39 00fffffff212 0dcba9876549 0dcba9876549 546e5d4c3b2a d6c5f92c65b2 0dcba9876549 59a5f4cb5e63 0dcba9876549",
        "T|39 010000000012 000000000549 000000000549 00000000542a 00000000b9b2 000000000549 000000005163 000000000549",
        "T|39 000000000212 000000006549 000000006549 00000032a32a 0000000d85b2 000000006549 00000032c663 000000006549",
        "T|39 010000000012 000000000149 000000000149 00000000028a 000000002cee 000000000149 0000000003c3 000000000149",
        "T|39 000000076549 000000076549 00000000542a 000000000149 000000000549 000000000149 000000000549 000000876549",
        "T|39 000000000499 000000005499 000000000149 000000000049 000000007654 010000000654 0000765ba073 000000005973",
        "T|39 00000000000000000000000000000000000000001 000000001 xxxxxxxxxxxxxxxx1",
    ];
    let src = include_str!("class_type_param_bits_static_locals.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §11.6.1, §13.4.1: a result typed by a type parameter, or sized by a
/// parameter or by `$bits(T)`, has the width and sign of the specialization,
/// and `return a + b;` is evaluated at that width.
#[test]
fn class_type_param_bits_results() {
    let expected = [
        "T|l16 0 bb97 bb97 bb97 ffff 0bb97 97 1b7 f0a7 | bb97 bb97 32f0 32f0 97 0bb97 1 6520",
        "T|l40 0 217edcbb97 217edcbb97 217edcbb96 ffffffffff 1217edcbb97 17edcbb97 3923455b7 1eca865e0888888a7 | 217edcbb97 217edcbb97 98f65432f0 98f65432f0 17edcbb97 1217edcbb97 0 2066356600",
        "T|lint 0 876543217edcbb97 876543217edcbb97 876543217edcbb96 ffffffffffffffff 1876543217edcbb97 876543217edcbb97 189abcdef923455b7 fedcba98f65432f088888888888888a7 | 876543217edcbb97 876543217edcbb97 fedcba98f65432f0 fedcba98f65432f0 876543217edcbb97 1876543217edcbb97 0 2066356600",
        "T|s6 0 17 17 16 3f 57 17 37 207 | 17 17 30 30 17 57 0 -8",
        "T|byte 0 97 97 96 ff 197 b97 05b7 2f08a7 | 97 97 f0 f0 b97 197 0 -8",
        "T|st 0 397 397 397 7ff 397 7 7 07 | 397 397 2f0 2f0 7 397 0 376",
        "T|b1 0 1 1 1 1 1 1 1 1 | 1 1 0 0 1 1 1 0",
        "T|use 0 12884901894 103079215107 96 4 90 7531eca865e0 98f65432f1f1",
        "T|l16 39 bb97 bb97 bb97 ffff 0bb97 97 1b7 f0a7 | bb97 bb97 32f0 32f0 97 0bb97 1 6520",
        "T|l40 39 217edcbb97 217edcbb97 217edcbb96 ffffffffff 1217edcbb97 17edcbb97 3923455b7 1eca865e0888888a7 | 217edcbb97 217edcbb97 98f65432f0 98f65432f0 17edcbb97 1217edcbb97 0 2066356600",
        "T|lint 39 876543217edcbb97 876543217edcbb97 876543217edcbb96 ffffffffffffffff 1876543217edcbb97 876543217edcbb97 189abcdef923455b7 fedcba98f65432f088888888888888a7 | 876543217edcbb97 876543217edcbb97 fedcba98f65432f0 fedcba98f65432f0 876543217edcbb97 1876543217edcbb97 0 2066356600",
        "T|s6 39 17 17 16 3f 57 17 37 207 | 17 17 30 30 17 57 0 -8",
        "T|byte 39 97 97 96 ff 197 b97 05b7 2f08a7 | 97 97 f0 f0 b97 197 0 -8",
        "T|st 39 397 397 397 7ff 397 7 7 07 | 397 397 2f0 2f0 7 397 0 376",
        "T|b1 39 1 1 1 1 1 1 1 1 | 1 1 0 0 1 1 1 0",
        "T|use 39 12884901894 103079215107 96 4 90 7531eca865e0 98f65432f1f1",
    ];
    let src = include_str!("class_type_param_bits_results.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §11.8.1, §13.5: an unsigned actual narrower than the signed vector
/// that a nested class binds to the type parameter of its base stays positive
/// in a formal of that type.
#[test]
fn class_type_param_bits_nested_signs() {
    let expected = [
        "T|n9 0 | 200 -5 200 | 200 200 199985 | 0 1 | 200 200 200 | -16",
        "T|m9 0 | 200 -5 200 | 200 200 199985 | 0 1 | 200 200 200 | -16",
        "T|p9 0 | 200 -5 200 | 200 200 199985 | 0 1 | 200 200 200 | -16",
        "T|n16 0 | 200 -5 200 | 200 200 199985 | 0 1 | 200 200 200 | 496",
        "T|ni 0 | 200 -5 200 | 200 200 199985 | 0 1 | 200 200 200 | 496",
        "T|nb 0 | -56 -5 -56 | -56 -56 -56015 | 1 1 | -56 -56 -56 | -16",
        "T|n9 39 | 239 -5 200 | 239 200 199985 | 0 1 | 239 239 239 | -16",
        "T|m9 39 | 239 -5 200 | 239 200 199985 | 0 1 | 239 239 239 | -16",
        "T|p9 39 | 239 -5 200 | 239 200 199985 | 0 1 | 239 239 239 | -16",
        "T|n16 39 | 239 -5 200 | 239 200 199985 | 0 1 | 239 239 239 | 496",
        "T|ni 39 | 239 -5 200 | 239 200 199985 | 0 1 | 239 239 239 | 496",
        "T|nb 39 | -17 -5 -56 | -17 -56 -56015 | 1 1 | -17 -17 -17 | -16",
    ];
    let src = include_str!("class_type_param_bits_nested_signs.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.4, §6.16, §5.7.1, §11.4.4, §11.6.1, §8.25: a bound of a class argument counts
/// the bits of a select from the declared range, `$bits` of an array typedef has all
/// elements, `'1` is 1, and strings and constants of more than 64 bits are read
/// whole. An argument or a formal whose bound isn't known cuts nothing.
#[test]
fn class_type_param_bits_whole_bounds() {
    let expected = [
        "T|3 selects 12 7 7 7 f 6",
        "T|9 selects 18 13 13 13 f 12",
        "T|8 arrays 32 16 16 6 24",
        "T|8 array arguments 16 14 24",
        "T|5 arrays 20 15 24 16 24",
        "T|5 array arguments 24 11 24",
        "T|3 fills 4 3 4",
        "T|9 fills 10 9 9",
        "T|wide_mode texts 12 4 4 12 12 12",
        "T|wide_mode text arguments 12 4 4 12 12 12",
        "T|wide_mode wide 7 12 7 10 f 4",
        "T|tide_mode texts 5 13 13 5 5 13",
        "T|tide_mode text arguments 5 13 13 5 5 13",
        "T|tide_mode wide 8 13 8 5 f 13",
        "T|ide_mode texts 6 14 14 6 6 14",
        "T|ide_mode text arguments 6 14 14 6 6 14",
        "T|ide_mode wide 9 14 6 6 f 14",
        "T|a_wide_mode texts 7 7 15 7 7 15",
        "T|a_wide_mode text arguments 7 7 15 7 7 15",
        "T|a_wide_mode wide 10 15 10 7 f 15",
        "T|wide_mode order in a package 4 4",
        "T|a_wide_mode order in a package 13 13",
    ];
    let src = include_str!("class_type_param_bits_whole_bounds.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.16, §6.20.2, §7.2, §8.13, §8.25, §13.4.3, §20.6.2, §23.9: a bound of a class
/// argument reads the constants, typedefs and functions that the class sees, with
/// their types, also when another scope has one of the same name. What isn't known
/// cuts nothing.
#[test]
fn class_type_param_bits_known_operands() {
    let expected = [
        "T|9 body constant 13",
        "T|9 order 17 17 17",
        "T|9 struct constant 16 12",
        "T|12 body constant 16",
        "T|12 order 20 20 20",
        "T|12 struct constant 19 15",
        "T|4 element in a property 6 9",
        "T|6 element in a property 8 11",
        "T|3 typedefs 8 11 11 10 8 7",
        "T|5 typedefs 8 13 13 12 10 11",
        "T|3 calls 7 8 7 10",
        "T|6 calls 10 11 10 19",
        "T|5 inherited 14 9",
        "T|7 inherited 16 11",
        "T|9 order in a typedef 17",
        "T|12 order in a typedef 20",
    ];
    let src = include_str!("class_type_param_bits_known_operands.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.16, §6.18, §7.4.1, §8.25, §11.4.12, §13.4.3, §26.3: a class argument cuts nothing
/// where elaboration gives a constant, a typedef or a type in a function another value
/// than the source. The range of a property reads constants without a type, and a
/// typedef name that packages share.
#[test]
fn class_type_param_bits_unread_names() {
    let expected = [
        "T|3 calls 8 36 14 8 7",
        "T|6 calls 11 39 17 11 10",
        "T|3 names 7 11 12 8 8 9",
        "T|8 names 12 16 17 13 13 14",
        "T|9 concatenations 17 17",
        "T|4 concatenations 12 12",
        "T|5 properties 9 9",
        "T|7 properties 11 11",
        "T|3 package typedef 8",
        "T|7 package typedef 12",
        "T|9 shared typedef name 17",
        "T|4 shared typedef name 12",
    ];
    let src = include_str!("class_type_param_bits_unread_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.23, §8.23, §8.25: a class argument cuts nothing where a class typedef has the
/// size of a type of another class with arguments.
#[test]
fn class_type_param_bits_class_queries() {
    let expected = ["T|3 11 8 12", "T|6 14 11 15"];
    let src = include_str!("class_type_param_bits_class_queries.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.19, §7.4.1: a class argument cuts nothing where a bound has a label of an enum
/// with a value that depends on bits of a constant whose range doesn't end at 0.
#[test]
fn class_type_param_bits_enum_labels() {
    let expected = [
        "T|3 in typedefs 7 8 25 9 8",
        "T|3 elsewhere 8 8 8 8 9 9",
        "T|9 in typedefs 13 14 31 15 14",
        "T|9 elsewhere 14 14 14 14 15 15",
    ];
    let src = include_str!("class_type_param_bits_enum_labels.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §7.4.1: the same for the size of a type parameter.
#[test]
fn class_type_param_bits_type_parameters() {
    let expected = [
        "T|3 module types 8 8 8 8",
        "T|9 module types 14 14 14 14",
        "T|class type 9",
    ];
    let src = include_str!("class_type_param_bits_type_parameters.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §23.9, §26.3: a bound reads the constant of the scope that its name has or is in, not
/// one of the same name elsewhere.
#[test]
fn class_type_param_bits_names_of_scopes() {
    let expected = [
        "T|3 scoped name 7 10 11",
        "T|9 scoped name 13 16 17",
        "T|3 other module 23 15",
        "T|9 other module 29 21",
        "T|3 in package 8 9 5",
        "T|9 in package 14 15 5",
    ];
    let src = include_str!("class_type_param_bits_names_of_scopes.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §11.4.10, §26.3: the ranges of the typedefs of a package count as written: a
/// shift or a comparison of integers in one doesn't hide the size, and a constant that
/// elaboration reads differently does.
#[test]
fn class_type_param_bits_package_ranges() {
    let expected = [
        "T|3 sizes 19 11 9",
        "T|3 names 8 8",
        "T|9 sizes 25 17 15",
        "T|9 names 14 14",
        "T|formal 0000ffff",
    ];
    let src = include_str!("class_type_param_bits_package_ranges.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §13.4.3: a class argument cuts nothing where a constant, a typedef or the bound itself
/// calls a function with a statement that elaboration doesn't evaluate, and has its size
/// with the functions that it does.
#[test]
fn class_type_param_bits_constant_functions() {
    let expected = [
        "T|3 sizes 11 12",
        "T|3 values 12 13 13 15 21",
        "T|9 sizes 17 18",
        "T|9 values 18 19 19 21 21",
    ];
    let src = include_str!("class_type_param_bits_constant_functions.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.10: a class argument cuts nothing where a bound has a parameter of the
/// class or the module that got another value than its source says.
#[test]
fn class_type_param_bits_given_constants() {
    let expected = [
        "T|3 module 7 8 8",
        "T|9 module 13 14 14",
        "T|class 8 8 8 8 8 8",
    ];
    let src = include_str!("class_type_param_bits_given_constants.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.23, §8.25: a constant with a member of a class sizes a class argument when
/// elaboration knows it for the arguments that it names there.
#[test]
fn class_type_param_bits_class_members() {
    let expected = [
        "T|3 19 19 11 13",
        "T|9 25 25 17 19",
        "T|3 offset 10",
        "T|9 offset 16",
    ];
    let src = include_str!("class_type_param_bits_class_members.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §13.4.3: a class argument cuts nothing where a function in a bound calls one
/// that elaboration doesn't evaluate.
#[test]
fn class_type_param_bits_nested_calls() {
    let expected = ["T|3 calls 13 13 20", "T|9 calls 19 19 20", "T|default 10"];
    let src = include_str!("class_type_param_bits_nested_calls.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §3.12.1, §7.4.1, §13.4.3: the same for the functions, typedefs, labels and variables of
/// the compilation unit, where elaboration knows less than in a module.
#[test]
fn class_type_param_bits_compilation_unit() {
    let expected = ["T|3 unit 10 9 10 11 10 8", "T|9 unit 16 15 16 17 16 8"];
    let src = include_str!("class_type_param_bits_compilation_unit.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.19, §7.4.2, §8.10, §26.3: the same for an element of a package's constant that has an
/// array type, and for a label with a function of a class.
#[test]
fn class_type_param_bits_package_elements() {
    let expected = ["T|3 11 11 11 11 11", "T|9 17 17 17 17 17"];
    let src = include_str!("class_type_param_bits_package_elements.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §8.25, §20.6.2: the same for the size of a type that a class is given, which
/// can be a typedef or a type parameter that elaboration doesn't read.
#[test]
fn class_type_param_bits_size_constants() {
    let expected = [
        "T|module 6 6 6 6 6",
        "T|class bound 6 6 6 6 6 6",
        "T|class constant 6 6 6 6 6 6",
    ];
    let src = include_str!("class_type_param_bits_size_constants.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §8.25, §20.6.2: the same for a typedef that a class is given, where two modules have
/// types with this name or a parameter of the class sizes it.
#[test]
fn class_type_param_bits_given_typedefs() {
    let expected = ["T|module 6 6 6", "T|6 class 6 6", "T|9 class 9 9"];
    let src = include_str!("class_type_param_bits_given_typedefs.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §8.25, §20.6.2: the same for a typedef of a class with the `$bits` of such a type
/// in its argument: an object of it keeps every bit.
#[test]
fn class_type_param_bits_typedef_arguments() {
    let expected = [
        "T|module keeps 5",
        "T|package 0 keeps 5 5 5 5 size 5",
        "T|package 6 keeps 5 11 5 5 size 11",
    ];
    let src = include_str!("class_type_param_bits_typedef_arguments.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §8.25: a type that elaboration has right cuts a value to its width in each class
/// that another one hands it on to, also where other modules have a type of its name.
#[test]
fn class_type_param_bits_handed_types() {
    let expected = [
        "T|data_t 8 8 8 8",
        "T|word_t 16 16 16 16",
        "T|odd_t 6 6 6 6",
        "T|sized_t 10 10 10 10",
        "T|class 8 16 6 6",
    ];
    let src = include_str!("class_type_param_bits_handed_types.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.3, §8.25, §11.5.1: the default of a type parameter with a constant that elaboration
/// has with another value sizes no object, but one with a parameter of the class does.
#[test]
fn class_type_param_bits_default_constants() {
    let expected = ["T|keeps 7 7 7 707", "T|own 7 10"];
    let src = include_str!("class_type_param_bits_default_constants.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §11.5.1, §23.11: the same for a parameter that a `bind` gives such a value, in a
/// module, in a generate block or in the compilation unit.
#[test]
fn class_type_param_bits_bind() {
    let expected = ["T|unit 7", "T|module 7", "T|block 7"];
    let src = include_str!("class_type_param_bits_bind.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §26.3: an imported name is the one of the package, whatever another module has
/// under this name.
#[test]
fn class_type_param_bits_imported_names() {
    let expected = ["T|each 10 11 8 12", "T|named 10 8", "T|package 11 8"];
    let src = include_str!("class_type_param_bits_imported_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.16, §11.4.4, §8.25: strings of more than 512 characters, and empty ones, have the
/// order of their first characters in the range of a property and of a class
/// argument. Verilator 5.046 gives these values.
#[test]
fn class_type_param_bits_long_texts() {
    let expected = [
        "T|default 3 4 4 4 3 4 3 empty 3 4 4 arguments 7 6 7",
        "T|zz 9 10 10 10 9 10 9 empty 9 10 10 arguments 7 6 7",
        "T|520 z 9 10 10 10 9 9 9 empty 9 10 10 arguments 7 6 7",
    ];
    let src = include_str!("class_type_param_bits_long_texts.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §11.4.4, §11.6.1, §11.8.1, §8.25: the constants beside an order in the bound of a class
/// argument keep their own size and sign, so the order is the one that the simulated
/// expression has. Verilator 5.046 gives these values.
#[test]
fn class_type_param_bits_order_constants() {
    let expected = [
        "T|package 5 unsigned 7 6 6 7 6 signed 6 7 6 6 new() 7 local 7 6",
        "T|package 5 parts 7 9 6 13 8 6 8 19 9",
        "T|package 12 unsigned 14 13 14 14 13 signed 14 13 14 14 new() 14 local 14 13",
        "T|package 12 parts 14 17 16 20 16 15 15 26 16",
        "T|module 5 unsigned 7 6 6 7 6 signed 6 7 6 6 new() 7 local 7 6",
        "T|module 5 parts 7 9 6 13 8 6 8 19 9",
        "T|module 12 unsigned 14 13 14 14 13 signed 14 13 14 14 new() 14 local 14 13",
        "T|module 12 parts 14 17 16 20 16 15 15 26 16",
    ];
    let src = include_str!("class_type_param_bits_order_constants.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §11.6.1, §11.8.1, §6.18, §8.13: the same in the argument of a typedef and of an
/// `extends`, also without an order. Verilator 5.046 gives these values.
#[test]
fn class_type_param_bits_typedef_bounds() {
    let expected = [
        "T|package 5 typedef 9 15 7 6 local 9 15 extends 9 15 7 6",
        "T|package 12 typedef 16 22 14 14 local 16 22 extends 16 22 14 14",
        "T|module 5 typedef 9 15 7 6 local 9 15 extends 9 15 7 6",
        "T|module 12 typedef 16 22 14 14 local 16 22 extends 16 22 14 14",
        "T|texts 5 typedef 7 9",
        "T|texts 12 typedef 14 16",
    ];
    let src = include_str!("class_type_param_bits_typedef_bounds.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §20.6.2, §26.3: `$bits(T)` in an object that a module, an interface or a program
/// builds is that of its `T` also where another argument is an expression over the constants
/// of a package. Verilator 5.046 gives these values.
#[test]
fn class_type_param_bits_module_args() {
    let expected = [
        "T|submodule 3: 404 404 always 505 N 6 16 4",
        "T|submodule 7: 808 808 always 909 N 6 24 8",
        "T|other package 909 N 10",
        "T|program 707 707 N 10 -5",
        "T|interface 909 505 N 6 9",
        "T|module 909 909 909 909 909 909 N 18 7 4 13 53 3",
        "T|initial 909 N 21 by name 1111 N 6 array 909 909 formal 9",
        "T|text 9 10: xy 1.00 1",
        "T|numbers 9 10: abcd 2.50 -3",
        "T|by name 5 6: q 1.00 -3",
    ];
    let src = include_str!("class_type_param_bits_module_args.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §20.6.2: `$bits(T)` in an object that class code builds with an expression as
/// another argument is that of its `T`: in a property, a constructor, a local, a static
/// method, a base class, a type handed on and a nested specialization, in a class of a
/// package and of a module. Verilator 5.046 gives these values.
#[test]
fn class_type_param_bits_class_args() {
    let expected = [
        "T|user 4: 5,4,zzzz 5,5,pd 5,6,q+5 5,1,pp 5,13,abcp",
        "T|user 9: 10,5,zzzzzzzzz 10,10,rd 10,11,q+10 10,2,rr 10,13,abcr",
        "T|static: 6,6,pabc 11,11,rabc",
        "T|outer 3: 5,4,zzzz 5,5,owd 5,1,owow 5,13,abcow",
        "T|outer 3: base 9,7,ooe handed 7,5,hi 7,4,q+2",
        "T|outer 5: 7,6,zzzzzz 7,7,kwd 7,2,kwkw 7,13,abckw",
        "T|outer 5: base 13,11,kke handed 9,7,hi 9,6,q+2",
        "T|module 4: 5,4,zzzz 5,5,md 5,6,q+5 5,13,mm",
        "T|module 12: 13,4,zzzzzzzzzzzz 13,13,nd 13,14,q+13 13,13,nn",
    ];
    let src = include_str!("class_type_param_bits_class_args.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.9: a call and a concatenation inside a type argument have their value where
/// they are written, also when another class with an own `W` hands the type on. Verilator
/// 5.046 gives these values.
#[test]
fn class_type_param_bits_nested_args() {
    let expected = [
        "T|class 3: 4q 4q 4q | 7q 7q 7q | 3pz 3pz 3pz | 5pp 5pp 5pp | 4q 4q 4q",
        "T|class 5: 6q 6q 6q | 5q 5q 5q | 5rz 5rz 5rz | 7rr 7rr 7rr | 6q 6q 6q",
        "T|module 4: 5q 5q 5q | 4q 4q 4q | 5q",
        "T|module 9: 10q 10q 10q | 5q 5q 5q | 10q",
    ];
    let src = include_str!("class_type_param_bits_nested_args.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.9, §8.25: objects with equal arguments share their statics, whatever spells the
/// arguments and the defaults left out, and those with other arguments don't. Verilator
/// 5.046 gives these values.
#[test]
fn class_type_param_statics() {
    let expected = [
        "T|text 4: 2 3 2 2 2 local 3 static 2 2",
        "T|text 9: 1 2 1 1 1 local 2 static 1 1",
        "T|text 4: 2 4 2 2 2 local 4 static 2 2",
        "T|int 4: 2 3 2 2 2 local 3 static 2 2",
        "T|int 9: 1 2 1 1 1 local 2 static 1 1",
        "T|int 4: 2 4 2 2 2 local 4 static 2 2",
        "T|joined 4: 2 3 2 local 3 static 2 2",
        "T|wide 4: 2 3 2 local 3 static 2 2",
        "T|joined 9: 1 2 1 local 2 static 1 1",
        "T|wide 9: 1 2 1 local 2 static 1 1",
        "T|joined 4: 2 4 2 local 4 static 2 2",
        "T|wide 4: 2 4 2 local 4 static 2 2",
        "T|module text: 3 3 3 1 static 3",
        "T|module int: 3 3 3 1 static 3",
    ];
    let src = include_str!("class_type_param_statics.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.2, §10.8, §11.6.1: an argument with a call is evaluated in the type of its
/// parameter, in class code as in a module. Verilator 5.046 evaluates it at its own size
/// (`n4(4) + 4'd12` is 0), so the rows with an `int` and a `longint` differ there.
#[test]
fn class_type_param_arg_context() {
    let expected = [
        "T|4: local 7,16,2 7,16,2 7,0,2 7,15,4",
        "T|4: 7,16,2 7,16,2 7,0,2 7,15,4",
        "T|13: local 7,25,2 7,52,2 7,1,2 7,8191,13",
        "T|13: 7,25,2 7,52,2 7,1,2 7,8191,13",
        "T|module: 7,18,1 7,2,1 pattern 5.6",
    ];
    let src = include_str!("class_type_param_arg_context.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.9, §8.12, §8.13, §8.25, §18.4, §25.9: an object keeps the statics of its
/// specialization when it is copied, handed to a base class, randomized, built by a derived
/// class or has a virtual interface. Verilator 5.046 gives these values.
#[test]
fn class_type_param_statics_objects() {
    let expected = [
        "T|new 7 7 3 2 3 | 2 2 1 2 2 | 7 7 3 1 3",
        "T|4: copy 18 18 base 18 18 4 random 18 18 derived 18 4",
        "T|7: copy 13 13 base 13 13 2 random 13 13 derived 13 2",
        "T|queue 18 18",
        "T|queue 2 2",
        "T|queue 18 18",
        "T|queue 18 18",
        "T|static 18 13 18",
    ];
    let src = include_str!("class_type_param_statics_objects.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §25.9: a type `virtual bus_if #(B)` with a type parameter of the class that writes
/// it makes a specialization for each `B`. Verilator 5.046 gives these values.
#[test]
fn class_type_param_statics_virtual_interfaces() {
    let expected = [
        "T|2 2 2 4 4 2 4 | 1 1 1 2 2 1 4 | 1 1 1 2 2 1 4",
        "T|3 1 1 1 | 4 2 2 2 | 2 1 1 1 | 2 1 1 1",
        "T|scoped 4 2 1",
    ];
    let src = include_str!("class_type_param_statics_virtual_interfaces.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §11.5.1: a type whose range names a part-select of a constant keeps its bits when a
/// class hands it on. Verilator 5.046 gives these values.
#[test]
fn class_type_param_unread_ranges() {
    let expected = [
        "T|1 a[K:0], 1 a[K:0], 1 a[K:0]",
        "T|1 a[K:0], 1 a[K:0], 1 a[K:0]",
        "T|8 8",
        "T|instance 1 1 1 1",
    ];
    let src = include_str!("class_type_param_unread_ranges.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §10.8: arguments that give a parameter one value name one specialization. Verilator
/// 5.046 compares the arguments before the assignment and counts some of them apart.
#[test]
fn class_type_param_converted_args() {
    let expected = [
        "T|b 9/5 9/5 9/5 9/5 9/5",
        "T|s 45/4 45/4 45/4 45/4",
        "T|q ffffffffffffffff/ffffffffffffffff/ffffffffff/3 ffffffffffffffff/ffffffffffffffff/ffffffffff/3 ffffffffffffffff/ffffffffffffffff/ffffffffff/3",
        "T|l 100000004/-4/2 100000004/-4/2 ffffffff00000000/-4/2 ffffffff00000000/-4/2",
        "T|made 5 5 5 5",
        "T|module 9/11 9/11 9/11 9/11 9/11 9/11",
    ];
    let src = include_str!("class_type_param_converted_args.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.25, §23.9, §27.6: a constant of a generate block that elaboration has with another
/// value sizes no argument, also where it hides one that elaboration has right.
#[test]
fn class_type_param_bits_block_names() {
    let expected = ["T|block 5 5"];
    let src = include_str!("class_type_param_bits_block_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §8.25, §23.9: an object that the declaration of a property builds has the width of
/// a typedef in the specialization that writes it, also when a class hands the type on. The
/// class that declares the typedef can be the property's, its base or the one around it.
#[test]
fn class_type_param_bits_own_typedefs() {
    let expected = [
        "T|module 6 4: 10 10 10 queue 10",
        "T|module 9 4: 13 13 13 queue 13",
        "T|module constant 4: 5 5 new() 5 local 5",
        "T|module constant 9: 10 10 new() 10 local 10",
        "T|package 8: 8 8 8 new() 8 static 8",
        "T|package 8: queue 8 8 alias 8 localparam 10",
        "T|package 6: 6 6 6 new() 6 static 6",
        "T|package 6: queue 6 6 alias 6 localparam 8",
        "T|package 40: 40 40 40 new() 40 static 40",
        "T|package 40: queue 40 40 alias 40 localparam 42",
        "T|package 10: 10 10 10 new() 10 static 10",
        "T|package 10: queue 10 10 alias 10 localparam 12",
        "T|nested 7: 7 7",
        "T|nested 13: 13 13",
        "T|base 3: 7 7 queue 7",
        "T|base 9: 13 13 queue 13",
        "T|hidden 3: 15 15",
        "T|hidden 2: 10 10",
    ];
    let src = include_str!("class_type_param_bits_own_typedefs.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.18, §8.25, §23.9: the same for an object that a method builds for a local, by its
/// initializer or by an assignment.
#[test]
fn class_type_param_bits_own_typedef_locals() {
    let expected = [
        "T|function 8: 8 8 8 8",
        "T|block 8: 8 8",
        "T|task 8: 8 8 8",
        "T|static function 8: 8 8 8",
        "T|static task 8: 8 8",
        "T|inherited 8: 12 12",
        "T|function 40: 40 40 40 40",
        "T|block 40: 40 40",
        "T|task 40: 40 40 40",
        "T|static function 40: 40 40 40",
        "T|static task 40: 40 40",
        "T|inherited 40: 12 12",
        "T|function 9: 9 9 9 9",
        "T|task 9: 9 9 9",
        "T|static function 9: 9 9 9",
        "T|inherited 9: 12 12",
        "T|module function 6: 10 10 10",
        "T|module task 6: 10 10",
        "T|module static function 6: 10 10",
        "T|module function 9: 13 13 13",
        "T|module task 9: 13 13",
        "T|module static function 9: 13 13",
    ];
    let src = include_str!("class_type_param_bits_own_typedef_locals.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.4.1, §8.25, §11.5.1: a write to an index outside the declared range of a property
/// changes no bit, also when `$bits` of a type parameter or a value parameter sizes it.
#[test]
fn class_type_param_bits_outside_range() {
    let expected = [
        "T|below 1111111 1111111 0000000 0000000",
        "T|below 111111111 111111111 000000000 000000000",
        "T|below 1111111 0000000 00000000",
        "T|ends 1111110 1111110 1000000 0000009",
        "T|ends 111111110 111111110 100000000 000000009",
        "T|ends 1111110 1000000 00000001",
        "T|at 0011110 0011110 1000011 0000009",
        "T|at 011111110 011111110 100000001 000000009",
        "T|flip 0011110 0011110 1000011 0000009",
        "T|flip 011111110 011111110 100000001 000000009",
        "T|derived 011111111 111111111 000000000 000000000",
    ];
    let src = include_str!("class_type_param_bits_outside_range.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §7.4.1, §8.25, §20.6.2, §26.3: a class argument keeps every bit where a constant sizes it
/// by `$bits` of a variable or a constant that elaboration doesn't have for it: a variable of
/// a package, in the package itself or in a module that another one instantiates, and a
/// constant with its package before it. The size of a type, of another constant and of the
/// module's own variable gives the argument its width.
#[test]
fn class_type_param_bits_variable_sizes() {
    let expected = [
        "T|package 8 32 7 9 9 8",
        "T|package sized 7 5",
        "T|module 8 32 7 9 9 8 9 5 6",
        "T|module sized 7 5 6",
        "T|top 8",
        "T|top sized 8 8",
    ];
    let src = include_str!("class_type_param_bits_variable_sizes.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.23, §7.4.1, §8.23, §8.25, §13.4.3, §20.6.2: an argument keeps every bit where a constant
/// of a class sizes it that has the size of a variable, calls a function of the class or uses
/// one of a class with arguments: in a property, a local, a nested class, another class and a
/// constant of a module that another one instantiates. The classes and constants that such a
/// module declares aren't there for elaboration either, nor is the default of a parameter
/// with such a size or a `type(v)`. Other numbers and sums of them give the argument its
/// width.
#[test]
fn class_type_param_bits_constant_places() {
    let expected = [
        "T|property 8 9 20 6",
        "T|local 8 9 20 6",
        "T|nested 8 9 20 6",
        "T|sized 9 10 9 10 9 10",
        "T|another 8 9 20 6",
        "T|another sized 9",
        "T|top 8 6",
        "T|top sized 8",
        "T|module 8 20 9 20 6 6 5",
        "T|module sized 9 9",
        "T|module constant in a class 11 11",
        "T|base 9",
    ];
    let src = include_str!("class_type_param_bits_constant_places.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §10.8, §11.6.1: the argument of a parameter is evaluated as an assignment to it: `f() + 4'd12`
/// is 16 for an `int`, not 0, also where `f` is a static method, whose call only the run can
/// evaluate. So is a default, a constant of a class and an argument that a class hands on to its
/// base. The parts with a width of their own keep it: a concatenation, a shift amount, an
/// argument of a call and both sides of a comparison. §11.8.1: the sign of a call counts for
/// the whole argument. §6.20.2: a parameter without a type or a
/// range takes the width of the argument. The values are worked out by hand: Verilator 5.046
/// reports the calls as unsupported.
#[test]
fn class_type_param_bits_argument_widths() {
    let expected = [
        "T|sum 16 17 16 16 16 20",
        "T|operators -5 -4 16 8 16 -10 12",
        "T|own width 0 15 2 0 16",
        "T|comparison 1 0 16 16 1 1 3",
        "T|sign 6 13 -2 -14",
        "T|types -1 4294967298 16 255 -5 16 16 16 1",
        "T|no type 0 4 7 4 5.5 0.0 four",
        "T|handed on 17 16 17",
        "T|default 16 17 17 18 -5",
        "T|nested 16 -5 -1 0",
        "T|property 16 -1 0 0 4",
        "T|constant 16 -1 20 1",
        "T|property handed on 16 17",
        "T|local 16 16",
        "T|new 16 0 4",
        "T|bits 16 17",
        "T|in methods 16 17 16 17",
        "T|in methods 16 251 1 16 -5 16",
        "T|in methods 17 506 0 17 -6 17",
        "T|in subclasses 17 17 16 16",
        "T|one specialization 1",
        "T|one specialization 2",
    ];
    let src = include_str!("class_type_param_bits_argument_widths.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.4, §8.25: a constant that a method reads in a loop has the value of the object's class:
/// in a class without parameters, one with them, one that extends a specialization
/// (`extends C #(7)`) or its own argument (`class G #(type T = int) extends T`), and in the
/// methods of others that a class calls while its own specialization is active. The values
/// agree with Verilator 5.046.
#[test]
fn class_type_param_bits_constant_reads() {
    let expected = [
        "T|plain 15 15 1530",
        "T|argument 48 57 506 1017",
        "T|fixed 66 66 2040 2040",
        "T|below 66 66 66 72",
        "T|mapped 57 57 1017 1017",
        "T|type 57 57 | 66 66 | 15 15 | 84 84",
        "T|two arguments 57 5826 15 1629",
        "T|called 101: 15 1530 | 48 506 | 66 66 | 57 57 | 57 57 | 66 66: 101",
        "T|called 102: 15 1530 | 48 506 | 66 66 | 57 57 | 57 57 | 66 66: 102",
        "T|statics 6 9 5 8 9",
    ];
    let src = include_str!("class_type_param_bits_constant_reads.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.13, §8.20, §8.25: a non-virtual method of `class G #(type T = plain) extends T` runs with
/// the base of the object, not that of the default type, also where both have the same names. It
/// is called from the module, from a class with a constant of that name and from a plain class,
/// through a variable, a property, a local and a variable of the class `G #(C #(8))` that holds
/// an object of a class extending it. A static of `G` stays one per specialization. The values
/// agree with Verilator 5.046.
#[test]
fn class_type_param_bits_type_base_calls() {
    let expected = [
        "T|returned 1019 1022",
        "T|methods 1019 19 38 2019 19 1057 660 | 1022 22 5022 1022 2022 1066 660 | 1025 7025 1025 1075 660 | 1005 1015 2005 550",
        "T|named 1019 101 1019 19 1057 660 | 1005 550",
        "T|variable 1019 19 1057 660",
        "T|variable 1022 5022 1022 660",
        "T|local 1019 660",
        "T|tasks 19 22 5",
        "T|static 1 2 3",
    ];
    let src = include_str!("class_type_param_bits_type_base_calls.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.13, §8.25: with `class E #(int W) extends C #(9)` as the type argument, where C and E both
/// declare J, methods of G and E read E's J, for the three kinds of caller. The values agree with
/// Verilator 5.046.
#[test]
fn class_type_param_bits_type_base_two_levels() {
    let expected = [
        "T|module 1600 600 2600",
        "T|user 1600 600 2600",
        "T|named 1600 600 2600, own 101",
    ];
    let src = include_str!("class_type_param_bits_type_base_two_levels.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.4, §8.25: a constant that a class and its base both declare has the value of `C #(16)`
/// where a method of a class that extends `C #(16)`, by name, two levels up or as its type
/// parameter, reads it first, and in the methods of C that read it later. The values agree with
/// Verilator 5.046.
#[test]
fn class_type_param_bits_constant_cells() {
    let expected = [
        "T|type 23600 23600 23600 c_s 16 5",
        "T|default with a constant 24200 24200 24200",
        "T|plain 24800 24800 24800 o_s 18 5",
        "T|two below 25400 25400 25400 m_s 19 5",
        "T|defaults 18200 18200 18200 c_s 7 5",
        "T|argument 27800 27800 27800 r_s 23 5",
        "T|again 118 121 124 127 91 139",
    ];
    let src = include_str!("class_type_param_bits_constant_cells.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §6.20.4, §8.25, §23.9: the same for classes of a module with two instances, which has cells of
/// its own in each. The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_constant_cells_instances() {
    let expected = ["T|instance 1: 480 480", "T|instance 2: 480 480"];
    let src = include_str!("class_type_param_bits_constant_cells_instances.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
}

/// §8.13, §8.25: methods of `class G #(type T = plain) extends T` and of its base, called 200
/// times each from two classes and the module. A run starts them interpreted and compiles them
/// after some calls, and both forms read the constants and call the methods of the object's own
/// base. Each line has the number of wrong values per form. Verilator 5.046 has none.
#[test]
fn class_type_param_bits_type_base_hot() {
    let expected = [
        "T|class, plain base: 0 0 0 0 0 0 0",
        "T|class, base with a parameter: 0 0 0 0 0 0 0",
        "T|class, two levels: 0 0 0 0 0 0 0",
        "T|class, default: 0 0 0 0 0 0 0",
        "T|class, derived: 0 0 0 0 0 0 0",
        "T|class, own: 0 101",
        "T|plain class, in turn: 0 0 0 0 0 0 0",
        "T|module, plain base: 0 0 0 0 0 0 0",
        "T|module, base with a parameter: 0 0 0 0 0 0 0",
    ];
    let src = include_str!("class_type_param_bits_type_base_hot.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.9, §8.20, §8.25: methods of the object of a static handle that the scope of a specialization
/// names (`pk::held #(..)::one.max(3)`), among them ones with the names of the built-in methods of
/// arrays, strings and enumerations, called from a module, a class and the class itself. The object
/// is that of the named specialization, also where the default one has none. The built-in methods
/// of a static array keep their meaning. The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_static_object() {
    let expected = [
        "T|module: 165010 165013 165010 82020 82020 82020",
        "T|module, statements: 82023 165014",
        "T|module, virtual and static: 165010 82023 82000 160043 80050",
        "T|class 16: 165010 165013 165010 165010 165010 165010 165013",
        "T|class 8: 82020 82023 82020 82020 82020 82020 82023",
        "T|class, others: 165010 165013 165000 160043 82020 82023 82000 80053",
        "T|constructor: 165013 165010 165010 82023 82020 82020",
        "T|task: 165014",
        "T|built-in: 3 15 2 1 1, 2 6",
        "T|randomize: 1 5",
        "T|derived object: 165063 165060 165065",
        "T|module, default too: 165010 165013 165010 82020 82020 82020",
        "T|module, statements, default too: 82023 165014",
        "T|module, virtual and static, default too: 165010 82023 82000 160043 80050",
        "T|class 16, default too: 165010 165013 165010 165010 165010 165010 165013",
        "T|class 8, default too: 82020 82023 82020 82020 82020 82020 82023",
        "T|class, others, default too: 165010 165013 165000 160043 82020 82023 82000 80053",
        "T|constructor, default too: 165013 165010 165010 82023 82020 82020",
        "T|task, default too: 165014",
        "T|built-in, default too: 3 15 2 1 1, 2 6",
        "T|randomize, default too: 1 5",
        "T|derived object, default too: 165063 165060 165065",
        "T|inside: 82021 82020 82020, 165011 165010 123030",
        "T|later: 0",
    ];
    let src = include_str!("class_type_param_bits_static_object.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.25: the same where the handle is null. A method that is not virtual and uses no member of the
/// object returns the values of the named specialization, whether or not the default one has an
/// object. §8.4 leaves such a call undefined.
#[test]
fn class_type_param_bits_static_null() {
    let expected = [
        "T|module: 165000 165003 165000",
        "T|unit: 160000 160003",
        "T|class: 165000 165003 165000 160003",
        "T|inside: 165001 165000 165001 82001",
        "T|static: 165000 82000",
        "T|module, default has one: 165000 165003 165000",
        "T|unit, default has one: 160000 160003",
        "T|class, default has one: 165000 165003 165000 160003",
        "T|inside, default has one: 165001 165000 165001 82001",
        "T|static, default has one: 165000 82000",
        "T|later: 0",
    ];
    let src = include_str!("class_type_param_bits_static_null.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.7, §8.9, §8.25: `new` assigned to such a handle, and to a member of its object, with the
/// arguments by name, out of order, and with the parameters of the class that runs it. The values
/// agree with Verilator 5.046.
#[test]
fn class_type_param_bits_static_target() {
    let expected = [
        "T|module, by name: 166010 166013 166020 83030",
        "T|class: 235040 235053 236060 236063 87070 87083 88090 88093",
        "T|later: 0",
    ];
    let src = include_str!("class_type_param_bits_static_target.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.13, §8.20, §8.25: `extends T` gives a specialization the methods of the
/// class that it binds, not those of the default one. Compiled callers read,
/// call through `super`, call a static method and start a task of it, and a
/// derived class hides a method that isn't virtual. The values agree with
/// Verilator 5.046.
#[test]
fn class_type_param_bits_type_base_methods() {
    let once = [
        "T|read 11 22 23 23 11 1000 22",
        "T|static 2 3 4 4 2 3 3",
        "T|bare 25 49 53 53 25 49 49",
        "T|super 11 22 23 23 11 22 22",
        "T|args 13 20 20 20 13 20 20",
        "T|default 11 15 15 15 11 15 15",
        "T|deep 84 42",
    ];
    let mut expected = once.repeat(3);
    expected.push("T|task 101 202 202");
    let src = include_str!("class_type_param_bits_type_base_methods.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §7.4.5, §8.9, §8.25: the rows of a static collection of arrays are those of
/// one specialization, also where a method selects an element of them by the
/// bare name. The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_static_rows() {
    let expected = [
        "T|object 8: 2 5 1, 9 44, 10",
        "T|object 8: 9 9",
        "T|object 8: 5 11",
        "T|object 8: 2 8 7",
        "T|object 8: 2 8 3",
        "T|object 5: 2 5 1, 6 12, 7",
        "T|object 5: 6 6",
        "T|object 5: 5 8",
        "T|object 5: 2 5 7",
        "T|object 5: 2 5 3",
        "T|apart 11 8",
        "T|static 8: 2 5 1, 9 44",
        "T|static 8: 5 8",
        "T|static 5: 2 5 1, 9 12",
        "T|static 5: 5 5",
        "T|apart 8 5",
    ];
    let src = include_str!("class_type_param_bits_static_rows.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §6.18, §8.23, §23.9: `outer_t::In #(N) c;` has the arguments that the typedef
/// `outer_t` writes, read where the typedef is, and those of the variable, read
/// where that is, also where both name `N`.
#[test]
fn class_type_param_bits_outer_typedef() {
    let expected = [
        "T|top 7 12 8, 8 12 7, 7 9",
        "T|child 5 6 8, 9 6 10, 9 12 8",
        "T|child 6 7 8, 9 7 10, 9 12 8",
    ];
    let src = include_str!("class_type_param_bits_outer_typedef.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §11.6.1, §23.9, §27.4: the bounds of a vector argument of a module's class
/// variable are as wide as the constants in them, which are those of the
/// instance, its generate block or a package. The values agree with Verilator
/// 5.046.
#[test]
fn class_type_param_bits_module_bounds() {
    let expected = [
        "T|9: 3 3, 20 20, 2 2, 6 6, 23 23, 10 10",
        "T|2 2, 10 10, 2 2",
        "T|3 3, 11 11, 3 3",
        "T|12: 6 6, 20 20, 2 2, 6 6, 20 20, 13 13",
        "T|2 2, 10 10, 2 2",
        "T|3 3, 11 11, 3 3",
    ];
    let src = include_str!("class_type_param_bits_module_bounds.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §23.9: a constant of a class hides a class and a type of the module that
/// have its name, also in the other constants of the class. The values agree
/// with Verilator 5.046.
#[test]
fn class_type_param_bits_constant_names() {
    let expected = ["T|16 -5 9 10, 17 -6 10 11", "T|9 11 8"];
    let src = include_str!("class_type_param_bits_constant_names.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §6.18, §8.23, §23.9: `typedef outer #(W + 2)::inner #(N) t;` has the
/// arguments that `W` and `N` give it in the module instance or generate block
/// of the typedef, for each way to build a `t`. Verilator 5.046 has no such
/// typedefs.
#[test]
fn class_type_param_bits_nested_typedef() {
    let expected = [
        "T|block 3189 3189 3189 3189 3189",
        "T|top 2089 2089 2089 2089 2089 2089",
        "T|child 584 584 584 584 584 584 631",
        "T|child 786 786 786 786 786 786 651",
    ];
    let src = include_str!("class_type_param_bits_nested_typedef.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §7.2.1, §8.9, §8.25: a compiled method reads a static through a handle, one
/// that is null too, from the specialization of the handle, and a local
/// structure has the size that the parameters of its own class give it. The
/// values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_compiled_methods() {
    let expected = [
        "T|first 203",
        "T|first 406",
        "T|all 44607 44609",
        "T|written 66607 66609",
        "T|plain 606",
        "T|sizes 96 6 9",
        "T|sizes 15 8 9",
    ];
    let src = include_str!("class_type_param_bits_compiled_methods.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.15, §8.20, §8.25: `super` in an `L #(L #(B0))` is the inner `L`, also
/// where that is the default specialization, which has the plain name of the
/// class. So are the calls `m()` and `this.m()` in the methods of the inner one.
/// The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_nested_super() {
    let expected = [
        "T|run 202 303 202 202",
        "T|bare 50 60 70 50",
        "T|this 50 60 70",
        "T|up 4100 5120 6140 4100",
        "T|all 121250",
        "T|run 202 303 202 202",
        "T|bare 50 60 70 50",
        "T|this 50 60 70",
        "T|up 4100 5120 6140 4100",
        "T|all 121250",
        "T|top 202 303, 4100 5120, 222 2222, 7 15",
    ];
    let src = include_str!("class_type_param_bits_nested_super.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.13, §8.25: in an `L #(L #(L #(B0, 2), 3), 4)` each `L` has its own
/// parameters, types, constants and static properties. The values agree with
/// Verilator 5.046.
#[test]
fn class_type_param_bits_nested_values() {
    let expected = [
        "T|17 123 1234 1234 115, 123 1234 1234 115, 8 1632 163264 808, 14 406 40608 210, d xy xyz dd, 3332 2464",
        "T|17 123 1234 1234 115, 123 1234 1234 115, 8 1632 163264 808, 14 406 40608 210, d xy xyz dd, 3332 2464",
    ];
    let src = include_str!("class_type_param_bits_nested_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.13, §8.25, §23.9: a method of a base class reads its own parameter where a
/// class below declares a parameter, a constant or a property of that name. The
/// values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_hidden_params() {
    let expected = [
        "T|32 48 3216 16 12 1805, 477 664 12, 30 108 6412, 33016 13006",
        "T|arg own 5.00 9.25 1ffffffa2, base plain 3.00 7.50 fffffffe",
        "T|32 48 3216 16 12 1805, 477 664 12, 30 108 6412, 33016 13006",
        "T|arg own 5.00 9.25 1ffffffa2, base plain 3.00 7.50 fffffffe",
    ];
    let src = include_str!("class_type_param_bits_hidden_params.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §6.9.1, §11.6.1: the bound `W - 1` of an unsigned `W` of 0 is -1, in the
/// arguments of a variable, a property, a typedef, a base class and a default.
/// The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_negative_bounds() {
    let expected = [
        "T|top 2 2, 3 3, 2 2, 2 2, 5 5, 3 3",
        "T|property 2 2, 4 4, 9 9",
        "T|sub 0: 2 2, 3 3, 2 2, 2 2, 2 2",
        "T|loop 0 2 2",
        "T|loop 0 1 1",
        "T|sub 10: 10 10, 4 4, 10 10, 10 10, 5 5",
        "T|loop 10 2 2",
        "T|loop 10 1 1",
    ];
    let src = include_str!("class_type_param_bits_negative_bounds.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.8, §8.25: `T ch = new` in a class that extends its parameter `T` builds an
/// object of the type given for it: a variable, a property, a static one, an
/// element of an array, and one of an object that a module has. The values agree
/// with Verilator 5.046.
#[test]
fn class_type_param_bits_object_types() {
    let expected = [
        "T|0 0: 77 77 77 77 77 77 77 77 77 20 pl 4 34",
        "T|0 1: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|0 2: 60 60 60 60 60 60 60 60 60 40 six 8 36",
        "T|0 3: 10 10 10 10 10 10 10 10 10 10 o 2 33",
        "T|0 4: 154 154 154 154 154 154 154 154 154 60 mid 12 38",
        "T|0 5: 154 154 154 154 154 154 154 154 154 60 mid 12 38",
        "T|0 6: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|0 7: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|0 8: 77 77 77 77 77 77 77 77 77 80 pl 16 40",
        "T|0 9: 77 77 77 77 77 77 77 77 77 30 pl 6 35",
        "T|0 10: 64 64 64 64 64 64 64 64 64 60 mid 12 38",
        "T|0 11: 77 124",
        "T|0 12: 77 124 77",
        "T|0 13: 124 124 77, 77 77 124, 77",
        "T|40 0: 77 77 77 77 77 77 77 77 77 20 pl 4 34",
        "T|40 1: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|40 2: 60 60 60 60 60 60 60 60 60 40 six 8 36",
        "T|40 3: 10 10 10 10 10 10 10 10 10 10 o 2 33",
        "T|40 4: 154 154 154 154 154 154 154 154 154 60 mid 12 38",
        "T|40 5: 154 154 154 154 154 154 154 154 154 60 mid 12 38",
        "T|40 6: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|40 7: 124 124 124 124 124 124 124 124 124 30 mid 6 35",
        "T|40 8: 77 77 77 77 77 77 77 77 77 80 pl 16 40",
        "T|40 9: 77 77 77 77 77 77 77 77 77 30 pl 6 35",
        "T|40 10: 64 64 64 64 64 64 64 64 64 60 mid 12 38",
        "T|40 11: 77 124",
        "T|40 12: 77 124 77",
        "T|40 13: 124 124 77, 77 77 124, 77",
        "T|mod 77 124 77 77 124",
    ];
    let src = include_str!("class_type_param_bits_object_types.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.13, §8.25: a base that is several `extends T` below the class of the
/// object has the parameters given for it, also from an `extends X #(G #(A + 1))`.
/// So do its constants, properties and their initial values. The values agree
/// with Verilator 5.046.
#[test]
fn class_type_param_bits_base_levels() {
    let expected = [
        "T|0: 60 6 18 6 6|a a 16 1.00,3,4|6 6 6 1",
        "T|1: 70 7 21 7 7|b b 32 3.00,3,4,5|7 7 7 1",
        "T|2: 80 8 24 8 8|c c 64 3.00,3|8 8 8 1",
        "T|3: 30 3 9 3 3|g g 8 3.00,1,1|3 3 3 1",
        "T|4: 90 9 27 9 9|d d 32 5.00,1,1|9 9 9 1",
        "T|5: 50 5 15 5 5|y y 16 3.00,2,1|5 5 5 1",
        "T|6: 110 11 33 11 11|k k 32 3.00,10|11 11 11 1",
        "T|7: 220 22 66 22 22|l l 16 3.00,-20,-10|22 22 22 1",
        "T|8: 120 12 36 12 12|nn nn 8 3.00,12,12|12 12 12 1",
        "T|9: 160 16 48 16 16|k k 6 3.00,15|16 16 16 1",
        "T|10: 5 6 6 6 1|20 21 21 21 1",
        "T|11: 60 6 18 6 6|a a 16 1.00|4",
        "T|0: 60 6 18 6 6|a a 16 1.00,3,4|6 6 6 1",
        "T|1: 70 7 21 7 7|b b 32 3.00,3,4,5|7 7 7 1",
        "T|2: 80 8 24 8 8|c c 64 3.00,3|8 8 8 1",
        "T|3: 30 3 9 3 3|g g 8 3.00,1,1|3 3 3 1",
        "T|4: 90 9 27 9 9|d d 32 5.00,1,1|9 9 9 1",
        "T|5: 50 5 15 5 5|y y 16 3.00,2,1|5 5 5 1",
        "T|6: 110 11 33 11 11|k k 32 3.00,10|11 11 11 1",
        "T|7: 220 22 66 22 22|l l 16 3.00,-20,-10|22 22 22 1",
        "T|8: 120 12 36 12 12|nn nn 8 3.00,12,12|12 12 12 1",
        "T|9: 160 16 48 16 16|k k 6 3.00,15|16 16 16 1",
        "T|10: 5 6 6 6 1|20 21 21 21 1",
        "T|11: 60 6 18 6 6|a a 16 1.00|4",
    ];
    let src = include_str!("class_type_param_bits_base_levels.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.14, §8.25: a class `N` over another `N` has the properties twice in one
/// object. Each has the parameters of its own level, in the initial value, in a
/// `new` of a handle and in the constructor's body, and a handle reads and writes
/// the one of its own type. The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_level_values() {
    let expected = [
        "T|0: 6 6 60 s6|6 6 60 s6|6 6 606",
        "T|1: 5 5 50 s5|5 5",
        "T|2: 7 7 70 s7|7 7 70 s7|7",
        "T|3: 6 6 60 s6|6",
        "T|4: 5 50 5|6 6|506",
        "T|5: 6 6 60 s6|6 6|5 50 5 5 50 s5|6",
        "T|6: 6 6|6 606 6|6 5 6 5",
        "T|7: 13 5",
        "T|8: 5 5 6|5|5 5 6",
        "T|9: 5 6 7",
        "T|0: 6 6 60 s6|6 6 60 s6|6 6 606",
        "T|1: 5 5 50 s5|5 5",
        "T|2: 7 7 70 s7|7 7 70 s7|7",
        "T|3: 6 6 60 s6|6",
        "T|4: 5 50 5|6 6|506",
        "T|5: 6 6 60 s6|6 6|5 50 5 5 50 s5|6",
        "T|6: 6 6|6 606 6|6 5 6 5",
        "T|7: 13 5",
        "T|8: 5 5 6|5|5 5 6",
        "T|9: 5 6 7",
    ];
    let src = include_str!("class_type_param_bits_level_values.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §5.7.2, §5.9, §8.25: an argument for the base stays the same string when a
/// parameter's name or a comma is in it. A real default with a sign reaches the
/// base behind a string parameter, and a whole real stays a real. The values agree
/// with Verilator 5.046, but it takes `W #(2, 3.0)` and `W #(2.0, 3)` as two.
#[test]
fn class_type_param_bits_literal_arguments() {
    let expected = [
        "T|0: K N K N 2.00 1.00 4",
        "T|1: K N K N 2.00 1.00 7",
        "T|2: (N, K) K (N, K) K 5.00 2.50 4",
        "T|3: (N, K) K (N, K) K 5.00 2.50 9",
        "T|4: N, K) N, K) 1.50 0.75 4",
        "T|5: N, K) N, K) 1.50 0.75 6",
        "T|6: p p -1.00 -0.50 7",
        "T|7: z z -7.00 -3.50 8",
        "T|8: w w -1.00 -0.50 7",
        "T|9: p p -4.00 -2.00 1",
        "T|10: p p -0.50 -0.25 4",
        "T|11: p p -3.00 -1.50 1",
        "T|12: 1.50 2.50 -2.50 1.50 2.50",
        "T|13: m m -6.00 -3.00 1",
        "T|14: m m -1.00 -0.50 1",
        "T|15: 4",
        "T|0: K N K N 2.00 1.00 4",
        "T|1: K N K N 2.00 1.00 7",
        "T|2: (N, K) K (N, K) K 5.00 2.50 4",
        "T|3: (N, K) K (N, K) K 5.00 2.50 9",
        "T|4: N, K) N, K) 1.50 0.75 4",
        "T|5: N, K) N, K) 1.50 0.75 6",
        "T|6: p p -1.00 -0.50 7",
        "T|7: z z -7.00 -3.50 8",
        "T|8: w w -1.00 -0.50 7",
        "T|9: p p -4.00 -2.00 1",
        "T|10: p p -0.50 -0.25 4",
        "T|11: p p -3.00 -1.50 1",
        "T|12: 1.50 2.50 -2.50 1.50 2.50",
        "T|13: m m -6.00 -3.00 1",
        "T|14: m m -1.00 -0.50 1",
        "T|15: 164",
    ];
    let src = include_str!("class_type_param_bits_literal_arguments.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §6.18, §8.25, §13.5: a formal `T x` keeps its elements where the type parameter is
/// bound to an array or a queue. A compiled method had one packed register for it.
/// The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_array_formals() {
    let expected = [
        "T|0: 3 606 201 203 404 406",
        "T|1: 4 10 1 3 8",
        "T|2: 2 1 0 2",
        "T|3: 12 1 8",
        "T|4: 18 1 12",
        "T|5: 605 2 1",
        "T|0: 3 723 240 242 482 484",
        "T|1: 4 244 1 42 242",
        "T|2: 41 820 0 80",
        "T|3: 129 40 86",
        "T|4: 135 40 90",
        "T|5: 722 2 2",
        "T|0: 3 72 23 25 48 50",
        "T|1: 4 478 1 81 476",
        "T|2: 80 3160 0 158",
        "T|3: 246 79 164",
        "T|4: 252 79 168",
        "T|5: 71 2 5",
    ];
    let src = include_str!("class_type_param_bits_array_formals.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §8.9, §8.14, §8.25: a static handle, and one whose type is a type parameter, sees the
/// level of its object that it is declared with, where two levels are one class.
/// The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_level_handles() {
    let expected = [
        "T|0: 5 6 5 6",
        "T|1: 5656 5656 56 5 6",
        "T|2: 5 6 5 6 5",
        "T|3: 55 66",
        "T|4: 56 65 5 6",
        "T|5: 5 6",
        "T|6: 7 8 9 9 5 6",
        "T|0: 5 6 5 6",
        "T|1: 5656 5656 56 5 6",
        "T|2: 5 6 5 6 5",
        "T|3: 55 66",
        "T|4: 56 65 5 6",
        "T|5: 5 6",
        "T|6: 7 8 9 9 5 6",
    ];
    let src = include_str!("class_type_param_bits_level_handles.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}

/// §6.20.2, §8.25, §11.3.1: an operation on a real parameter keeps its real value in the
/// arguments of a nested class, at each level. The values agree with Verilator 5.046.
#[test]
fn class_type_param_bits_nested_operations() {
    let expected = [
        "T|0: 1 5.000 5.000 1.000",
        "T|1: 1 7.000 7.000 1.000",
        "T|2: 1 7.500 7.500 1.000",
        "T|3: 8 1.333 1.333 1.000",
        "T|4: 12 2.000 2.000 1.000",
        "T|5: 1 4.000 4.000 1.000",
        "T|6: 1 -6.000 -6.000 1.000",
        "T|7: 2 5.000 5.000 1.500",
        "T|8: 2 7.000 7.000 2.500",
        "T|9: 3 4.000 4.000 7.000",
        "T|10: 3 0.500 0.500 4.000",
        "T|11: 1 1.000 1.000 2.000",
        "T|12: 0 -0.500 -0.500 0.500",
        "T|13: 1 5.000 5.000 1.000 5 1.333 1.333 4.000",
        "T|14: 1 7.000 7.000 1.000 7 2.000 2.000 6.000",
        "T|0: 1 5.000 5.000 1.000",
        "T|1: 1 7.000 7.000 1.000",
        "T|2: 1 7.500 7.500 1.000",
        "T|3: 8 1.333 1.333 1.000",
        "T|4: 12 2.000 2.000 1.000",
        "T|5: 1 4.000 4.000 1.000",
        "T|6: 1 -6.000 -6.000 1.000",
        "T|7: 2 5.000 5.000 1.500",
        "T|8: 2 7.000 7.000 2.500",
        "T|9: 3 4.000 4.000 7.000",
        "T|10: 3 0.500 0.500 4.000",
        "T|11: 1 1.000 1.000 2.000",
        "T|12: 0 -0.500 -0.500 0.500",
        "T|13: 1 5.000 5.000 1.000 5 1.333 1.333 4.000",
        "T|14: 1 7.000 7.000 1.000 7 2.000 2.000 6.000",
    ];
    let src = include_str!("class_type_param_bits_nested_operations.sv");
    assert_eq!(t_lines(src), expected);
    assert_eq!(interpreted_t_lines(src), expected);
    assert_eq!(compiled_t_lines(src), expected);
    assert_eq!(t_lines_with("XEZIM_TWO_STATE", src), expected);
}
