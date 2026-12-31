//! §22.5: a macro of the command line (`+define+`, `-D`, also in a `-f`
//! file) keeps its value over a `` `define `` in the source, and one with
//! another text is reported once. The standard rules only on macros the
//! source defines, and simulators differ here.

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

/// Runs xezim in `dir`, which must succeed; the `X=` lines it printed and its
/// macro warnings.
fn run(dir: &Path, args: &[&str]) -> (String, Vec<String>) {
    let (ok, text) = output(dir, args);
    assert!(ok, "{args:?}:\n{text}");
    let pick = |f: fn(&str) -> bool| text.lines().filter(move |l| f(l)).map(str::to_string);
    (
        pick(|l| l.starts_with("X=")).collect::<Vec<_>>().join(" "),
        pick(|l| l.contains("has no effect: the command line")).collect(),
    )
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
        assert_eq!(run(&dir, &args), (value.to_string(), vec![]), "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The value reaches the run, and one line names the file, the line and both
/// texts, also when the design comes from the design cache.
#[test]
fn a_source_define_does_not_replace_the_command_line() {
    let dir = scratch("define");
    std::fs::write(dir.join("t.sv"), format!("`define X 9\n{SHOW}")).unwrap();
    std::fs::write(dir.join("one.f"), "+define+X=1\n").unwrap();
    let warning = "t.sv:1:1: warning: '`define X 9' has no effect: the command line defines 'X 1'";
    let kept = ("X=1".to_string(), vec![warning.to_string()]);
    assert_eq!(run(&dir, &["--no-cache", "t.sv", "+define+X=1"]), kept);
    assert_eq!(run(&dir, &["--no-cache", "t.sv", "-f", "one.f"]), kept);
    for _ in 0..2 {
        assert_eq!(run(&dir, &["--cache-dir=cache", "t.sv", "-DX=1"]), kept);
    }
    let own = ("X=9".to_string(), vec![]);
    for args in [&["t.sv"][..], &["t.sv", "-DX=9"], &["t.sv", "-DY=1"]] {
        let args: Vec<&str> = ["--cache-dir=cache"].iter().chain(args).copied().collect();
        assert_eq!(run(&dir, &args), own, "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// `+define+X` without a value defines an empty macro, and `` `define X 1 ``
/// in the source leaves it empty: `` if (`X) `` is a syntax error, with the
/// warning that explains it printed before.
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
    let warning = "1:1: warning: '`define X 1' has no effect: the command line defines 'X'\n";
    for option in ["+define+X", "-DX", "+define+X="] {
        let (ok, text) = output(&dir, &["--no-cache", "t.sv", option]);
        assert!(!ok, "{option}:\n{text}");
        let at = |s: &str| {
            text.find(s)
                .unwrap_or_else(|| panic!("{option}: no {s:?}:\n{text}"))
        };
        let error = at("t.sv:3:17: error: expected expression, found RParen");
        assert!(at(&format!("t.sv:{warning}")) < error, "{option}:\n{text}");
        // As a flag it works as before.
        let flag = run(&dir, &["--no-cache", "flag.sv", option]);
        let told = format!("flag.sv:{}", warning.trim_end());
        assert_eq!(flag, ("X=on".to_string(), vec![told]), "{option}");
    }
    let on = ("X=on".to_string(), vec![]);
    for args in [
        &["--no-cache", "t.sv"][..],
        &["--no-cache", "t.sv", "+define+X=1"],
    ] {
        assert_eq!(run(&dir, args), on, "{args:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
