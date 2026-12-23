//! §11.4.13, §12.5.4, §26.3: functions that test set membership (`inside`)
//! against constants, and package functions whose body names the package's
//! own function or parameter by its bare name, are pure, so they compile
//! inline. `inside` made a function impure, so it ran in the interpreter at
//! every call; a range, a variable, a formal named like a parameter, an
//! array or a wildcard member still does. A package function whose bare
//! call shares its name with a function that writes state elsewhere (the
//! calling module's own, or one the module imports from another package)
//! was impure, since the purity check judged that one; so was one that
//! reads its package's parameter by its bare name, which the check took for
//! state, and every function calling either. A `P::f` call is judged by P's
//! own f, not by whichever f the bare name names. The `T|` lines of the
//! first and third tests are Verilator 5.046's, and those of the last
//! Icarus 13.0's (Verilator 5.046 gives the same). Those of the 4-state test
//! are the interpreter's, which follow the LRM (Verilator keeps no x or z).

use std::path::PathBuf;
use std::process::Command;

/// Run `file` (under tests/perf) with inline-failure and fallback reports:
/// its `T|` lines, sorted when `sort`, and every report line that names an
/// impure callee or a function that did not inline.
fn run(file: &str, sort: bool) -> (Vec<String>, Vec<String>) {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/perf")
        .join(file);
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "top"])
        .arg(&source)
        .env("XEZIM_PROBE_INLINE", "1")
        .env("XEZIM_FALLBACK_SITES", "1")
        .output()
        .expect("run xezim");
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "simulation failed:\n{text}");
    let mut t: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("T|"))
        .map(str::to_string)
        .collect();
    if sort {
        t.sort();
    }
    let impure = text
        .lines()
        .filter(|l| l.starts_with("[INLINE-FAIL]") || l.contains("Expr_Call_impure"))
        .map(str::to_string)
        .collect();
    (t, impure)
}

/// The `fn <name> reason=<why>` of each `[INLINE-FAIL]` line, once each.
fn inline_fails(report: &[String]) -> Vec<String> {
    let mut fails: Vec<String> = report
        .iter()
        .filter_map(|l| l.strip_prefix("[INLINE-FAIL] "))
        .map(str::to_string)
        .collect();
    fails.sort();
    fails.dedup();
    fails
}

const INSIDE: &[&str] = &[
    "T|0 01 01 0 | 10100 11 | 11100 00 | 11 00 1 0",
    "T|1 10 01 1 | 11000 01 | 00011 11 | 01 11 1 1",
    "T|2 ab 02 2 | 00010 11 | 00001 11 | 11 11 1 0",
    "T|3 2f 2f 3 | 01111 11 | 11100 11 | 11 11 1 1",
    "T|4 ff 04 4 | 00110 11 | 10000 11 | 11 11 1 0",
    "T|5 f1 05 5 | 00100 01 | 10000 11 | 01 11 1 0",
    "T|6 44 44 6 | 00000 11 | 01110 11 | 11 11 0 0",
    "T|7 55 07 7 | 00100 10 | 00000 10 | 10 10 1 0",
    "T|8 f2 08 8 | 00010 11 | 10000 11 | 11 11 1 0",
    "T|9 01 01 9 | 10100 11 | 11100 00 | 11 00 0 0",
    "T|10 10 0a a | 11000 01 | 00011 11 | 01 11 1 1",
    "T|11 ab 0b b | 00010 11 | 00001 11 | 11 11 1 0",
    "T|12 2f 2f c | 01110 11 | 11100 11 | 11 11 1 1",
    "T|13 ff 0d d | 00110 11 | 10000 11 | 11 11 1 0",
    "T|14 f1 0e e | 00100 01 | 10000 11 | 01 11 1 0",
    "T|15 44 44 f | 00000 11 | 01110 11 | 11 11 1 0",
    "T|16 55 10 0 | 00100 10 | 00000 10 | 10 10 1 0",
    "T|17 09 11 1 | 00100 11 | 00000 00 | 11 00 1 0",
    "T|18 01 01 2 | 10100 11 | 11100 00 | 11 00 1 0",
    "T|19 10 13 3 | 11001 01 | 00011 11 | 01 11 1 1",
    "T|20 ab 14 4 | 00010 11 | 00001 11 | 11 11 1 0",
    "T|21 2f 2f 5 | 01110 11 | 11100 11 | 11 11 1 1",
    "T|22 ff 16 6 | 00110 11 | 10000 11 | 11 11 0 0",
    "T|23 f1 17 7 | 00100 01 | 10000 11 | 01 11 1 0",
    "T|24 44 44 8 | 00000 11 | 01110 11 | 11 11 1 0",
    "T|25 55 19 9 | 00100 10 | 00000 10 | 10 10 0 0",
    "T|26 20 1a a | 01000 11 | 10010 11 | 11 11 1 1",
    "T|27 01 01 b | 10100 11 | 11100 00 | 11 00 1 0",
    "T|28 10 1c c | 11000 01 | 00011 11 | 01 11 1 1",
    "T|29 ab 1d d | 00010 11 | 00001 11 | 11 11 1 0",
    "T|30 2f 2f e | 01110 11 | 11100 11 | 11 11 1 1",
    "T|31 ff 1f f | 00110 11 | 10000 11 | 11 11 1 0",
    "T|32 f1 20 0 | 00100 01 | 10000 11 | 01 11 1 0",
    "T|33 44 44 1 | 00000 11 | 01110 11 | 11 11 1 0",
    "T|34 55 22 2 | 00100 10 | 00000 10 | 10 10 1 0",
    "T|35 37 23 3 | 00111 11 | 00000 11 | 11 11 1 0",
    "T|36 01 01 4 | 10100 11 | 11100 00 | 11 00 1 0",
    "T|37 10 25 5 | 11000 01 | 00011 11 | 01 11 1 1",
    "T|38 ab 26 6 | 00010 11 | 00001 11 | 11 11 0 0",
    "T|39 2f 2f 7 | 01110 11 | 11100 11 | 11 11 1 1",
];

