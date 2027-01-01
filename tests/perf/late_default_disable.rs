//! §16.15: a `default disable iff` that stands after an assertion of its
//! generate block guards that assertion in place of the module's default.
//! The assertion had kept the last result of the module's guard (§16.12),
//! which holds as long as that guard's variables do, and stayed disabled
//! after its own guard had ended.
//!
//! Verilator 5.046 gives the same rows with the block's guard written out in
//! both assertions; it allows one default per module.

use super::sampled_operand_code::{design_dir, run_in};

const DESIGN: &str = include_str!("late_default_disable.sv");

#[test]
fn a_late_default_replaces_the_remembered_guard() {
    let dir = design_dir("late_default_disable", DESIGN);
    let text = run_in(&dir, &[], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    let times = |name: &str| -> Vec<&str> {
        text.lines()
            .filter_map(|l| l.strip_prefix(name)?.strip_suffix(" pass"))
            .collect()
    };
    // `b_`: the same with compiled guards.
    for module in ["a", "b"] {
        let times = |name: &str| times(&format!("{module}_{name} "));
        assert_eq!(times("top"), ["5", "25", "35"], "{text}");
        assert_eq!(times("early"), ["5", "15", "35", "45"], "{text}");
        assert_eq!(times("late"), ["5", "15", "35", "45"], "{text}");
    }
    assert!(!text.lines().any(|l| l.ends_with(" fail")), "{text}");
}
