//! IEEE 1800-2023 §11.5.1, §11.4.12, §6.24.1, §13.4: a call of a function with
//! effects inlines where it runs exactly once: in the operand of a cast, in a
//! concatenation and in the base of an indexed part-select, for a target that
//! is an element or a part, in a `return`, and with a `string` argument
//! (§13.5.1). The calls run as often and in the same order as in the
//! interpreter.

use std::process::Command;

/// Run `src` (top `top`) with `env`; return its `CHECK` lines and the reasons
/// why something was left to the interpreter.
fn run(src: &str, env: &[(&str, &str)]) -> (Vec<String>, String) {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_effects_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let path = dir.join("design.sv");
    std::fs::write(&path, src).expect("write design");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    cmd.args(["--simulate", "-s", "top", "--no-cache"])
        .arg(&path)
        .env("XEZIM_FALLBACK_SITES", "1");
    for v in [
        "XEZIM_COMPILE_METHODS",
        "XEZIM_METHOD_TIER",
        "XEZIM_TWO_STATE",
        "XEZIM_REG_REUSE_FROM",
    ] {
        cmd.env_remove(v);
    }
    let out = cmd.envs(env.iter().copied()).output().expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "simulation failed:\n{stdout}\n{stderr}"
    );
    let pick = |mark: &str| {
        stdout
            .lines()
            .chain(stderr.lines())
            .filter(|l| l.starts_with(mark))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    (pick("CHECK "), pick("[FALLBACK]").join("\n"))
}

const MODES: [&[(&str, &str)]; 4] = [
    &[],
    &[("XEZIM_COMPILE_METHODS", "0")],
    &[("XEZIM_METHOD_TIER", "0")],
    &[("XEZIM_TWO_STATE", "0")],
];

