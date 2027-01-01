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

use std::process::Command;

fn run(env: &[(&str, &str)]) -> (String, String) {
    let fixture = format!(
        "{}/tests/classes/class_property_row_selects.sv",
        env!("CARGO_MANIFEST_DIR")
    );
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
    let (stdout, _) = run(env);
    assert!(
        stdout.contains("DONE: 17408 checks, 0 errors"),
        "{env:?}:\n{stdout}"
    );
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

/// A reference model that fetches operands bit by bit spends its time here,
/// so the reads through `this` stay compiled. Only a run of whole elements
/// (`v[2:1]`, `v[r+:2]`) is left to the interpreter. Methods of a class below
/// the top are not compiled.
#[test]
fn packed_property_selects_through_this_compile() {
    let (_, stderr) = run(&[("XEZIM_METHOD_TIER", "0"), ("XEZIM_FALLBACK_SITES", "1")]);
    assert!(
        stderr.contains("runs-compiled scope=unit_derived.read_this"),
        "{stderr}"
    );
    for line in stderr.lines() {
        assert!(
            !line.contains(".read_this")
                || line.contains("scope=u.sub_")
                || line.contains("runs-compiled")
                || line.contains("range_sel_member_elements"),
            "{line}"
        );
    }
}
