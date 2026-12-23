//! §6.21, §13.4: the names an inlined function declares (a formal, a local,
//! its result, a structure formal and its member, a loop variable) keep their
//! declared widths where the calling module has wider signals of the same
//! names. An operand's width came from the module's signal first: an inlined
//! `~w inside {4'h3}` with an 8-bit formal `w`, called in a module with a
//! 14-bit `w`, inverted 14 bits and never matched. The `T|` lines are
//! Verilator 5.046's.

use std::path::PathBuf;
use std::process::Command;

/// Run `files` (under tests/perf), with inline-failure reports: the `T|`
/// lines, and the `fn <name> reason=<why>` of each `[INLINE-FAIL]` line.
fn run(files: &[&str]) -> (Vec<String>, Vec<String>) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/perf");
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "top"])
        .args(files.iter().map(|f| dir.join(f)))
        .env("XEZIM_PROBE_INLINE", "1")
        .output()
        .expect("run xezim");
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "simulation failed:\n{text}");
    let t = text
        .lines()
        .filter(|l| l.starts_with("T|"))
        .map(str::to_string)
        .collect();
    let mut fails: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("[INLINE-FAIL] "))
        .map(str::to_string)
        .collect();
    fails.sort();
    fails.dedup();
    (t, fails)
}

const EXPECTED: &[&str] = &[
    "T|v=fc assign=101111 comb=101111 clocked=101111 sub=0111",
    "T|v=fd assign=010000 comb=010000 clocked=010000 sub=1000",
    "T|v=f0 assign=000000 comb=000000 clocked=000000 sub=0000",
    "T|v=0c assign=000000 comb=000000 clocked=000000 sub=0000",
    "T|v=01 assign=010000 comb=010000 clocked=010000 sub=1000",
    "T|v=fb assign=010000 comb=010000 clocked=010000 sub=1000",
];

#[test]
fn inlined_names_keep_their_widths() {
    let (t, fails) = run(&["inlined_name_widths.sv"]);
    assert_eq!(t, EXPECTED);
    assert!(fails.is_empty(), "{fails:?}");
}
