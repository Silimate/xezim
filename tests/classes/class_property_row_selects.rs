//! §7.4.1, §7.4.5, §8.11: a select of a packed class property in a compiled
//! method places its indices by the declared ranges, whether the property is
//! named through `this`, plainly, through `super` or through another handle.
//! `this.v[r][k]` on `logic [3:0][31:0] v` took bit `r` of the whole value and
//! then bit `k` of that one bit. The fixture has rows, part-selects, runs of
//! elements, three dimensions, ascending and shifted ranges, 2-state, signed
//! and wide rows, typedefs, struct members, unpacked arrays and queues of
//! packed rows, and indices that are x or out of range (§11.5.1), in classes
//! of a package, `$unit`, the top and a module below it, with and without a
//! base class.
//! `class_property_row_operands.sv` has the same selects as operands, whose
//! width and sign decide the result of the operator around them (§11.6.1,
//! §11.8.1), signals of a virtual interface (§25.9), classes with parameters
//! (§8.25), static properties, and elements of nested arrays and queues.
//! `class_property_row_type_args.sv` has methods that several derived classes
//! share, each with its own type for the base class's type parameter (§8.25).

use std::process::Command;

fn run(name: &str, env: &[(&str, &str)]) -> (String, String) {
    let fixture = format!("{}/tests/classes/{name}.sv", env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .env_remove("XEZIM_METHOD_CACHE")
        .envs(env.iter().copied())
        .args(["--no-cache", "-s", "top", &fixture])
        .output()
        .expect("run simulator");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{env:?}:\n{stdout}\n{stderr}");
    (stdout, stderr)
}

fn passes(env: &[(&str, &str)]) {
    for (name, checks) in [
        ("class_property_row_selects", 17408),
        ("class_property_row_operands", 1376),
        ("class_property_row_type_args", 15120),
    ] {
        let (stdout, _) = run(name, env);
        assert!(
            stdout.contains(&format!("DONE: {checks} checks, 0 errors")),
            "{name} {env:?}:\n{stdout}"
        );
    }
}

#[test]
fn packed_property_selects_by_default() {
    passes(&[]);
}

#[test]
fn packed_property_selects_when_every_method_compiles_at_once() {
    passes(&[("XEZIM_METHOD_TIER", "0")]);
}

#[test]
fn packed_property_selects_in_four_state_code() {
    passes(&[("XEZIM_TWO_STATE", "0")]);
}

#[test]
fn packed_property_selects_when_interpreted() {
    passes(&[("XEZIM_COMPILE_METHODS", "0")]);
}

const SITES: &[(&str, &str)] = &[
    ("XEZIM_COMPILE_METHODS", "1"),
    ("XEZIM_METHOD_TIER", "0"),
    ("XEZIM_FALLBACK_SITES", "1"),
];

/// A reference model that fetches operands bit by bit spends its time here,
/// so the reads through `this` stay compiled, runs of whole rows (`v[2:1]`,
/// `v[r+:2]`) and elements of a signed named type (§7.4.1) among them. Methods
/// of a class below the top are not compiled.
#[test]
fn packed_property_selects_through_this_compile() {
    let (_, stderr) = run("class_property_row_selects", SITES);
    let reads = [".read_this", ".elements_this"];
    for read in reads {
        let compiled = format!("runs-compiled scope=unit_derived{read}");
        assert!(stderr.contains(&compiled), "{compiled}:\n{stderr}");
    }
    for line in stderr.lines() {
        assert!(
            !reads.iter().any(|read| line.contains(read))
                || line.contains("scope=u.sub_")
                || line.contains("runs-compiled"),
            "{line}"
        );
    }
}

/// A select that needs no dimensions (one range that counts from 0, a signal
/// of an interface, a property of a class with parameters) is not left to the
/// interpreter because the dimensions of other properties are not known.
#[test]
fn selects_that_count_from_zero_compile() {
    let (_, stderr) = run("class_property_row_operands", SITES);
    for method in [
        "param.selects",
        "heir.rows_this",
        "heir.signed_this",
        "heir.runs_this",
    ] {
        let scope = format!("scope={method}");
        let lines: Vec<_> = stderr.lines().filter(|l| l.contains(&scope)).collect();
        assert!(
            !lines.is_empty() && lines.iter().all(|l| l.contains("runs-compiled")),
            "{method}: {lines:#?}"
        );
    }
}
