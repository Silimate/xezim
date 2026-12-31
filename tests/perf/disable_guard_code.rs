//! §16.12: a `disable iff` guard with more than whole variables, constants
//! and operators is compiled at its first evaluation (`pure_code`, kind
//! `disable_guard`). It was interpreted at every pass over the clocks, since
//! nothing told that it has no effect.
//!
//! `disable_guard_code.sv` has one assertion for each form of guard. A pulse
//! between two clock edges cancels the attempts in flight; one guard changes
//! at the clock edge itself and counts by its new value. The guards with
//! `$sampled`, `triggered` and a function call stay with the interpreter. The
//! rows are those from before the change. Verilator 5.046, with `|=>` in
//! place of `##2`, reports every one of xezim's rows too. It adds the vacuous
//! passes, and four failures of attempts that a pulse between two edges has
//! cancelled.
//!
//! `disable_guard_idle.sv` counts the evaluations for 300 assertions with
//! nothing to cancel. `disable_guard_values.sv` changes one element of a
//! small array, gives a guard the value x, and has blocks whose default is of
//! another kind than the module's (§16.15).

use super::sampled_operand_code::{MODES, counter_of, design_dir, refused_of, run_in};

const GUARDS: &str = include_str!("disable_guard_code.sv");
const IDLE: &str = include_str!("disable_guard_idle.sv");
const VALUES: &str = include_str!("disable_guard_values.sv");

/// Per assertion, the times of its passes (`p`) and failures (`f`).
const ROWS: [&str; 16] = [
    "g_bit 35p 65p 75f 95p 105p 125f 135p 155p 165p 195p 215p 225f 245p 255p 275f 285p 335p 345p 365p 375f 395p 405p",
    "g_call 35p 45p 65p 75f 125f 135p 155p 165p 185p 195p 215p 245p 255p 275f 285p 305p 315p 335p 345p 375f 395p 405p",
    "g_either 65p 75f 95p 105p 125f 135p 185p 195p 215p 225f 245p 255p 275f 315p 335p 345p 365p 375f 395p 405p",
    "g_elem 35p 45p 65p 95p 105p 125f 135p 155p 165p 185p 195p 225f 245p 255p 275f 285p 305p 315p 365p 375f 395p 405p",
    "g_index 35p 45p 75f 95p 105p 125f 135p 155p 165p 215p 225f 245p 255p 275f 285p 305p 335p 345p 365p 375f 395p 405p",
    "g_inner 35p 45p 65p 75f 95p 105p 155p 165p 185p 195p 215p 225f 245p 275f 285p 305p 315p 335p 345p 365p 375f 405p",
    "g_member 45p 65p 75f 95p 105p 125f 135p 185p 195p 215p 225f 245p 255p 275f 305p 315p 335p 345p 365p 375f 395p 405p",
    "g_noted 35p 45p 65p 75f 95p 125f 135p 155p 165p 185p 195p 215p 225f 255p 275f 285p 305p 315p 335p 345p 395p 405p",
    "g_now 35p 45p 95p 105p 125f 165p 185p 195p 245p 255p 275f 285p 335p 345p 365p 405p",
    "g_outer 35p 45p 65p 75f 95p 105p 135p 155p 165p 185p 195p 215p 225f 275f 285p 305p 315p 335p 345p 365p 395p 405p",
    "g_part 35p 45p 95p 105p 125f 135p 155p 165p 185p 215p 225f 245p 255p 275f 285p 305p 315p 345p 365p 375f 395p 405p",
    "g_past 35p 45p 95p 105p 155p 165p 185p 225f 245p 255p 305p 315p 365p 375f 395p",
    "g_rose 35p 75f 95p 105p 155p 165p 215p 225f 245p 285p 305p 315p 365p 375f",
    "g_sampled 35p 75f 95p 105p 155p 165p 215p 225f 245p 285p 305p 315p 365p 375f",
    "g_trig 35p 45p 95p 105p 155p 165p 185p 225f 245p 255p 305p 315p 365p 375f 395p",
    "g_xs 35p 45p 65p 75f 105p 125f 135p 155p 165p 185p 195p 245p 255p 275f 285p 305p 315p 335p 365p 375f 395p 405p",
];

/// The results that `text` prints as `<name> <time> pass|fail`, one line per
/// assertion, in the order of the names.
fn rows(text: &str) -> Vec<String> {
    let mut by_name = std::collections::BTreeMap::<&str, String>::new();
    for l in text.lines().filter(|l| l.starts_with("g_")) {
        let mut words = l.split(' ');
        let (Some(name), Some(time), Some(result)) = (words.next(), words.next(), words.next())
        else {
            panic!("odd row {l}");
        };
        let row = by_name.entry(name).or_default();
        *row += &format!(" {time}{}", &result[..1]);
    }
    by_name.iter().map(|(n, r)| format!("{n}{r}")).collect()
}

