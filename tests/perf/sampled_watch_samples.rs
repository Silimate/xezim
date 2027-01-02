//! §16.5.1, §16.9.3: the samples of the sampled-value functions. A function
//! samples its operand when its clock moves, with the values from the start
//! of the time slot. Every slot used to copy the operands of every function
//! of the design, whether or not its clock moved.
//!
//! `sampled_watch_slots.sv` moves clocks together with the operands, after
//! them in the Inactive and NBA regions, and twice in one slot. It reads
//! the functions at clocks other than their own, in an action's gate and
//! beside `triggered`. The values are those from before the change, and
//! Verilator 5.046's for the forms it supports, with two differences: a tick
//! before the first one gives the declared value of the operand (§16.5.1),
//! not 0, and both rises of a clock in one slot sample.
//!
//! `sampled_watch_clocks.sv` has 200 clocks, of which one runs.
//!
//! `sampled_watch_order.sv` has operands that print, on two clocks.

use std::path::PathBuf;
use std::process::Command;

/// The output of `tests/perf/<file>` with the profile's counters.
fn run(file: &str) -> String {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/perf")
        .join(file);
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--simulate", "--no-cache", "-s", "top"])
        .arg(&source)
        .env("XEZIM_PROFILE_TIMING", "1")
        .output()
        .expect("run design");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

/// The number after `name=` in the line `[PROF] sampled_watches=...`.
fn count(text: &str, name: &str) -> u64 {
    text.lines()
        .find(|l| l.starts_with("[PROF] sampled_watches="))
        .and_then(|l| l.split_whitespace().find_map(|w| w.strip_prefix(name)))
        .and_then(|v| v.strip_prefix('=')?.parse().ok())
        .unwrap_or_else(|| panic!("missing `{name}`:\n{text}"))
}

#[test]
fn samples_hold_the_values_from_the_start_of_the_slot() {
    let text = run("sampled_watch_slots.sv");
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| {
            ["late ", "a_", "SAMPLED_WATCH"]
                .iter()
                .any(|p| l.starts_with(p))
        })
        .collect();
    assert_eq!(rows.join("\n"), ROWS, "{text}");
}

const ROWS: &str = "\
late 5: 10 00010000000000000010 001\n\
a_late 5: failed 10\n\
a_zero 5: failed 10 00010000000000000010\n\
a_nba 5: failed 10 20\n\
a_own 5: not changed 10\n\
a_edge 10: 11\n\
late 15: 10 00010000000000000010 100\n\
a_late 15: 11 10\n\
a_zero 15: 10 00010000000000000010\n\
a_nba 15: 10 20 00010000000000000010\n\
a_iff 15: 10 11\n\
a_own 17: changed 11\n\
a_twice 17: 12 10\n\
a_edge 20: 32\n\
late 25: 11 01000000000000001003 010\n\
a_late 25: 32 10\n\
a_zero 25: 11 00010000000000000010\n\
a_nba 25: 11 21 00010000000000000010\n\
a_trig 25\n\
a_edge 30: 33\n\
late 35: 32 00000000000000100304 100\n\
a_late 35: 33 32\n\
a_zero 35: 32 01000000000000001003\n\
a_nba 35: 32 22 01000000000000001003\n\
a_own 35: changed 32\n\
a_iff 35: 11 33\n\
a_mix 35: 33\n\
a_edge 40: 34\n\
late 45: 33 00000000000010030403 010\n\
a_late 45: 34 32\n\
a_zero 45: 33 00000000000000100304\n\
a_nba 45: 33 23 00000000000000100304\n\
a_trig 45\n\
a_own 47: changed 34\n\
a_edge 50: 35\n\
late 55: 34 00000000001003040303 100\n\
a_late 55: 35 34\n\
a_zero 55: 34 00000000000010030403\n\
a_nba 55: 34 24 00000000000010030403\n\
a_iff 55: 33 35\n\
a_twice 57: 36 12\n\
a_edge 60: 56\n\
a_zero 65: 35 00000000001003040303\n\
a_nba 65: 35 25 00000000001003040303\n\
a_own 65: changed 35\n\
late 75: 35 00000000100304030303 001\n\
a_late 75: 57 34\n\
a_zero 75: 56 00000000100304030303\n\
a_nba 75: 56 26 00000000100304030303\n\
a_edge 75: 57\n\
a_iff 75: 35 57\n\
a_own 77: changed 57\n\
SAMPLED_WATCH_SLOTS_DONE 1 10";

#[test]
fn a_clock_that_rests_costs_no_copies() {
    let text = run("sampled_watch_clocks.sv");
    assert!(text.contains("WATCH_CLOCKS_DONE 4202 3008"), "{text}");
    // Two functions in 200 instances: one tick of all, 500 more of one.
    assert_eq!(count(&text, "sampled_watches"), 400);
    assert_eq!(count(&text, "samples"), 1400);
    // Each sample copies the one signal that it reads.
    let copied = count(&text, "values_copied");
    assert_eq!(copied, 1400);
}

/// The operands due in one slot are sampled in the order of the assertions,
/// not clock by clock.
#[test]
fn the_operands_of_a_slot_are_sampled_in_the_order_of_the_assertions() {
    let text = run("sampled_watch_order.sv");
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("sampled ") || l.starts_with("WATCH_ORDER"))
        .collect();
    let want = [
        "sampled 1 at 5",
        "sampled 2 at 5",
        "sampled 3 at 5",
        "sampled 1 at 15",
        "sampled 2 at 15",
        "sampled 3 at 15",
        "WATCH_ORDER_DONE",
    ];
    assert_eq!(rows, want, "{text}");
}
