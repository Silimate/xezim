//! §16.5, §16.14: a concurrent assertion whose inputs all rest gives the
//! result of its last tick again (`sva_repeat`). It evaluated its property at
//! every tick of its clock.
//!
//! `idle_assertions.sv` leaves everything at rest and then changes one input
//! at a time: a variable, a member, a bit above the first word, an element
//! behind an index and the index, the actual of a port, the operand and the
//! gate of `$past`, a function's own clock (§16.9.3), the end point of a
//! sequence (§16.13.6), a variable that only a called function reads, a guard
//! (§16.12). It turns assertions off and kills them (§20.12), counts vacuous
//! successes as passes for a while, and stops the coverage of assertions
//! (§40.3.2.1).
//!
//! The rows and the counts are those from before the change. Verilator 5.046
//! gives the same rows, with registers in place of the functions that have a
//! gate or a clock of their own, but where it has no x, takes 0 for a sample
//! before the first tick, or turns off every assertion for `$assertoff` with
//! arguments.
//!
//! In `idle_late_clock.sv` the assertion's clock rises after the samples of
//! the slot were taken (§16.9.3), so that a changed operand does not show in
//! the history of a function yet, or never does (`idle_late_pulse.sv`). In
//! `idle_shared_gate.sv` an evaluation has an effect on the next tick, which
//! `XEZIM_SVA_IDLE=check` cannot see, as it evaluates every tick.
//!
//! With `XEZIM_SVA_IDLE=check` a tick that could repeat a result evaluates
//! the property as well, and the run ends if the two differ.

use super::sampled_operand_code::{MODES, design_dir, run_in};

const DESIGN: &str = include_str!("idle_assertions.sv");
const LATE_CLOCK: &str = include_str!("idle_late_clock.sv");
const LATE_PULSE: &str = include_str!("idle_late_pulse.sv");
const SHARED_GATE: &str = include_str!("idle_shared_gate.sv");
const GUARD_SLOT: &str = include_str!("idle_guard_slot.sv");
const CHECKS: &str = include_str!("idle_checks.sv");
const PROCEDURAL: &str = include_str!("idle_procedural.sv");
const INFERRED: &str = include_str!("idle_inferred_clock.sv");

/// Per assertion, the times of its failures; `a..b` is one at every tick
/// from `a` to `b`.
const ROWS: [&str; 20] = [
    "i_top.u0.i_changed 5 305 335 1345 1385 1925 2005 2205 2225 2655 2775 3085 3125",
    "i_top.u1.i_changed 5 305 335 535 555 1255 1925 2005 2205 2225 3085 3125",
    "r_ante 1255..1275 1645..1665 2675..2705",
    "r_call 1345..1375 1645..1665 2425..2445 3185..3205",
    "r_edge 555 560",
    "r_elem 1025..1035 1095..1105",
    "r_gated 305..325 1255..1345 1385..1645 1925..2425 2655..2765 3085..3115",
    "r_gpast 305..325 1925 1985..1995 2205..2215 3085..3115",
    "r_guard 305..325 1975..1995 2205..2215 3085..3115",
    "r_lag 325..345 1945..2025 2215..2235 3115..3135",
    "r_late 1255..1275 2675",
    "r_member 535..545",
    "r_next 1225..1275 1675 2455 2685..2715 2825..2845 3215",
    "r_other 305..315 335..345 1255..1275 1345..1365 1385..1395 1925..1935 2005..2025 2205 2225..2235 2655 2775 3085..3105 3125..3135",
    "r_pass 1215..1275 1645..1665 2425..2445 2675..2705 2815..2835 3185..3205 3705..3715",
    "r_past3 305..355 1255..1275 1345..1365 1385..1405 1925..1945 2005..2025 2205..2215 2235..2245 2655..2675 2775..2795 3085..3105 3125..3145",
    "r_rose 1215 1645 2425 2675 2815 3185",
    "r_trig 1315..1335",
    "r_whole 305..325 1925..1995 2205..2215 3105..3115",
    "r_wide 765",
];