const INSIDE_4STATE: &[&str] = &[
    "T|0 10101x11 x110 | i=00x111x 1x | 00x111x 00x111x 00x111x 1x",
    "T|1 xxxx0001 10z1 | i=x01110x xx | x01110x x01110x x01110x xx",
    "T|2 000000z1 0010 | i=x0x11x1 0x | x0x11x1 x0x11x1 x0x11x1 0x",
    "T|3 1x000000 0011 | i=0001101 0x | 0001101 0001101 0001101 0x",
    "T|4 z1010101 0100 | i=0011101 0x | 0011101 0011101 0011101 0x",
    "T|5 0010x000 x110 | i=0x0110x 0x | 0x0110x 0x0110x 0x0110x 0x",
    "T|6 01000011 10z1 | i=000111x 00 | 000111x 000111x 000111x 00",
    "T|7 01101000 0111 | i=0001101 00 | 0001101 0001101 0001101 00",
    "T|8 10101x11 1000 | i=00x1111 1x | 00x1111 00x1111 00x1111 1x",
    "T|9 xxxx0001 1001 | i=x011100 xx | x011100 x011100 x011100 xx",
    "T|10 000000z1 x110 | i=x0x11xx 0x | x0x11xx x0x11xx x0x11xx 0x",
    "T|11 1x000000 10z1 | i=000110x 0x | 000110x 000110x 000110x 0x",
    "T|12 z1010101 1100 | i=0011101 0x | 0011101 0011101 0011101 0x",
    "T|13 0010x000 1101 | i=0x01101 0x | 0x01101 0x01101 0x01101 0x",
    "T|14 00110101 1110 | i=0011101 00 | 0011101 0011101 0011101 00",
    "T|15 01011010 x110 | i=000111x 00 | 000111x 000111x 000111x 00",
    "T|16 10101x11 10z1 | i=00x111x 1x | 00x111x 00x111x 00x111x 1x",
    "T|17 xxxx0001 0001 | i=x011101 xx | x011101 x011101 x011101 xx",
    "T|18 000000z1 0010 | i=x0x11x1 0x | x0x11x1 x0x11x1 x0x11x1 0x",
    "T|19 1x000000 0011 | i=0001101 0x | 0001101 0001101 0001101 0x",
    "T|20 z1010101 x110 | i=001110x 0x | 001110x 001110x 001110x 0x",
    "T|21 0010x000 10z1 | i=0x0110x 0x | 0x0110x 0x0110x 0x0110x 0x",
    "T|22 00100111 0110 | i=0011110 01 | 0011110 0011110 0011110 01",
    "T|23 01001100 0111 | i=0001101 00 | 0001101 0001101 0001101 00",
];

const PACKAGE_CALLS: &[&str] = &[
    "T|d0 07 | 04 04 04 | 0",
    "T|d1 2a | 2b 2b 2b | 0",
    "T|d2 4d | 42 42 42 | 0",
    "T|d3 70 | 71 71 71 | 0",
    "T|t0 02 | 03 03 03 | 0",
    "T|t1 33 | 30 30 30 | 0",
    "T|t2 64 | 65 65 65 | 0",
    "T|t3 95 | 8a 8a 8a | 0",
];

