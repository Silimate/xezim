//! IEEE 1800-2023 clause 26: packages.

use crate::harness::{Order, check};

// §26.3: package var local shadow
#[test]
fn c26_3_package_var_local_shadow() {
    check(
        "26.3_package_var_local_shadow",
        include_str!("sv/26.3_package_var_local_shadow.sv"),
        "rpl",
        Order::Exact,
        &["T|r1|local=99 pkg=1"],
        &[],
    );
}

// §26.3: Variables with the same name in two packages, or in a package and an importing module
#[test]
fn c26_3_package_var_name_aliasing() {
    check(
        "26.3_package_var_name_aliasing",
        include_str!("sv/26.3_package_var_name_aliasing.sv"),
        "rpv",
        Order::Exact,
        &["T|r1|pa=1 pc=50", "T|r2|pa=2 pc=50", "T|r3|pa=2 pc=7"],
        &[],
    );
}

// §26.4: package import rules
#[test]
fn c26_4_package_import_rules() {
    check(
        "c26_more",
        include_str!("sv/c26_more.sv"),
        "c26x",
        Order::Exact,
        &["T|26.3e|99 1", "T|26.4|10 3", "T|26.3f|32"],
        &[],
    );
}

// §26.3 (issue #425): an unpacked-array package localparam used through its
// package-qualified name outside the package — `pkg::LIM[3]` as an unpacked
// dimension const-folds to the element value, and a scoped scalar localparam
// still sizes a dimension (no sticky diagnostics from the speculative
// associative-index data-type parse of either spelling).
#[test]
fn c26_3_pkg_array_param_element_dim() {
    check(
        "26.3_pkg_array_param_element_dim",
        include_str!("sv/26.3_pkg_array_param_element_dim.sv"),
        "c26pad",
        Order::Exact,
        &[
            "T|26.3g|size(ctl)=8",
            "T|26.3g|size(mem)=8",
            "T|26.3g|mem[7]=5 elem=8",
        ],
        &[],
    );
}

// §26.3: a bare call or parameter in a package subroutine's body names the
// package's own declaration, ahead of a same-named one of the calling module,
// when the body runs inlined in module code: through an explicit import, a
// wildcard import, a qualified call and a call chain inside the package.
const PKG_BODY_LINES: [&str; 4] = [
    "T|0 05 | 08 42 17 36 0a 10 f8 | 08 42 17 36 0a 10 f8 | 08 42 17 36 0a 10 f8",
    "T|1 16 | 19 6c 39 27 1b 21 fe | 19 6c 39 27 1b 21 fe | 19 6c 39 27 1b 21 fe",
    "T|2 27 | 2a 0e 5b 18 30 32 fc | 2a 0e 5b 18 30 32 fc | 2a 0e 5b 18 30 32 fc",
    "T|3 38 | 3b 28 7d 09 41 43 fe | 3b 28 7d 09 41 43 fe | 3b 28 7d 09 41 43 fe",
];

#[test]
fn c26_3_pkg_body_bare_names_top() {
    check(
        "26.3_pkg_body_bare_names_top",
        include_str!("sv/26.3_pkg_body_bare_names_top.sv"),
        "top",
        Order::Exact,
        &PKG_BODY_LINES,
        &[],
    );
}

// §26.3, §26.6: the same in instances below the top, plus a function reached
// only through a package that exports it.
#[test]
fn c26_3_pkg_body_bare_names_inst() {
    let mut expected = PKG_BODY_LINES.to_vec();
    expected.extend([
        "T|e0 05 | 08 08 08",
        "T|e1 16 | 19 19 19",
        "T|e2 27 | 2a 2a 2a",
    ]);
    check(
        "26.3_pkg_body_bare_names_inst",
        include_str!("sv/26.3_pkg_body_bare_names_inst.sv"),
        "top",
        Order::Multiset,
        &expected,
        &[],
    );
}

// §26.3: an imported package function or task, inlined in module code, reads
// its package's own variables, ahead of the calling instance's or the top's
// variables of the same names.
#[test]
fn c26_3_pkg_body_own_variables() {
    check(
        "26.3_pkg_body_own_variables",
        include_str!("sv/26.3_pkg_body_own_variables.sv"),
        "top",
        Order::Exact,
        &[
            "T|1 u 8 3 14 6 2 | 8 11 33 1008 203",
            "T|1 b 8 3 14 6 | 8 11 33 z 8",
            "T|7 u 14 11 20 12 14 | 14 25 39 1014 211",
            "T|7 b 14 11 20 12 | 14 25 39 z 14",
            "T|13 u 20 15 25 18 26 | 20 35 45 1020 215",
            "T|13 b 20 15 25 18 | 20 35 45 z 20",
            "T|19 u 26 23 31 24 38 | 26 49 51 1026 223",
            "T|19 b 26 23 31 24 | 26 49 51 z 26",
            "T|25 u 75 27 38 30 50 | 75 102 57 1075 227",
            "T|25 b 75 27 38 30 | 75 102 57 z 75",
            "T|31 u 81 35 44 36 62 | 81 116 63 1081 235",
            "T|31 b 81 35 44 36 | 81 116 63 z 81",
            "T|37 u 87 39 49 42 74 | 87 126 69 1087 239",
            "T|37 b 87 39 49 42 | 87 126 69 z 87",
            "T|38 u 88 41 51 43 76 | 88 129 70 1088 241",
            "T|38 b 88 41 51 43 | 88 129 70 z 88",
            "T|39 u 89 43 52 44 78 | 89 132 71 1089 243",
            "T|39 b 89 43 52 44 | 89 132 71 z 89",
        ],
        &[],
    );
}