/// The number after `key` in the profile line that starts with `head`.
fn profiled(text: &str, head: &str, key: &str) -> u64 {
    text.lines()
        .find(|l| l.starts_with(head))
        .and_then(|l| l.split_whitespace().find_map(|w| w.strip_prefix(key)))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("missing {head} {key}:\n{text}"))
}

fn loud_guards(text: &str) -> u64 {
    profiled(text, "[PROF] sva_scan ", "loud_guards=")
}

fn guard_evals(text: &str) -> u64 {
    profiled(text, "[PROF] sva_site_visits=", "sva_guard_evals=")
}

/// Every guard cancels what it cancelled when it was interpreted, in every
/// mode, with the first evaluations or every one checked.
#[test]
fn compiled_guards_cancel_the_same_attempts() {
    let dir = design_dir("guard_modes", GUARDS);
    for env in MODES {
        for verify in [false, true] {
            let mut env = env.to_vec();
            if verify {
                env.push(("XEZIM_PURE_VERIFY", "1"));
            }
            let text = run_in(&dir, &env, &[]);
            assert_eq!(rows(&text), ROWS, "{env:?}:\n{text}");
            assert!(!text.contains("[PURE-DIVERGE]"), "{env:?}:\n{text}");
            assert!(text.contains("DISABLE_GUARD_DONE 1"), "{env:?}:\n{text}");
            assert_eq!(counter_of(&text, "disable_guard", "compiled="), 12);
            let why: Vec<(String, u64)> = refused_of(&text, "disable_guard")
                .into_iter()
                .map(|(why, n, _)| (why, n))
                .collect();
            let want = [
                // `mask[sel]` while `sel` is x (§11.5.1): compiled, but the
                // interpreter evaluates it then.
                ("index_value", 0),
                ("sampled_value", 1),
                ("shape", 2),
                ("system_call", 1),
            ]
            .map(|(why, n)| (why.to_string(), n));
            assert_eq!(why, want, "{env:?}:\n{text}");
            assert_eq!(loud_guards(&text), 4, "{env:?}:\n{text}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_compiling_the_guards_the_results_are_the_same() {
    let dir = design_dir("guard_off", GUARDS);
    let text = run_in(&dir, &[("XEZIM_PURE_EXPRS", "0")], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(rows(&text), ROWS, "{text}");
    assert_eq!(counter_of(&text, "disable_guard", "compiled="), 0);
}

/// The programs are not saved: a restored run builds them again.
#[test]
fn a_restored_run_builds_the_guards_again() {
    let dir = design_dir("guard_ckpt", GUARDS);
    let whole = run_in(&dir, &[], &["--save-at", "147ns,guards.ckpt"]);
    let rest = run_in(&dir, &[], &["--restore", "guards.ckpt"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(rows(&whole), ROWS, "{whole}");
    let after = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| l.starts_with("g_"))
            .filter(|l| l.split(' ').nth(1).and_then(|t| t.parse().ok()) > Some(147u64))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(after(&rest), after(&whole), "{rest}");
    assert!(
        counter_of(&rest, "disable_guard", "compiled=") >= 12,
        "{rest}"
    );
}

/// An assertion with nothing in flight has nothing to cancel, so its guard
/// is evaluated only until the checks of its program are over, four times for
/// each of the 301 guards: 602,000 evaluations before the change.
#[test]
fn a_guard_with_nothing_to_cancel_is_left_alone() {
    let dir = design_dir("guard_idle", IDLE);
    let text = run_in(&dir, &[], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(text.contains("GUARD_IDLE_DONE 5 1"), "{text}");
    assert_eq!(loud_guards(&text), 0, "{text}");
    let evals = guard_evals(&text);
    assert!(
        (1204..=1300).contains(&evals),
        "{evals} evaluations:\n{text}"
    );
}

/// Each guard cancels one attempt: `g_array` by an element other than the
/// first, `g_unknown` by 1 and not by x (§16.12), the others by the default
/// of their own scope (§16.15). Only the module's guard, which calls a
/// function, is looked at in every pass.
#[test]
fn a_remembered_guard_follows_every_value_it_reads() {
    let dir = design_dir("guard_values", VALUES);
    let text = run_in(&dir, &[], &[]);
    let interpreted = run_in(&dir, &[("XEZIM_PURE_EXPRS", "0")], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    let want = [
        "g_array 45p 145p 195p 245p 295p 345p 395p 445p",
        "g_early 45p 95p 145p 195p 245p 345p 395p 445p",
        "g_late 45p 95p 145p 195p 245p 345p 395p 445p",
        "g_member 45p 95p 145p 195p 245p 295p 395p 445p",
        "g_module 45p 95p 145p 195p 295p 345p 395p 445p",
        "g_unknown 45p 95p 145p 245p 295p 345p 395p 445p",
    ];
    assert_eq!(rows(&text), want, "{text}");
    assert_eq!(rows(&interpreted), want, "{interpreted}");
    assert!(text.contains("GUARD_VALUES_DONE"), "{text}");
    assert_eq!(loud_guards(&text), 1, "{text}");
}
