//! IEEE 1800-2023 §6.20, §23.9: a function of the top module that reads the
//! module's parameters and localparams compiles. A name that the function, a
//! function inlined into it or the package of a called function declares is
//! still that declaration.

use std::process::Command;

/// Run `src` (top `top`) with `env`; return its `CHECK` lines and the reasons
/// why something was left to the interpreter.
fn run(src: &str, env: &[(&str, &str)]) -> (Vec<String>, String) {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_fn_param_{}_{}",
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

const SRC: &str = r#"localparam int UNIT = 7;
localparam int UNIT_B = 11;
function automatic int unit_fn(int a);
  return a + UNIT + UNIT_B;
endfunction
package pk;
  localparam int P = 1000;
  function automatic int pkg_fn(int a);
    return a + P;
  endfunction
endpackage
module top #(parameter int P = 5, parameter logic signed [7:0] SX = 8'sb1000_0x1z);
  typedef enum logic [1:0] {E0, E1, E2} en_t;
  localparam int SAME = 100;
  localparam bit [3:0] NIB = 4'hc;
  localparam bit signed [3:0] SNIB = 4'hc;
  localparam bit [0:7] ASC = 8'h1e;
  localparam bit [99:0] WIDE = {4'h9, 64'h0123_4567_89ab_cdef, 32'hdead_beef};
  localparam longint L = -64'sd5_000_000_000;
  localparam byte B = -3;
  localparam byte unsigned UB = 253;
  localparam string S = "str";
  localparam real R = 2.5;
  localparam en_t E = E2;
  localparam bit [1:0][7:0] PP = 16'h1234;
  localparam SELF = 9;
  int v; logic [99:0] w; logic signed [15:0] sx; longint l; int n;
  string s; real r; en_t e; logic [7:0] el;

  function automatic void plain();
    v = P; w = WIDE; l = L; sx = SX;
  endfunction
  function automatic int sum(int a);
    return a + P + NIB + SNIB + B + UB + SAME;
  endfunction
  function automatic int hidden(int P);
    int NIB;
    NIB = P + 1;
    for (int B = 0; B < 3; B++) NIB = NIB + B;
    return NIB + P;
  endfunction
  function automatic int nested(int a);
    return sum(a) + hidden(a) + unit_fn(a) + pk::pkg_fn(a) + SAME;
  endfunction
  function automatic void other();
    s = S; r = R; e = E; el = PP[1]; n = SELF; v = ASC[1:4];
  endfunction
  function automatic void sel(int i);
    v = ASC[i]; n = WIDE[i +: 8]; el = NIB;
  endfunction
  initial begin
    repeat (3) begin
      plain(); $display("CHECK plain v=%0d w=%h l=%0d sx=%b", v, w, l, sx);
      $display("CHECK sum %0d hidden %0d nested %0d unit %0d", sum(1), hidden(2), nested(3), unit_fn(4));
      other(); $display("CHECK other s=%s r=%0.2f e=%s el=%h n=%0d v=%b", s, r, e.name(), el, n, v);
      sel(3); $display("CHECK sel v=%0d n=%h el=%h", v, n, el);
    end
    $finish;
  end
endmodule
"#;

/// Verilator prints the same, but for the x and z digits of `sx`, which it
/// doesn't have.
const EXPECTED: [&str; 4] = [
    "CHECK plain v=5 w=90123456789abcdefdeadbeef l=-5000000000 sx=1111111110000x1z",
    "CHECK sum 636 hidden 8 nested 1772 unit 22",
    "CHECK other s=str r=2.50 e=E2 el=12 n=9 v=00000000000000000000000000000011",
    "CHECK sel v=1 n=000000dd el=0c",
];

#[test]
fn a_function_reads_the_parameters_of_the_top_module() {
    for env in MODES {
        let (checks, _) = run(SRC, env);
        let expected = EXPECTED.repeat(3);
        assert_eq!(checks, expected, "{env:?}");
    }
}

/// Integer and one-vector parameters of every width and sign are constants of
/// the compiled function, here one that can't be inlined because it calls
/// itself. The bit-select makes the sum unsigned, so the `byte` -3 counts as
/// 253 (§11.8.2).
#[test]
fn a_recursive_function_that_reads_integral_parameters_compiles() {
    let src = r#"
module top #(parameter int P = 5, parameter logic signed [7:0] SX = 8'sb1000_0x1z);
  localparam bit [0:7] ASC = 8'h1e;
  localparam bit [99:0] WIDE = {4'h9, 64'h0123_4567_89ab_cdef, 32'hdead_beef};
  localparam byte B = -3;
  int v; logic [99:0] w; logic signed [15:0] sx; logic k;
  function automatic int deep(int i);
    if (i == 3) return P + B + ASC[i];
    w = WIDE; sx = SX;
    return deep(i + 1);
  endfunction
  always @(k) v = deep(0);
  initial begin
    #1 k = 1;
    #1 $display("CHECK v=%0d w=%h sx=%b", v, w, sx);
    $finish;
  end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            ["CHECK v=259 w=90123456789abcdefdeadbeef sx=1111111110000x1z"],
            "{env:?}"
        );
        assert!(!sites.contains("free_fn_pkg_variable"), "{env:?}:\n{sites}");
    }
    // Without tiers the function compiles at its first call.
    let (_, sites) = run(src, &[("XEZIM_METHOD_TIER", "0")]);
    assert!(
        sites.contains("runs-compiled scope=__free_fn__.deep"),
        "{sites}"
    );
}

/// §11.6.1: in an `int` function or target the wider signed operand of a sum
/// sizes a shift or a division beside it. §11.4.3: a factor of 70 bits whose
/// low 64 bits are 1 isn't 1. Lines 0 to 9 are functions that compile because
/// they may read a parameter, the others are statements of the block. The
/// expected values are Verilator's.
#[test]
fn a_parameter_sizes_the_expression_it_stands_in() {
    let src = r#"
module top;
  localparam longint PL = 5;
  localparam bit [69:0] PW = 70'h20_0000_0000_0000_0001;
  localparam byte PB = -3;
  localparam bit [3:0] PC = 4'hf;
  localparam int unsigned PI = 32'hffff_fff0;
  localparam shortint PJ = -300;
  logic k = 0; byte a = -37; longint vl = 5; int r; bit [95:0] v [17];
  function automatic bit [95:0] reduced1(int n);
    if (n > 0) return reduced1(n - 1);
    return $signed(({(1'b1 / PC), (PI - PC)} - ((PJ | PC) | (PW * PW))));
  endfunction
  function automatic int reduced2(int n, byte la);
    if (n > 0) return reduced2(n - 1, la);
    return ((((~(PB)) / 3) ^ $signed({2'd2, PI})) - ((la >> 3) >> 5));
  endfunction
  function automatic bit [95:0] concat(int n, byte la);
    if (n > 0) return concat(n - 1, la);
    return {(PW * PW), la};
  endfunction
  function automatic int divide(int n, byte la);
    if (n > 0) return divide(n - 1, la);
    return (PL / 3) + (la >> 4);
  endfunction
  function automatic bit compare(int n);
    if (n > 0) return compare(n - 1);
    return (PW * PW) < 8'd9;
  endfunction
  function automatic int shift(int n, byte la);
    if (n > 0) return shift(n - 1, la);
    return (la >> 1) + PL;
  endfunction
  function automatic int local_shift(int n, byte la);
    int t;
    if (n > 0) return local_shift(n - 1, la);
    t = PL - (la >> 1);
    return t;
  endfunction
  function automatic int select(int n);
    if (n > 0) return select(n - 1);
    case (PW * PW) 1: return 1; default: return 2; endcase
  endfunction
  function automatic int arm(int n, byte la);
    if (n > 0) return arm(n - 1, la);
    return PL + (la[0] ? -(la >> 1) : la % 5);
  endfunction
  function automatic int negative(int n, byte la);
    if (n > 0) return negative(n - 1, la);
    return ((la >> 1) + PL) >>> 2;
  endfunction
  always @(posedge k) begin
    v[0] = reduced1(1); v[1] = reduced2(1, a); v[2] = concat(1, a); v[3] = divide(1, a);
    v[4] = compare(1); v[5] = shift(1, a); v[6] = local_shift(1, a); v[7] = select(1);
    v[8] = arm(1, a); v[9] = negative(1, a);
    r = (a >> 1) + PL; v[10] = r; r = (a >> 1) + vl; v[11] = r; r = vl ^ (a >> 1); v[12] = r;
    r = -(a >> 1) - vl; v[13] = r; v[14] = {(PW * PW), 8'd1};
    r = (a >>> 1) + vl; v[15] = r; r = (a / 2) * vl; v[16] = r;
  end
  initial begin
    #1 k = 1;
    #1 foreach (v[i]) $display("CHECK %0d %h", i, v[i]);
    $finish;
  end
endmodule
"#;
    let expected = [
        "CHECK 0 0000000000000000ffff0102",
        "CHECK 1 fffffffffffffffffbfffff1",
        "CHECK 2 0000000000000000000001db",
        "CHECK 3 fffffffffffffffffffffffe",
        "CHECK 4 000000000000000000000001",
        "CHECK 5 fffffffffffffffffffffff2",
        "CHECK 6 000000000000000000000018",
        "CHECK 7 000000000000000000000001",
        "CHECK 8 000000000000000000000018",
        "CHECK 9 fffffffffffffffffffffffc",
        "CHECK 10 fffffffffffffffffffffff2",
        "CHECK 11 fffffffffffffffffffffff2",
        "CHECK 12 ffffffffffffffffffffffe8",
        "CHECK 13 00000000000000000000000e",
        "CHECK 14 000000000000000000000101",
        "CHECK 15 fffffffffffffffffffffff2",
        "CHECK 16 ffffffffffffffffffffffa6",
    ];
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(checks, expected, "{env:?}");
        assert!(!sites.contains("free_fn_pkg_variable"), "{env:?}:\n{sites}");
    }
}

/// §11.5.1, §11.4.12.1: a bound, a width and a replication count made of the
/// top module's parameters are constants of the compiled function.
#[test]
fn a_parameter_is_a_constant_bound() {
    let src = r#"
module top #(parameter int PB = 3, parameter int PC = 2, parameter bit [7:0] PL = 7);
  logic k = 0; logic [31:0] a = 32'h89abcdef; int v [5];
  function automatic int part(int n, logic [31:0] x);
    if (n > 0) return part(n - 1, x);
    return x[n +: PB];
  endfunction
  function automatic int repeated(int n, logic [31:0] x);
    if (n > 0) return repeated(n - 1, x);
    return {PC{x[3:0]}};
  endfunction
  function automatic int looped(int n, logic [31:0] x);
    int s = 0;
    if (n > 0) return looped(n - 1, x);
    for (int i = 0; i < PB; i++) s += x[i*PC +: PC];
    return s;
  endfunction
  function automatic int declared(int n, logic [31:0] x);
    logic [PL:0] t;
    if (n > 0) return declared(n - 1, x);
    t = x; t[PB:PC] = 0;
    return t;
  endfunction
  function automatic int hidden(int n, logic [31:0] x, int PB);
    if (n > 0) return hidden(n - 1, x, PB);
    return x[PC*PL-PB -: $clog2(PL)];
  endfunction
  always @(posedge k) begin
    v[0] = part(1, a); v[1] = repeated(1, a); v[2] = looped(1, a); v[3] = declared(1, a);
    v[4] = hidden(1, a, 2);
  end
  initial begin
    #1 k = 1;
    #1 $display("CHECK %h %h %h %h %h", v[0], v[1], v[2], v[3], v[4]);
    $finish;
  end
endmodule
"#;
    for env in MODES {
        let (checks, _) = run(src, env);
        assert_eq!(
            checks,
            ["CHECK 00000007 000000ff 00000008 000000e3 00000003"],
            "{env:?}"
        );
    }
    let (_, sites) = run(src, &[("XEZIM_METHOD_TIER", "0")]);
    for name in ["part", "repeated", "looped", "declared", "hidden"] {
        assert!(
            sites.contains(&format!("runs-compiled scope=__free_fn__.{name}")),
            "{name}:\n{sites}"
        );
    }
    assert!(!sites.contains("RangeSelect_width_nonconst"), "{sites}");
}
