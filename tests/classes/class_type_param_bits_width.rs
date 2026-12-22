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