/// The same for `idle_late_clock.sv` with a gated clock. Verilator 5.046
/// gives these rows for the forms it takes, but `r_cbstable` at 75 instead of
/// 65: it does not take the sample of the clocking block, which has the new
/// value at 65, as the sampled value of `cb.x` (§16.5.1).
const LATE_ROWS: [&str; 19] = [
    "r_ante 285 325",
    "r_cbstable 65 136 195",
    "r_cchanged 65 185",
    "r_changed 65 136 185 285 325",
    "r_cpast 75..115 136 145..185 295..325",
    "r_elem 65 136 185",
    "r_expr 65 136 185 285 325",
    "r_fell 65",
    "r_gpast 65..75 136 145 185..195",
    "r_nest 65 136 185 285 325",
    "r_past 65 136 185 285 325",
    "r_past0 65..115 136 145..175 285..315",
    "r_past2 85..115 136 145..195 305..335",
    "r_plain 65..115 136 145..175 285..315",
    "r_rose 65 285",
    "r_sampled 65..115 136 145..175",
    "r_stable 65 136 185 285 325",
    "r_whole 65 136 185",
    "r_wide 65 136 185",
];

/// Per assertion, the attempts, passes, vacuous passes, failures and disabled
/// attempts that the coverage report gives.
const COUNTS: [&str; 22] = [
    "top.r_whole 379 364 0 15 0",
    "top.r_member 380 378 0 2 0",
    "top.r_wide 385 384 0 1 0",
    "top.r_elem 385 381 0 4 0",
    "top.r_ante 385 13 362 10 0",
    "top.r_past3 385 348 0 37 0",
    "top.r_gated 385 278 0 107 0",
    "top.r_rose 385 379 0 6 0",
    "top.r_other 385 358 0 27 0",
    "top.r_next 385 7 362 16 0",
    "top.r_late 385 19 362 4 0",
    "top.r_guard 385 368 0 12 5",
    "top.r_gpast 385 368 0 12 5",
    "top.r_pass 385 360 0 25 0",
    "top.r_cover 385 355 0 0 5",
    "top.r_edge 769 767 0 2 0",
    "top.r_lag 385 367 0 18 0",
    "top.cover__0 129 0 0 0 0",
    "top.r_trig 385 382 0 3 0",
    "top.r_call 385 372 0 13 0",
    "top.u0.i_changed 385 1 371 13 0",
    "top.u1.i_changed 385 2 371 12 0",
];

/// The failures that `text` prints as `<name> <time>`, one line per
/// assertion, in the order of the names.
fn rows(text: &str) -> Vec<String> {
    let mut by_name = std::collections::BTreeMap::<&str, Vec<(u64, u64)>>::new();
    for l in text.lines() {
        if !l.starts_with("r_") && !l.starts_with("i_") {
            continue;
        }
        let (name, time) = l.split_once(' ').expect("a name and a time");
        let time = time.parse().expect("a time");
        let runs = by_name.entry(name).or_default();
        match runs.last_mut() {
            Some(run) if run.1 + 10 == time => run.1 = time,
            _ => runs.push((time, time)),
        }
    }
    let row = |(name, runs): (&str, Vec<(u64, u64)>)| {
        runs.iter().fold(name.to_string(), |row, &(a, b)| {
            if a == b {
                format!("{row} {a}")
            } else {
                format!("{row} {a}..{b}")
            }
        })
    };
    by_name.into_iter().map(row).collect()
}

/// `COUNTS` from the coverage report that a run in `dir` wrote.
fn counts(dir: &std::path::Path) -> Vec<String> {
    let text = std::fs::read_to_string(dir.join("xezim_cov.json")).expect("coverage report");
    let report: serde_json::Value = serde_json::from_str(&text).expect("a JSON report");
    let all = report["assertion_instances"].as_array().expect("a list");
    let keys = ["attempts", "pass", "vacuous", "fail", "disabled"];
    let row = |a: &serde_json::Value| {
        let text = |key: &str| a[key].as_str().expect("a text").to_string();
        keys.iter().fold(
            format!("{}.{}", text("instance"), text("name")),
            |row, key| format!("{row} {}", a[key]),
        )
    };
    all.iter().map(row).collect()
}

/// The number after `key` in the `[PROF] sva_repeat` line.
fn repeats(text: &str, key: &str) -> u64 {
    text.lines()
        .find(|l| l.starts_with("[PROF] sva_repeat "))
        .and_then(|l| l.split_whitespace().find_map(|w| w.strip_prefix(key)))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("missing {key}:\n{text}"))
}

