//! §22.5: a macro of the command line (`+define+`, `-D`, also in a `-f`
//! file) keeps its value over a `` `define `` in the source. The standard rules
//! only on macros the source defines, and simulators differ here.

use std::path::{Path, PathBuf};
use std::process::Command;

const SHOW: &str = "module top;\n  initial $display(\"X=%0d\", `X);\nendmodule\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xezim_command_line_macros_{name}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs xezim in `dir`; whether it succeeded and all it printed.
fn output(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run xezim");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

/// Runs xezim in `dir`, which must succeed; the `X=` lines it printed.
fn run(dir: &Path, args: &[&str]) -> String {
    let (ok, text) = output(dir, args);
    assert!(ok, "{args:?}:\n{text}");
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("X=")).collect();
    lines.join(" ")
}

/// Given more than once, the last value counts, in the order the options and
/// the `-f` files are read.
#[test]
fn the_last_value_given_on_the_command_line_counts() {
    let dir = scratch("order");
    std::fs::write(dir.join("t.sv"), SHOW).unwrap();
    std::fs::write(dir.join("one.f"), "+define+X=1\n").unwrap();
    std::fs::write(dir.join("both.f"), "+define+X=1\n+define+X=2\n").unwrap();
    for (args, value) in [
        (&["+define+X=1", "+define+X=2"][..], "X=2"),
        (&["+define+X=2", "+define+X=1"], "X=1"),
        (&["+define+X=1+X=2"], "X=2"),
        (&["-D", "X=1", "+define+X=2"], "X=2"),
        (&["+define+X=1", "-DX=2"], "X=2"),
        (&["-f", "one.f", "+define+X=2"], "X=2"),
        (&["+define+X=2", "-f", "one.f"], "X=1"),
        (&["-f", "both.f"], "X=2"),
    ] {
        let args: Vec<&str> = ["--no-cache", "t.sv"].iter().chain(args).copied().collect();
        assert_eq!(run(&dir, &args), value, "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The value reaches the run, also when the design comes from the design cache.
#[test]
fn a_source_define_does_not_replace_the_command_line() {
    let dir = scratch("define");
    std::fs::write(dir.join("t.sv"), format!("`define X 9\n{SHOW}")).unwrap();
    std::fs::write(dir.join("one.f"), "+define+X=1\n").unwrap();
    assert_eq!(run(&dir, &["--no-cache", "t.sv", "+define+X=1"]), "X=1");
    assert_eq!(run(&dir, &["--no-cache", "t.sv", "-f", "one.f"]), "X=1");
    for _ in 0..2 {
        assert_eq!(run(&dir, &["--cache-dir=cache", "t.sv", "-DX=1"]), "X=1");
    }
    for args in [&["t.sv"][..], &["t.sv", "-DX=9"], &["t.sv", "-DY=1"]] {
        let args: Vec<&str> = ["--cache-dir=cache"].iter().chain(args).copied().collect();
        assert_eq!(run(&dir, &args), "X=9", "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// `+define+X` without a value defines an empty macro, and `` `define X 1 ``
/// in the source leaves it empty: `` if (`X) `` is a syntax error.
#[test]
fn a_macro_given_without_a_value_stays_empty() {
    let dir = scratch("valueless");
    std::fs::write(
        dir.join("t.sv"),
        "`define X 1\nmodule top;\n  initial if (`X) $display(\"X=on\");\nendmodule\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("flag.sv"),
        "`define X 1\nmodule top;\n`ifdef X\n  initial $display(\"X=on\");\n`endif\nendmodule\n",
    )
    .unwrap();
    for option in ["+define+X", "-DX", "+define+X="] {
        let (ok, text) = output(&dir, &["--no-cache", "t.sv", option]);
        assert!(!ok, "{option}:\n{text}");
        let error = "t.sv:3:17: error: expected expression, found RParen";
        assert!(text.contains(error), "{option}:\n{text}");
        // As a flag it works as before.
        assert_eq!(
            run(&dir, &["--no-cache", "flag.sv", option]),
            "X=on",
            "{option}"
        );
    }
    for args in [
        &["--no-cache", "t.sv"][..],
        &["--no-cache", "t.sv", "+define+X=1"],
    ] {
        assert_eq!(run(&dir, args), "X=on", "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