const PACKAGE_PARAMS: &[&str] = &[
    "T|0 05 | 1 1 | 45 06 0c 4a 08 40 | 22 28 | 3a 2c 3d 06 3",
    "T|1 2a | 1 0 | 6a 2b 27 6f 2d 40 | 05 30 | 17 2c 87 2b 6",
    "T|2 4f | 1 1 | 8f 50 42 14 52 c0 | 68 b8 | 74 14 d1 50 9",
    "T|3 74 | 1 1 | b4 75 7d 39 77 c0 | 73 e8 | 49 cc 1b 75 12",
    "T|4 99 | 1 1 | d9 9a 98 de 9c 40 | d6 70 | a6 0c 65 9a 15",
    "T|5 be | 1 0 | fe bf b3 83 c1 40 | b9 78 | 83 4c af bf 18",
    "T|6 e3 | 1 1 | 23 e4 ee a8 e6 c0 | dc c0 | e0 14 f9 e4 21",
    "T|7 08 | 1 1 | 48 09 09 4d 0b 40 | 27 30 | 35 2c 43 09 24",
    "T|8 2d | 1 1 | 6d 2e 24 72 30 40 | 0a 38 | 12 2c 8d 2e 27",
    "T|9 52 | 1 0 | 92 53 5f 17 55 c0 | 6d c0 | 6f 0c d7 53 30",
    "T|10 77 | 0 0 | b7 78 7a 3c 7a c0 | 70 e8 | 4c c4 21 78 33",
    "T|11 9c | 0 0 | dc 9d 95 e1 9f 40 | db 78 | a1 0c 6b 9d 36",
    "T|12 c1 | 0 0 | 01 c2 d0 86 e2 c0 | fe c0 | fe 2c b5 c2 39",
    "T|13 e6 | 0 0 | 26 e7 eb ab 07 c0 | c1 a8 | db 2c ff e7 42",
    "T|14 0b | 0 0 | 4b 0c 06 50 2c 40 | 24 30 | 38 24 49 0c 45",
    "T|15 30 | 0 0 | 70 31 41 75 51 40 | 0f 40 | 0d 4c 93 31 48",
    "T|16 55 | 0 0 | 95 56 5c 1a 76 c0 | 92 e8 | 6a 0c dd 56 51",
    "T|17 7a | 0 0 | ba 7b 77 3f 9b c0 | 75 f0 | 47 cc 27 7b 54",
    "T|18 9f | 0 0 | df a0 92 e4 c0 40 | d8 78 | a4 14 71 a0 57",
    "T|19 c4 | 0 0 | 04 c5 cd 89 e5 c0 | e3 a8 | f9 2c bb c5 60",
    "T|20 e9 | 0 0 | 29 ea e8 ae 0a c0 | c6 b0 | d6 2c 05 ea 63",
    "T|21 0e | 0 0 | 4e 0f 03 53 2f 40 | 29 38 | 33 2c 4f 0f 66",
    "T|22 33 | 0 0 | 73 34 3e 78 54 40 | 0c 40 | 10 54 99 34 69",
    "T|23 58 | 0 0 | 98 59 59 1d 79 c0 | 97 f0 | 65 0c e3 59 72",
];

/// Functions with literal, parameter and enum-label members (and a package
/// one, `~(val inside {T, F})`), and a `case … inside` with constant
/// items, inline; those with a range, a variable, a formal named like a
/// parameter, an unpacked array or a wildcard member do not.
#[test]
fn set_membership_with_constants_inlines() {
    let (t, report) = run("inside_purity.sv", false);
    assert_eq!(t, INSIDE);
    assert_eq!(
        inline_fails(&report),
        [
            "fn g_arr reason=impure",
            "fn g_case reason=impure",
            "fn g_range reason=impure",
            "fn g_shadow reason=impure",
            "fn g_var reason=impure",
            "fn g_wild reason=impure"
        ],
        "{report:#?}"
    );
}

#[test]
fn set_membership_with_x_and_z() {
    let (t, report) = run("inside_purity_4state.sv", false);
    assert_eq!(t, INSIDE_4STATE);
    assert_eq!(
        inline_fails(&report),
        ["fn g_wild reason=impure"],
        "{report:#?}"
    );
}

#[test]
fn package_bare_calls_judged_in_their_package() {
    let (t, impure) = run("package_call_purity.sv", true);
    assert_eq!(t, PACKAGE_CALLS);
    assert!(impure.is_empty(), "{impure:#?}");
}

/// The module's `txn_supported` calls `pk::modifiable`, which reads its
/// package's `CACHE_MODIFIABLE` by its bare name; `p::f` reaches `q::h`
/// through p's bare `g`, and each reads its own package's `X`; a formal, a
/// local and a block variable hide a package parameter of the same name.
/// Of three functions named `sel`, `q2::sel` writes state, so `wq`, which
/// calls it, stays impure and runs it once per call (the last column
/// counts them); `wp`, which calls the pure `p2::sel`, inlines.
#[test]
fn package_parameters_and_qualified_calls_judged_in_their_package() {
    let (t, report) = run("package_param_purity.sv", false);
    assert_eq!(t, PACKAGE_PARAMS);
    assert_eq!(
        inline_fails(&report),
        ["fn wq reason=impure"],
        "{report:#?}"
    );
}