/// Every assertion fails at the same ticks and has the same counts in every
/// mode, whether its results are repeated, repeated and checked, or not.
#[test]
fn an_idle_assertion_reports_what_it_reported_before() {
    let dir = design_dir("idle_modes", DESIGN);
    for env in MODES {
        for idle in ["1", "check", "0"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            assert!(text.contains("IDLE_DONE 367"), "{env:?}:\n{text}");
            assert_eq!(rows(&text), ROWS, "{env:?}:\n{text}");
            assert_eq!(counts(&dir), COUNTS, "{env:?}:\n{text}");
            let repeated = repeats(&text, "ticks=");
            if idle == "0" {
                assert_eq!(repeated, 0, "{env:?}:\n{text}");
            } else {
                // Of the 8,587 attempts in `COUNTS`.
                assert!(repeated > 5000, "{env:?}: {repeated}:\n{text}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Four sites are evaluated at every tick: the assertion with a pass action,
/// the one that calls a function, the one that reads `triggered` (§16.13.6),
/// and the end points of the sequence it reads.
#[test]
fn every_form_of_input_can_rest() {
    let dir = design_dir("idle_forms", DESIGN);
    let text = run_in(&dir, &[], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(repeats(&text, "sites="), 22, "{text}");
    assert_eq!(repeats(&text, "can_repeat="), 18, "{text}");
    let never: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("[PROF] sva_repeat_never "))
        .collect();
    let expected = [
        "reason=form sites=1",
        "reason=interpreted_boolean sites=1",
        "reason=no_result_to_keep sites=1",
        "reason=pass_action sites=1",
    ];
    assert_eq!(never, expected, "{text}");
}

/// The results are not saved: a restored run evaluates each assertion before
/// it repeats one. At 187 everything has rested since the start and rests
/// until 300; at 1287 some inputs have just changed.
#[test]
fn a_restored_run_reports_the_same() {
    let dir = design_dir("idle_ckpt", DESIGN);
    for idle in ["1", "check", "0"] {
        let env = [("XEZIM_SVA_IDLE", idle)];
        for save in [187u64, 1287] {
            let whole = run_in(&dir, &env, &["--save-at", &format!("{save}ns,idle.ckpt")]);
            let rest = run_in(&dir, &env, &["--restore", "idle.ckpt"]);
            assert_eq!(rows(&whole), ROWS, "{whole}");
            let after = |text: &str| -> Vec<String> {
                text.lines()
                    .filter(|l| l.starts_with("r_") || l.starts_with("i_"))
                    .filter(|l| l.split(' ').nth(1).and_then(|t| t.parse().ok()) > Some(save))
                    .map(str::to_string)
                    .collect()
            };
            assert_eq!(after(&rest), after(&whole), "{idle} {save}:\n{rest}");
            assert_eq!(counts(&dir), COUNTS, "{idle} {save}:\n{rest}");
            let repeated = repeats(&rest, "ticks=");
            assert_eq!(repeated > 3000, idle != "0", "{idle} {save}:\n{rest}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// §16.12, §16.15: a guard that becomes true in the slot of the tick, by any
/// of the three ways, disables the attempt though everything the assertion
/// reads rests: the guard is looked at before a result is repeated. Each is
/// true at five of the twenty ticks.
#[test]
fn a_guard_that_moves_with_the_clock_disables_the_attempt() {
    let dir = design_dir("idle_guard_slot", GUARD_SLOT);
    for env in MODES {
        for idle in ["1", "check", "0"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            assert!(text.contains("GUARD_DONE 203"), "{env:?}:\n{text}");
            let expected = [
                "top.g_before.r_before 20 15 0 0 5",
                "top.g_nonblocking.r_nonblocking 20 15 0 0 5",
                "top.g_continuous.r_continuous 20 15 0 0 5",
            ];
            assert_eq!(counts(&dir), expected, "{env:?}:\n{text}");
            assert_eq!(repeats(&text, "ticks=") > 15, idle != "0", "{text}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// §16.14.6: an assertion in a procedure starts an attempt only when the
/// procedure reaches it, so its last result is never repeated. The property
/// of `r_item` is that of the others, and it does repeat.
#[test]
fn an_assertion_in_a_procedure_is_not_repeated() {
    let dir = design_dir("idle_procedural", PROCEDURAL);
    for env in MODES {
        for idle in ["1", "check", "0"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            let expected = [
                "r_comb 205",
                "r_ff 205..225",
                "r_item 205..225",
                "r_when 215",
            ];
            assert_eq!(rows(&text), expected, "{env:?}:\n{text}");
            assert!(text.contains("PROCEDURAL_DONE 492"), "{env:?}:\n{text}");
            let expected = [
                "top.u.r_item 49 29 14 3 3",
                "top.u.r_comb 5 2 2 1 0",
                "top.u.r_ff 49 29 14 3 3",
                "top.u.r_when 17 10 6 1 0",
                "top.u.r_once 1 0 1 0 0",
            ];
            assert_eq!(counts(&dir), expected, "{env:?}:\n{text}");
            if idle != "0" {
                assert!(repeats(&text, "ticks=") > 20, "{env:?}:\n{text}");
                assert_eq!(repeats(&text, "can_repeat="), 1, "{env:?}:\n{text}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The counts of `idle_inferred_clock.sv` at the faster and at the slower
/// clock, as in `COUNTS`.
const INFERRED_COUNTS: [(&str, [&str; 6]); 2] = [
    (
        "fast",
        [
            "r_plain 352 345 0 7 0",
            "r_stable 352 339 0 13 0",
            "r_ante 352 9 331 12 0",
            "r_next 352 9 331 12 0",
            "r_nested 352 330 0 22 0",
            "r_guard 352 327 0 4 21",
        ],
    ),
    (
        "slow",
        [
            "r_plain 88 87 0 1 0",
            "r_stable 88 79 0 9 0",
            "r_ante 88 4 83 1 0",
            "r_next 88 4 83 1 0",
            "r_nested 88 76 0 12 0",
            "r_guard 88 81 0 2 5",
        ],
    ),
];

/// §14.12, §16.14.6: an assertion that has its clock from the default
/// clocking of its instance rests on that clock. It has the counts of the one
/// that names the clock, and repeats its results like that one.
#[test]
fn an_idle_assertion_keeps_the_clock_that_it_inferred() {
    let dir = design_dir("idle_inferred", INFERRED);
    let mut expected = Vec::new();
    for (clock, rows) in INFERRED_COUNTS {
        for clocked in ["i", "n"] {
            expected.extend(rows.map(|row| format!("top.{clock}_{clocked}.{row}")));
        }
    }
    for env in MODES {
        for idle in ["1", "check", "0"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            assert!(text.contains("INFERRED_DONE 3525"), "{env:?}:\n{text}");
            assert_eq!(counts(&dir), expected, "{env:?}:\n{text}");
            if idle == "0" {
                assert_eq!(repeats(&text, "ticks="), 0, "{env:?}:\n{text}");
            } else {
                assert_eq!(repeats(&text, "can_repeat="), 24, "{env:?}:\n{text}");
                // Of the 5,280 attempts above.
                assert!(repeats(&text, "ticks=") > 3000, "{env:?}:\n{text}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A program reads the variables of its boolean or guard, whichever moves
/// during its first evaluations, which the interpreter checks, or later.
#[test]
fn a_change_during_the_checks_is_seen() {
    let dir = design_dir("idle_checks", CHECKS);
    for env in MODES {
        for idle in ["1", "check", "0"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            let expected = [
                "r_a 115..205",
                "r_b 15..205",
                "r_c 115..205",
                "r_d 5..105",
                "r_e 5",
                "r_f 5..105",
            ];
            assert_eq!(rows(&text), expected, "{env:?}:\n{text}");
            assert!(text.contains("CHECKS_DONE 212"), "{env:?}:\n{text}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The interpreter checks the first four evaluations of a program, and with
/// `XEZIM_PURE_VERIFY=1` all of them. A repeat, or the kept result of a
/// guard, would skip a check, so both start only afterwards: of 20 ticks at
/// rest, four are checked, and the result of the fifth is repeated.
#[test]
fn a_result_is_repeated_only_after_the_checks_of_its_programs() {
    let src = "`timescale 1ns/1ns
module top;
  logic clk = 0, a = 1, b = 0, off = 0;
  r_pass: assert property (@(posedge clk) disable iff (off ? 1'b1 : 1'b0) a);
  r_vacuous: assert property (@(posedge clk) b |-> !a);
  always #5 clk = ~clk;
  initial #202 $finish;
endmodule
";
    let dir = design_dir("idle_after_checks", src);
    for idle in ["1", "check"] {
        let text = run_in(&dir, &[("XEZIM_SVA_IDLE", idle)], &[]);
        assert_eq!(repeats(&text, "ticks="), 2 * 15, "{idle}:\n{text}");
        assert_eq!(guard_evals(&text), 4, "{idle}:\n{text}");
        let env = [("XEZIM_SVA_IDLE", idle), ("XEZIM_PURE_VERIFY", "1")];
        let text = run_in(&dir, &env, &[]);
        assert_eq!(repeats(&text, "ticks="), 0, "{idle}:\n{text}");
        assert!(guard_evals(&text) >= 20, "{idle}:\n{text}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// How often the programs of guards ran.
fn guard_evals(text: &str) -> u64 {
    text.lines()
        .find(|l| l.starts_with("[PROF] pure_exprs disable_guard "))
        .and_then(|l| {
            l.split_whitespace()
                .find_map(|w| w.strip_prefix("evals_compiled="))
        })
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("missing guard counts:\n{text}"))
}

/// §16.5.1, §16.9.3: a tick at which a function that the assertion reads has
/// taken no sample is evaluated, as its operand can have changed. When the
/// last result was repeated, eleven of the assertions missed the failure at
/// 65. The rows with a clock that a `#0`, an action block or a program moves
/// are only compared with those of a run that repeats nothing. There, most of
/// the assertions are evaluated at every tick, so that the four checks of each
/// program cost few repeats: 80 ticks are left with the `#0`.
#[test]
fn a_tick_with_no_sample_is_evaluated() {
    let dir = design_dir("idle_late", LATE_CLOCK);
    let run = |clock: &str, idle: &str| {
        let text = run_in(&dir, &[("XEZIM_SVA_IDLE", idle)], &[clock]);
        assert!(text.contains("LATE_DONE 356"), "{clock} {idle}:\n{text}");
        text
    };
    for (clock, pinned) in [
        ("+define+GATED", true),
        ("+define+CLOCKING", true),
        ("+define+INACTIVE", false),
        ("+define+REACTIVE", false),
        ("+define+PROGRAM", false),
    ] {
        let evaluated = rows(&run(clock, "0"));
        if pinned {
            assert_eq!(evaluated, LATE_ROWS, "{clock}");
        }
        for idle in ["1", "check"] {
            let text = run(clock, idle);
            assert_eq!(rows(&text), evaluated, "{clock} {idle}:\n{text}");
            assert!(repeats(&text, "ticks=") > 70, "{clock} {idle}:\n{text}");
            assert!(repeats(&text, "unsampled=") > 0, "{clock} {idle}:\n{text}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// §16.5.1, §16.9.3: nor is the result of such a tick kept. The operands are
/// back before the next sample, so that no sample ever differs from the
/// others. When the result was kept, `r_fails` missed its failures from 95 on,
/// `r_passes` counted passes as vacuous successes and `r_vacuous` the other way
/// round, and a run with `XEZIM_SVA_IDLE=check` ended at 95. Verilator 5.046
/// gives the same rows.
#[test]
fn the_result_of_a_tick_with_no_sample_is_not_kept() {
    let dir = design_dir("idle_pulse", LATE_PULSE);
    for env in MODES {
        let mut evaluated = Vec::new();
        for idle in ["0", "1", "check"] {
            let mut env = env.to_vec();
            env.push(("XEZIM_SVA_IDLE", idle));
            let text = run_in(&dir, &env, &[]);
            assert!(text.contains("PULSE_DONE 126"), "{env:?}:\n{text}");
            assert_eq!(rows(&text), ["r_fails 5..75 95..125"], "{env:?}:\n{text}");
            let counts = counts(&dir);
            if idle == "0" {
                assert_eq!(counts[0], "top.r_fails 13 0 1 12 0", "{env:?}:\n{text}");
                evaluated = counts;
            } else {
                assert_eq!(counts, evaluated, "{env:?}:\n{text}");
                assert!(repeats(&text, "ticks=") > 5, "{env:?}:\n{text}");
                assert_eq!(repeats(&text, "unsampled="), 2, "{env:?}:\n{text}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// §16.9.3: the uses of a property share the samples of its `$past`, with the
/// gate of the use evaluated last. An assertion that repeats its result is
/// evaluated once another use has changed the gate, or the next samples would
/// not be taken: `r_same` failed at 135 too, and `r_nine` never.
#[test]
fn an_assertion_gets_its_gate_back() {
    let dir = design_dir("idle_gate", SHARED_GATE);
    for idle in ["1", "check", "0"] {
        let text = run_in(&dir, &[("XEZIM_SVA_IDLE", idle)], &[]);
        assert!(text.contains("GATE_DONE 300"), "{idle}:\n{text}");
        let expected = ["r_nine 175 255", "r_same 125 165..175 245..255"];
        assert_eq!(rows(&text), expected, "{idle}:\n{text}");
        assert_eq!(
            repeats(&text, "ticks=") > 30,
            idle != "0",
            "{idle}:\n{text}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