const SRC: &str = r#"module top;
  int fails; int calls; string last;
  function automatic longint chk(longint v, longint lo, longint hi, string f, int line);
    calls = calls + 1;
    if (v < lo || v > hi) begin
      fails = fails + 1; last = f;
      $display("CHECK fail %s:%0d: %0d not in %0d to %0d", f, line, v, lo, hi);
    end
    return v;
  endfunction
  function automatic int bump(int d);
    calls = calls + d;
    return calls;
  endfunction
  logic [63:0] d; logic [7:0] b, mem [0:7]; logic [31:0] q; int x; longint y; logic k; int i;
  logic signed [15:0] sg; logic [4:0] n5; int z;
  always @(k) begin
    x = int'(chk(y, 0, 20, "cast.vhd", 1));
    n5 = 5'(chk(y + 1, 0, 20, "size.vhd", 2));
    b = d[int'(chk(y, 0, 20, "part.vhd", 3)) * 2 +: 8];
    q = {8'(bump(1)), 8'(bump(2)), d[bump(0) -: 4], 12'h5a5};
    sg = $signed(8'(bump(100)));
    z = $unsigned(bump(1)) + int'(bump(1));
    mem[x[2:0]] = 8'(bump(3));
    d[x[1:0] * 8 +: 8] = 8'(chk(y * 3, 0, 255, "tgt.vhd", 4));
    if (longint'(chk(y, 1, 9, "if.vhd", 5)) > 4) i = i + 1;
    i = (y > 2) ? int'(bump(5)) : i;
    i = (int'(chk(y, 0, 5, "cond.vhd", 6)) > 2) ? 50 : i;
  end
  always @(k) #2 $display("CHECK x=%0d n5=%0d b=%h q=%h sg=%0d z=%0d m=%h d=%h i=%0d calls=%0d fails=%0d last=%s",
     x, n5, b, q, sg, z, mem[x[2:0]], d, i, calls, fails, last);
  initial begin
    k = 0; calls = 0; fails = 0; i = 0; d = 64'h0123_4567_89ab_cdef; y = 0;
    for (int t = 0; t < 8; t++) begin
      #5 y = (t * 7) % 23 - (t == 5 ? 30 : 0);
      if (t == 6) d[9:4] = 6'bx01z1x;
      k = (t % 2 == 0) ? 1'b1 : 1'b0;
      if (t == 0) k = 1;
    end
    #5 $finish;
  end
endmodule
"#;

/// Worked out by hand from the order of the calls.
const EXPECTED: &[&str] = &[
    "CHECK fail if.vhd:5: 0 not in 1 to 9",
    "CHECK x=0 n5=1 b=ef q=0406d5a5 sg=106 z=215 m=6f d=0123456789abcd00 i=0 calls=114 fails=1 last=if.vhd",
    "CHECK fail if.vhd:5: 0 not in 1 to 9",
    "CHECK x=0 n5=1 b=00 q=7678x5a5 sg=-36 z=443 m=e1 d=0123456789abcd00 i=0 calls=228 fails=2 last=if.vhd",
    "CHECK fail cond.vhd:6: 7 not in 0 to 5",
    "CHECK x=7 n5=8 b=af q=e8eax5a5 sg=78 z=671 m=53 d=0123456715abcd00 i=50 calls=347 fails=3 last=cond.vhd",
    "CHECK fail if.vhd:5: 14 not in 1 to 9",
    "CHECK fail cond.vhd:6: 14 not in 0 to 5",
    "CHECK x=14 n5=15 b=71 q=5f61x5a5 sg=-59 z=909 m=ca d=01234567152acd00 i=50 calls=466 fails=5 last=cond.vhd",
    "CHECK fail cast.vhd:1: 21 not in 0 to 20",
    "CHECK fail size.vhd:2: 22 not in 0 to 20",
    "CHECK fail part.vhd:3: 21 not in 0 to 20",
    "CHECK fail if.vhd:5: 21 not in 1 to 9",
    "CHECK fail cond.vhd:6: 21 not in 0 to 5",
    "CHECK x=21 n5=22 b=d1 q=d6d8x5a5 sg=60 z=1147 m=41 d=01234567152a3f00 i=50 calls=585 fails=10 last=cond.vhd",
    "CHECK x=5 n5=6 b=8f q=4d4fx5a5 sg=-77 z=1385 m=b8 d=01234567152a0f00 i=50 calls=704 fails=10 last=cond.vhd",
    "CHECK fail cast.vhd:1: -18 not in 0 to 20",
    "CHECK fail size.vhd:2: -17 not in 0 to 20",
    "CHECK fail part.vhd:3: -18 not in 0 to 20",
    "CHECK fail tgt.vhd:4: -54 not in 0 to 255",
    "CHECK fail if.vhd:5: -18 not in 1 to 9",
    "CHECK fail cond.vhd:6: -18 not in 0 to 5",
    "CHECK x=-18 n5=15 b=xx q=c4c6x5a5 sg=42 z=1623 m=2f d=0123456715ca0f00 i=50 calls=818 fails=16 last=cond.vhd",
    "CHECK fail if.vhd:5: 19 not in 1 to 9",
    "CHECK fail cond.vhd:6: 19 not in 0 to 5",
    "CHECK x=19 n5=20 b=15 q=3638x5a5 sg=-100 z=1851 m=a1 d=0123456739ca0XX0 i=50 calls=937 fails=18 last=cond.vhd",
    "CHECK x=3 n5=4 b=3X q=adafx5a5 sg=19 z=2089 m=18 d=0123456709ca0XX0 i=50 calls=1056 fails=18 last=cond.vhd",
];

#[test]
fn calls_with_effects_run_once_and_in_order() {
    for env in MODES {
        let (checks, sites) = run(SRC, env);
        assert_eq!(checks, EXPECTED, "{env:?}");
        // The bit-select of the concatenation is a part-select that counts
        // down from a call; only the operands of `+` stay.
        let left = sites.matches("reason=Expr_Call_impure").count();
        assert!(left <= 2, "{env:?}: {left} calls are interpreted:\n{sites}");
    }
}

/// §13.4.1: the value of a `return` with a call in it.
#[test]
fn a_returned_call_inlines() {
    let src = r#"
module top;
  int calls, fails, r; logic [63:0] d; logic [7:0] m [0:3]; logic k;
  function automatic longint chk(longint v, longint hi, string f);
    calls = calls + 1;
    if (v > hi) begin fails = fails + 1; return hi; end
    return v;
  endfunction
  function automatic int low(int n);
    return int'(chk(n, 9, "low"));
  endfunction
  function automatic logic [7:0] part(int n);
    return d[int'(chk(n, 7, "part")) * 8 +: 8];
  endfunction
  always @(k) begin
    r = low(calls + 8);
    m[calls[1:0]] = part(calls + 5);
    d[calls[2:0] * 8 +: 8] = {4'(low(3)), 4'(low(calls))};
  end
  initial begin
    d = 64'h0123_4567_89ab_cdef; calls = 0; fails = 0;
    foreach (m[i]) m[i] = 0;
    for (int n = 0; n < 3; n++) begin
      #1 k = n[0];
      #1 $display("CHECK r=%0d d=%h m=%h%h%h%h calls=%0d fails=%0d", r, d, m[0], m[1], m[2], m[3], calls, fails);
    end
    $finish;
  end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            [
                "CHECK r=8 d=0123453389abcdef m=00002300 calls=4 fails=0",
                "CHECK r=9 d=0123453389abcd37 m=00000100 calls=8 fails=2",
                "CHECK r=9 d=0123453989abcd37 m=00000100 calls=12 fails=5",
            ],
            "{env:?}"
        );
        assert!(!sites.contains("Expr_Call_impure"), "{env:?}:\n{sites}");
    }
}
