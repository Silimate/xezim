//! §8.4, §13.4.1, §25.9: a virtual interface that a function returns reaches
//! only the target of its own assignment. Dropped (`void'(h.get())`) or only
//! compared, it was bound to the next class handle that was assigned, which
//! then named no object. A static property assigned from a call (§8.9) kept its
//! old interface. Expected values are Verilator's.
use super::spec_width_paths::{check_cli_paths, check_library};

const SRC: &str = include_str!("vif_return_dropped_or_compared.sv");

const EXPECTED: &[&str] = &[
    "T|dropped 1 7",
    "T|dropped 1 7",
    "T|dropped 1 7",
    "T|compared 1 8",
    "T|compared 1 8",
    "T|compared 1 8",
    "T|variable 2",
    "T|property 2",
    "T|static 2",
    "T|scoped 2",
    "T|no parentheses 2 2",
    "T|null 1",
    "T|output 2",
];

#[test]
fn a_dropped_or_compared_interface_binds_no_handle() {
    check_cli_paths(SRC, &[], EXPECTED);
    check_library(SRC, EXPECTED);
}

#[test]
fn a_dropped_or_compared_interface_binds_no_handle_compiled_at_once() {
    check_cli_paths(SRC, &[("XEZIM_METHOD_TIER", "0")], EXPECTED);
}

#[test]
fn a_dropped_or_compared_interface_binds_no_handle_interpreted() {
    check_cli_paths(SRC, &[("XEZIM_COMPILE_METHODS", "0")], EXPECTED);
}
