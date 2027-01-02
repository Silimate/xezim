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
  logic [63:0] d; logic [7:0] b, mem [0:7]; logic [31:0] q; int x; longint y; logic k = 0; int i;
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
    #1 calls = 0; fails = 0; i = 0; d = 64'h0123_4567_89ab_cdef; y = 0; k = 1;
    for (int t = 0; t < 8; t++) begin
      #5 y = (t * 7) % 23 - (t == 5 ? 30 : 0);
      if (t == 6) d[9:4] = 6'bx01z1x;
      k = ~k;
    end
    #5 $finish;
  end
endmodule
"#;

/// Worked out by hand from the order of the calls. Verilator prints the same,
/// but for the x digits, which it doesn't have. For that comparison the `z`
/// has to be a 1, because it makes Verilator drive `d` as a tri-state net, and
/// the blocks have to wait for `posedge k or negedge k`, because Verilator runs
/// `always @(k)` once at time 0.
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

/// §11.3.5, §13.5: the order of the operands of an expression is open. In an
/// argument the interpreter's order is not that of compiled code for a
/// concatenation with several calls or reads and an array element beside a
/// call. Such a statement is left to the interpreter and prints what it did,
/// and so is a call of `st`, whose body calls a method (`w.len()`). One call
/// beside literals compiles, and runs once also in the base of a part-select
/// (§11.5.1), where the interpreter repeated it. Calls that stand only under
/// casts and operators compile everywhere, from left to right (§6.24.1).
///
/// Verilator prints the same lines, except where the order is open and it goes
/// from left to right: trace 12 for "two parts", 786 for "inner call" and 41 for
/// "one string", and the variable read after the call in "part and read" (773)
/// and "element read" (248). Both are right.
#[test]
fn calls_in_arguments_keep_their_order() {
    let src = r#"
module top;
  int n, i, x; logic [31:0] tr, v = 32'h87654321; logic k = 0;
  logic [7:0] m [0:3] = '{1, 2, 3, 4};
  function automatic int t(int z); n++; tr = {tr[27:0], z[3:0]}; return z; endfunction
  function automatic int up(int z); n++; tr = {tr[27:0], z[3:0]}; i = i + z; m[1] = z + 9; return z; endfunction
  function automatic int twice(int a); return 2 * a; endfunction
  function automatic int f(int a); n++; return a + 1; endfunction
  function automatic int g(int a, int b); n++; return a * 100 + b; endfunction
  function automatic int st(int z, string w); n++; tr = {tr[27:0], z[3:0]}; i = i + z; return z + w.len(); endfunction
  task show(string s); $display("CHECK %s %0d trace=%h calls=%0d i=%0d", s, x, tr, n, i); n = 0; tr = 0; i = 1; endtask
  always @(posedge k) begin
    n = 0; tr = 0; i = 1;
    x = f({8'(t(1)), 8'(t(2))}); show("two parts");
    x = f({8'(up(3)), i[7:0]}); show("part and read");
    x = f(t(4) ^ 33'(t(5))); show("cast on the right");
    x = g(t(6), f({8'(t(7)), 8'(t(8))})); show("inner call");
    m[2] = f(up(5) - m[1]); x = m[2]; show("element read");
    x = f({8'd1, 8'(t(9))}); show("one part");
    x = f(int'(up(10)) + 5); show("one cast");
    x = g(st(1, "abc"), st(4, "a") * 2); show("one string");
    x = f({8'(twice(3)), 8'(twice(i))}); show("no effect");
    x = f(v[(byte'(t(2)) & 7) * 4 +: 4]); show("base up");
    x = g(1, v[(byte'(t(5)) & 7) * 4 + 3 -: 4]); show("base down");
  end
  initial begin #1 k = 1; #2 $finish; end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            [
                "CHECK two parts 259 trace=00000021 calls=3 i=1",
                "CHECK part and read 770 trace=00000003 calls=2 i=4",
                "CHECK cast on the right 2 trace=00000045 calls=3 i=1",
                "CHECK inner call 2401 trace=00000687 calls=5 i=1",
                "CHECK element read 250 trace=00000005 calls=2 i=6",
                "CHECK one part 266 trace=00000009 calls=2 i=1",
                "CHECK one cast 16 trace=0000000a calls=2 i=11",
                "CHECK one string 410 trace=00000014 calls=3 i=6",
                "CHECK no effect 1539 trace=00000000 calls=1 i=1",
                "CHECK base up 4 trace=00000002 calls=2 i=1",
                "CHECK base down 106 trace=00000005 calls=2 i=1",
            ],
            "{env:?}"
        );
        let left = sites.matches("reason=Expr_Call_impure").count();
        assert_eq!(left, 6, "{env:?}: interpreted calls:\n{sites}");
    }
}

/// §11.3.5, §13.5.1, §13.5.2: no callee can change a formal or a local of the
/// function that calls it, so one call beside them compiles inside an argument
/// too. A variable of the module, or a local that the call writes through an
/// output argument, still leaves the statement to the interpreter.
#[test]
fn a_call_beside_locals_in_an_argument_inlines() {
    let src = r#"
module top;
  int n, i, x; logic k = 0;
  function automatic int up(int z); n++; i = i + z; return z; endfunction
  function automatic int set(output int z); n++; z = 50; return 6; endfunction
  function automatic int f(int a); n++; return a + 1; endfunction
  function automatic int sum(int a, int c);
    int y; y = c + 1; return f(up(2) * a + y);
  endfunction
  function automatic int pair(int a, int c); return f({8'(a), 8'(up(c))}); endfunction
  function automatic int part(int a, logic [31:0] w); return f(w[a * 4 +: 4] + up(1)); endfunction
  function automatic int shared(int a); return f(up(a) + i); endfunction
  function automatic int written(int c);
    int y; y = c; return f(set(y) + y);
  endfunction
  task show(string s); $display("CHECK %s %0d calls=%0d i=%0d", s, x, n, i); n = 0; i = 1; endtask
  always @(posedge k) begin
    n = 0; i = 1;
    x = sum(3, 4); show("local");
    x = pair(3, 4); show("formal");
    x = part(2, 32'h87654321); show("part of a formal");
    x = shared(3); show("module variable");
    x = written(4); show("output argument");
  end
  initial begin #1 k = 1; #2 $finish; end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            [
                "CHECK local 12 calls=2 i=3",
                "CHECK formal 773 calls=2 i=5",
                "CHECK part of a formal 5 calls=2 i=2",
                "CHECK module variable 8 calls=2 i=4",
                "CHECK output argument 57 calls=2 i=1",
            ],
            "{env:?}"
        );
        let left = sites.matches("reason=Expr_Call_impure").count();
        assert_eq!(left, 2, "{env:?}: interpreted calls:\n{sites}");
    }
}

/// §11.3.5, §13.4: the log of the calls in each form of operand, for a call
/// from a compiled block and for one from an `initial` block, which is
/// interpreted. The standard leaves the order open, so what counts is that the
/// block, which stores to an array element, doesn't change it, nor the value
/// of an element that a call writes. A function with one call beside operands
/// that the call cannot change is inlined.
#[test]
fn a_function_logs_the_same_order_from_every_caller() {
    let src = r#"
module top;
  int n, i; int log; logic k = 0; logic [15:0] r [0:20]; logic [7:0] m [0:3];
  function automatic int t(int z); n++; log = log * 10 + z; return z; endfunction
  function automatic int up(int z); n++; log = log * 10 + z; m[1] = 9; return z; endfunction
  function automatic logic [15:0] two(); return {8'(t(1)), 8'(t(2))}; endfunction
  function automatic logic [15:0] local_var(); logic [15:0] y; y = {8'(t(1)), 8'(t(2))}; return y; endfunction
  function automatic logic [15:0] own_name(); own_name = {8'(t(1)), 8'(t(2))}; endfunction
  function automatic logic [15:0] repeated(); return {2{4'(t(1)), 4'(t(2))}}; endfunction
  function automatic logic [15:0] around(); return 16'({4'(t(1)), 8'(t(2))}); endfunction
  function automatic logic [15:0] condition(); if ({4'(t(1)), 4'(t(2))} > 8'd17) return 7; return 8; endfunction
  function automatic logic [15:0] selector(); case ({4'(t(1)), 4'(t(2))}) 8'h12: return 7; default: return 8; endcase endfunction
  function automatic logic [15:0] beside(); return {8'(t(1)), i[7:0]}; endfunction
  function automatic logic [15:0] right(); return t(4) ^ 16'(t(5)); endfunction
  function automatic logic [15:0] inner(); logic [15:0] y; y = two(); return y + 1; endfunction
  function automatic logic [15:0] outer(); return two(); endfunction
  function automatic logic [15:0] text(string s); return {8'(t(s.len())), 8'(t(2))}; endfunction
  function automatic logic [15:0] plain(); return t(4) + t(5); endfunction
  function automatic logic [15:0] one(logic [7:0] a); return {8'(t(3)), a}; endfunction
  function automatic logic [15:0] one_local(logic [7:0] a); logic [15:0] y; y = {a, 8'(t(3))}; return y; endfunction
  function automatic logic [15:0] base(logic [15:0] a); return a[4'(t(4)) +: 8]; endfunction
  function automatic logic [15:0] cast(logic [7:0] a); return 16'(t(3)) + a; endfunction
  function automatic logic [15:0] element(); return up(1) + m[1]; endfunction
  function automatic int pure_copy(int a); return a; endfunction
  function automatic logic [15:0] replicated(); return up(1) * {2{m[1][3:0]}}; endfunction
  function automatic logic [15:0] both(); return pure_copy(m[1]) | pure_copy(up(1)); endfunction
  function automatic logic [15:0] chain(logic [7:0] a); logic [15:0] y; y = one(a); return {8'(one_local(1)), y[7:0]}; endfunction
  task show(string c, string s, logic [15:0] v); $display("CHECK %s %s %h log=%0d", c, s, v, log); n = 0; log = 0; i = 9; m[1] = 3; endtask
  `define ALL(C) n = 0; log = 0; i = 9; \
    r[0] = two(); show(C, "two", r[0]); r[1] = local_var(); show(C, "local", r[1]); \
    r[2] = own_name(); show(C, "own name", r[2]); r[3] = repeated(); show(C, "replication", r[3]); \
    r[4] = around(); show(C, "cast around", r[4]); r[5] = condition(); show(C, "condition", r[5]); \
    r[6] = selector(); show(C, "case", r[6]); r[7] = beside(); show(C, "variable", r[7]); \
    r[8] = right(); show(C, "cast on the right", r[8]); r[9] = inner(); show(C, "nested", r[9]); \
    r[10] = outer(); show(C, "returned", r[10]); r[11] = text("abc"); show(C, "string", r[11]);
  `define ONE(C) \
    r[12] = plain(); show(C, "operator", r[12]); r[13] = one(5); show(C, "one", r[13]); \
    r[14] = one_local(5); show(C, "one, local", r[14]); r[15] = base(16'h1234); show(C, "base", r[15]); \
    r[16] = cast(5); show(C, "one cast", r[16]); r[17] = chain(5); show(C, "chain", r[17]); \
    r[18] = element(); show(C, "element", r[18]); r[19] = replicated(); show(C, "replicated read", r[19]); \
    r[20] = both(); show(C, "pure calls", r[20]);
  always @(posedge k) begin `ALL("B") end
  always @(posedge k) begin m[1] = 3; `ONE("B") end
  initial begin #1 k = 1; #2 `ALL("I") `ONE("I") $finish; end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        let from = |caller: &str| {
            let mark = format!("CHECK {caller} ");
            checks
                .iter()
                .filter_map(|l| l.strip_prefix(&mark).map(str::to_string))
                .collect::<Vec<_>>()
        };
        assert_eq!(from("B"), from("I"), "{env:?}");
        // With its own code from the start, a function runs its calls from
        // left to right for every caller.
        if *env != [("XEZIM_METHOD_TIER", "0")] {
            assert_eq!(
                from("B"),
                [
                    "two 0102 log=21",
                    "local 0102 log=21",
                    "own name 0102 log=21",
                    "replication 1212 log=21",
                    "cast around 0102 log=21",
                    "condition 0007 log=21",
                    "case 0007 log=21",
                    "variable 0109 log=1",
                    "cast on the right 0001 log=54",
                    "nested 0103 log=21",
                    "returned 0102 log=21",
                    "string 0302 log=23",
                    "operator 0009 log=45",
                    "one 0305 log=3",
                    "one, local 0503 log=3",
                    "base 0023 log=4",
                    "one cast 0008 log=3",
                    "chain 0305 log=33",
                    "element 0004 log=1",
                    "replicated read 0033 log=1",
                    "pure calls 0009 log=1",
                ],
                "{env:?}"
            );
        }
        let left = sites.matches("reason=Expr_Call_impure").count();
        assert_eq!(left, 16, "{env:?}: interpreted calls:\n{sites}");
    }
}

/// §13.5.2, §11.3.5: a function that changes only its own `ref` formals was
/// inlined in every place before, from left to right. It still is, with a
/// second call or a read of the variable beside it.
#[test]
fn a_function_with_a_ref_formal_inlines_everywhere() {
    let src = r#"
module top;
  logic k = 0; int r [0:3];
  function automatic int inc(ref int s); s = s * 5 + 3; return s; endfunction
  function automatic int twice(ref int s); return inc(s) - 8'(inc(s)); endfunction
  function automatic int read(int a); int v; v = a; return v + 8'(inc(v)); endfunction
  function automatic int part(int a); int v; v = a; return inc(v) + v[7:0]; endfunction
  function automatic int nested(int a); int v; v = a; return twice(v) + v; endfunction
  always @(posedge k) begin
    r[0] = read(1); r[1] = part(1); r[2] = nested(1); r[3] = int'(read(2));
    $display("CHECK %0d %0d %0d %0d", r[0], r[1], r[2], r[3]);
  end
  initial begin #1 k = 1; #1 $finish; end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(checks, ["CHECK 9 16 8 15"], "{env:?}");
        assert!(!sites.contains("Expr_Call_impure"), "{env:?}:\n{sites}");
    }
}

/// §6.20, §11.3.5: a parameter of the module beside a call with effects counts
/// like a variable of the module. So `{lone(4)}` stays with the interpreter;
/// the other three are whole right-hand sides or operands that always inlined.
#[test]
fn a_call_beside_a_module_parameter_keeps_its_value() {
    let src = r#"module top;
  parameter int STEP = 3;
  localparam logic [7:0] BIAS = 8'hf0;
  int calls = 0, r0, r1, r2; logic [15:0] h; logic k = 0;
  function automatic int bump(int d); calls = calls + d; return calls; endfunction
  function automatic int lone(int a); return bump(STEP) + a * STEP; endfunction
  function automatic logic [15:0] glue(int a); return {BIAS, 8'(bump(a))}; endfunction
  function automatic int both(int a); return bump(STEP) * 10 + calls; endfunction
  always @(posedge k) begin
    r0 = lone(2) + 1;
    h = glue(1);
    r1 = {lone(4)};
    r2 = both(0);
  end
  always @(negedge k) $display("CHECK %0d %h %0d %0d %0d", r0, h, r1, r2, calls);
  initial repeat (3) begin #1 k = 1; #1 k = 0; end
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            [
                "CHECK 10 f004 19 110 10",
                "CHECK 20 f00e 29 220 20",
                "CHECK 30 f018 39 330 30",
            ],
            "{env:?}"
        );
        assert_eq!(
            sites.matches("Expr_Call_impure").count(),
            1,
            "{env:?}\n{sites}"
        );
    }
}

/// §11.3.5, §12.4: the calls in a condition run from left to right, also in the
/// parts of a concatenation. So they did when each of them was left to the
/// interpreter on its own; only a whole statement there takes the last first.
#[test]
fn a_condition_keeps_the_order_of_its_calls() {
    let src = r#"module top;
  int log = 0; logic [15:0] v = 16'h1234; logic k = 0;
  function automatic int mark(int a); log = log * 10 + a; return a; endfunction
  function automatic int note(int a, string s);
    log = log * 10 + a;
    if (a > 90) $display("%s", s);
    return a;
  endfunction
  always @(posedge k) begin
    if ({8'(mark(1)), 8'(mark(2))} != 0) $display("CHECK parts %0d", log);
    log = 0;
    if ({8'(note(1, "a")), 8'(note(2, "b"))} != 0) $display("CHECK strings %0d", log);
    log = 0;
    if ({v[mark(1) +: 4], 4'(mark(2))} != 0) $display("CHECK base %0d", log);
    log = 0;
    if (mark(1) < 8'(mark(2))) $display("CHECK cast %0d", log);
    log = 0;
  end
  initial #1 k = 1;
endmodule
"#;
    for env in MODES {
        let (checks, sites) = run(src, env);
        assert_eq!(
            checks,
            [
                "CHECK parts 12",
                "CHECK strings 12",
                "CHECK base 12",
                "CHECK cast 12"
            ],
            "{env:?}"
        );
        assert!(!sites.contains("Expr_Call_impure"), "{env:?}:\n{sites}");
    }
}
