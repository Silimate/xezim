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
