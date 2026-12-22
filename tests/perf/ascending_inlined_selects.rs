//! §7.4.1, §11.5.1, §13.4: a function whose formals, locals or result are
//! declared with a range other than `[N-1:0]` (`function [0:63] fanout;
//! input [0:7] a;`) selects their bits by the labels of that range. Such a
//! function was never inlined (`Expr_Call_offset_range_select`), so every
//! continuous assign calling one stayed on the AST interpreter
//! (`contassign_ast`). The values below match Icarus Verilog 13.0, including
//! the selects outside the ranges and through an x index, and calls from
//! two instances of a module.

fn run(src: &str, env: (&str, &str)) -> String {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_ascending_inlined_selects_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let path = dir.join("design.sv");
    std::fs::write(&path, src).expect("write temporary design");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "top"])
        .arg(&path)
        .env(env.0, env.1)
        .output()
        .expect("run design");
    let _ = std::fs::remove_dir_all(&dir);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

/// `name=<n>` from the `[PROF] entry_hist` line; 0 when the kind is absent.
fn entry_hist(text: &str, kind: &str) -> u64 {
    let line = text
        .lines()
        .find(|l| l.starts_with("[PROF] entry_hist"))
        .unwrap_or_else(|| panic!("missing entry_hist:\n{text}"));
    line.split_whitespace()
        .find_map(|tok| tok.strip_prefix(&format!("{kind}=")))
        .map(|n| n.parse().expect("count"))
        .unwrap_or(0)
}

/// Ascending results, formals and a local, a descending result that does
/// not start at 0, constant, run-time and indexed part-selects of each, in
/// functions of an instantiated module and of the top. Every assign that
/// calls one compiles except the calls of `g` and `win`: they store through
/// an indexed part-select with a run-time base, so they keep the
/// interpreter (`run_time_part_select_stores_keep_the_interpreter`).
#[test]
fn calls_of_functions_with_offset_ranges_compile() {
    let src = r#"
module sub (input [0:3] a, input [2:0] i, output [0:15] f, output [0:3] r, output [0:7] h);
  function [0:15] fan;
    input [0:3] a;
    integer t;
    begin
      for (t = 0; t < 16; t = t + 1)
        fan[t] = a[t % 4];
    end
  endfunction
  function [0:3] rev;
    input [0:3] a;
    integer t;
    begin
      for (t = 0; t < 4; t = t + 1)
        rev[t] = a[3 - t];
    end
  endfunction
  function [0:7] win;
    input [0:3] a;
    input [2:0] i;
    reg [0:7] tmp;
    begin
      tmp = {a, ~a};
      win = 8'h00;
      win[i +: 2] = tmp[i -: 2];
      win[6:7] = tmp[1:2];
      win[9] = 1'b1;
      win[0] = tmp[i + 6];
    end
  endfunction
  assign f = fan(a);
  assign r = rev(a);
  assign h = win(a, i);
endmodule
module top;
  logic [0:3] a0, a1;
  logic [2:0] i0, i1;
  wire [0:15] f0, f1;
  wire [0:3] r0, r1;
  wire [0:7] h0, h1;
  sub u0 (.a(a0), .i(i0), .f(f0), .r(r0), .h(h0));
  sub u1 (.a(a1), .i(i1), .f(f1), .r(r1), .h(h1));
  function [8:1] g;
    input [8:1] x;
    input [2:0] k;
    begin
      g = x;
      g[1] = ~x[8];
      g[4:2] = x[7:5];
      g[k +: 2] = 2'b01;
      g[k + 7 -: 2] = x[k + 2 -: 2];
    end
  endfunction
  function [1:4] dec;
    input [1:2] d;
    integer n;
    for (n = 1; n <= 4; n = n + 1)
      dec[n] = ({30'b0, d} == n - 1);
  endfunction
  logic [7:0] xv;
  logic [2:0] k;
  logic [1:2] d;
  wire [8:1] g0 = g(xv, k);
  wire [1:4] e0 = dec(d);
  initial begin
    a0 = 4'b1000; a1 = 4'b0110; i0 = 3'd1; i1 = 3'd6;
    xv = 8'b1011_0010; k = 3'd3; d = 2'd2;
    #1 $display("s1 %b %b %b %b %b %b %b %b", f0, r0, h0, f1, r1, h1, g0, e0);
    a0 = 4'b0011; a1 = 4'b1101; i0 = 3'd0; i1 = 3'd3;
    xv = 8'b0110_1101; k = 3'd0; d = 2'd0;
    #1 $display("s2 %b %b %b %b %b %b %b %b", f0, r0, h0, f1, r1, h1, g0, e0);
    i0 = 3'bx1x; k = 3'd7; d = 2'd3;
    #1 $display("s3 %b %b %b", h0, g0, e0);
  end
endmodule
"#;
    let text = run(src, ("XEZIM_PROFILE_TIMING", "1"));
    for want in [
        "s1 1000100010001000 0001 11000000 0110011001100110 0110 x0000011 10110110 0010",
        "s2 0011001100110011 1100 00000001 1101110111011101 1011 x0001010 00101100 1000",
        "s3 x0000001 01101101 0001",
    ] {
        assert!(text.contains(want), "missing `{want}`:\n{text}");
    }
    assert!(entry_hist(&text, "contassign_c") > 0, "{text}");
    let text = run(src, ("XEZIM_COMPILE_FAIL_STATS", "1"));
    let mut kept: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("[COMPILE_FAIL_SAMPLE]"))
        .filter_map(|l| l.split("base=Some(\"").nth(1)?.split('"').next())
        .collect();
    kept.sort_unstable();
    assert_eq!(kept, ["g0", "u0.h", "u1.h"], "{text}");
}

/// §11.6.1: an index is self-determined, so `k + 3'd1` on a 3-bit `k` of 7
/// is label 0 and `-3'd1` is label 7. Rewritten to `7 - (k + 3'd1)`, the
/// sum would be taken at the 32 bits of the unsized `7` and land outside
/// the vector; such a call keeps the interpreter, while `t % 8` on an
/// `integer t` is already 32 bits wide and is rewritten.
#[test]
fn narrow_index_expressions_keep_their_width() {
    let text = run(
        r#"
module top;
  localparam logic [2:0] P7 = 3'd7;
  function [0:7] f1(input [0:7] a);
    f1 = a;
    f1[P7 + 3'd1] = 1'b1;
    f1[-3'd1] = 1'b1;
  endfunction
  function g1(input [0:7] a, input [2:0] k);
    g1 = a[k + 3'd1];
  endfunction
  function [1:0] g2(input [0:7] a, input [2:0] k);
    g2 = a[k + 3'd1 +: 2];
  endfunction
  function g3(input [0:7] a);
    g3 = a[3'sb111];
  endfunction
  function [0:7] g4(input [0:7] a, input integer t);
    g4 = a;
    g4[t % 8] = ~a[t % 8];
  endfunction
  logic [0:7] x = 8'b1000_0001;
  logic [2:0] k = 3'd7;
  wire [0:7] y1 = f1(8'h00);
  wire y2 = g1(x, k);
  wire [1:0] y3 = g2(x, k);
  wire y4 = g3(x);
  wire [0:7] y5 = g4(x, 9);
  initial begin
    #1 $display("q1 %b %b %b %b %b", y1, y2, y3, y4, y5);
    k = 3'd6;
    #1 $display("q2 %b %b %b %b %b", y1, y2, y3, y4, y5);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["q1 10000001 1 10 x 11000001", "q2 10000001 1 1x x 11000001"] {
        assert!(text.contains(want), "missing `{want}`:\n{text}");
    }
}

/// §11.5.1: a store through an indexed part-select writes the bits that lie
/// inside the vector. Rebased with a run-time base, one partly outside it
/// wrote none (`g[k +: 2]` with `k` 0 on `[8:1]` left label 1, `h[k -: 2]`
/// with `k` 8 on `[0:7]` left label 7), so such a call keeps the
/// interpreter, and so does one whose index is a sized signed literal or
/// parameter narrower than 32 bits, or has x bits, which the compiled
/// select folded as a label inside the vector (`x[3'sb111]` read label 7).
/// A constant part-select partly outside is still right. The values match
/// Icarus Verilog 13.0.
#[test]
fn run_time_part_select_stores_keep_the_interpreter() {
    let text = run(
        r#"
module top;
  localparam logic signed [2:0] PS = -3'sd1;
  localparam logic [2:0] PX = 3'bx;
  function [8:1] g(input [8:1] x, input [2:0] k);
    g = x;
    g[k +: 2] = 2'b11;
  endfunction
  function [0:7] h(input [0:7] x, input [3:0] k);
    h = x;
    h[k -: 2] = 2'b00;
  endfunction
  function [0:7] c(input [0:7] x);
    c = x;
    c[6 +: 4] = 4'b0000;
  endfunction
  function [2:0] p(input [0:7] x);
    p = {x[PS], x[PX], x[3'sb111]};
  endfunction
  logic [7:0] xv = 8'hb2;
  logic [2:0] k = 3'd0;
  logic [3:0] k4 = 4'd8;
  wire [8:1] g0 = g(xv, k);
  wire [0:7] h0 = h(8'hff, k4);
  wire [0:7] c0 = c(8'hff);
  wire [2:0] p0 = p(8'hff);
  initial #1 $display("o1 %b %b %b %b", g0, h0, c0, p0);
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    assert!(
        text.contains("o1 10110011 11111110 11111100 xxx"),
        "wrong values:\n{text}"
    );
}

/// §11.5.1, §11.6.1: a constant index, part-select bound or base that names
/// only parameters is taken at its own width and sign, and the inlined body
/// selects the bit it names: `P7 + 3'd1` on a 3-bit `P7` of 7 is label 0,
/// `-3'd1` label 7, `3'd7 + 3'd4` label 3 and `~2'd1` label 2. Such calls
/// kept the interpreter. The values match Icarus Verilog 13.0 and Verilator
/// 5.038.
#[test]
fn constant_selects_fold_at_their_own_width() {
    let src = r#"
module top;
  localparam logic [2:0] P7 = 3'd7;
  localparam logic [1:0] P2 = 2'd2;
  function [0:7] f1(input [0:7] a);
    f1 = a;
    f1[P7 + 3'd1] = ~a[P7 + 3'd1];
    f1[-3'd1] = 1'b0;
    f1[(2'd3 + 2'd2) +: 2] = 2'b10;
  endfunction
  function [2:0] g1(input [8:1] b);
    g1 = {b[(3'd7 + 3'd4) : 3'd2], b[P2 + 2'd3]};
  endfunction
  function [2:0] g2(input [8:1] b);
    g2 = b[(4'd9 - 4'd2) -: 3];
  endfunction
  function [3:0] g3(input [0:7] a);
    g3 = {a[3'd6 + 3'd3 +: 2], a[~2'd1 -: 2]};
  endfunction
  logic [7:0] x = 8'b1100_1010;
  wire [0:7] y1 = f1(x);
  wire [2:0] y2 = g1(x);
  wire [2:0] y3 = g2(x);
  wire [3:0] y4 = g3(x);
  initial begin
    #1 $display("fb1 %b %b %b %b", y1, y2, y3, y4);
    x = 8'b0011_0101;
    #1 $display("fb2 %b %b %b %b", y1, y2, y3, y4);
  end
endmodule
"#;
    let text = run(src, ("XEZIM_PROFILE_TIMING", "1"));
    for want in ["fb1 01001010 010 100 1010", "fb2 11010100 101 011 0101"] {
        assert!(text.contains(want), "missing `{want}`:\n{text}");
    }
    let text = run(src, ("XEZIM_COMPILE_FAIL_STATS", "1"));
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("[COMPILE_FAIL_SAMPLE]"))
        .collect();
    assert!(kept.is_empty(), "{text}");
}

/// §11.5.1, §13.4: a formal's run-time index of 64 bits selects by its whole
/// value, and an index outside the range reads x and writes nothing. Two
/// paths cut it to 32 bits: the width of a name in an inlined body was the
/// width of a module signal of that name before that of the formal, so
/// `7 - k` on a `longint k` beside a 4-bit module `k` was formed at 32 bits
/// and 2^32 + 5 read label 2; and a bit-select of a register compared the
/// index's low 32 bits with the width, so `v[k]` on `logic [7:0] v` read bit
/// 5. `hi` checks the width alone: `(k - 1) >> 32` of 64'h3_0000_0002 is 3.
/// The in-range values match Icarus Verilog 13.0, which cuts such an index
/// to 32 bits as well.
#[test]
fn formal_indices_past_32_bits_select_outside_the_range() {
    let text = run(
        r#"
module top;
  logic [7:0] v; longint L; logic [3:0] k; int na = 0, nd = 0, nm = 0, nn = 0;
  logic a1, d1; logic [7:0] m1, m2, w1;
  function automatic logic ga(logic [0:7] v, longint k); return v[k]; endfunction
  function automatic logic gd(logic [7:0] v, longint k); return v[k]; endfunction
  function automatic logic [0:7] ma(logic [0:7] x, longint k, logic d); ma = x; ma[k] = d; endfunction
  function automatic logic [7:0] md(logic [7:0] x, longint k, logic d); md = x; md[k] = d; endfunction
  function automatic logic [7:0] hi(longint k); return (k - 1) >> 32; endfunction
  always_comb begin a1 = ga(v, L); d1 = gd(v, L); end
  always_comb begin m1 = ma(v, L, ~v[0]); m2 = md(v, L, ~v[0]); w1 = hi(L); end
  initial begin
    for (int t = 0; t < 64; t++) begin
      v = t * 37; k = t; L = 64'h1_0000_0000 + t % 8; #1;
      na += (a1 !== 1'bx); nd += (d1 !== 1'bx); nm += (m1 !== v); nn += (m2 !== v);
    end
    L = 64'h3_0000_0002; v = 8'h5a; #1;
    $display("T wrong %0d %0d %0d %0d", na, nd, nm, nn);
    $display("T in %b %b %b %b %h", ga(v, 64'd1), gd(v, 64'd1), ma(v, 64'd1, 1'b0) === 8'h1a,
             md(v, 64'd1, 1'b0) === 8'h58, w1);
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["T wrong 0 0 0 0", "T in 1 1 1 1 03"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert!(!text.contains("[FALLBACK]"), "{text}");
    assert!(entry_hist(&text, "alwaysblk_c") > 0, "{text}");
}

/// §11.5.1, §6.3.1: a bit, part or member store into a formal, local or
/// result writes its own bits and leaves the others as they are, z
/// included. The store merged with a mask, `(y & keep) | (v << lo)`, where
/// `z & 1` and `z | 0` are x, so every z of the vector, and of the value
/// stored, turned into x: `y[k] = d` on 8'bx0z00011 gave x0x0001x. Constant
/// and run-time indices, signed and unsigned bases, a 40-bit local (whose
/// splice keeps the merge when neither side holds a z) and members of a
/// packed structure. The values match Icarus Verilog 13.0.
#[test]
fn stores_into_formals_and_locals_keep_the_other_bits() {
    let text = run(
        r#"
module top;
  typedef struct packed { logic [3:0] a; logic [3:0] b; } pr_t;
  logic [7:0] v; logic [3:0] k; int s; logic d; logic [1:0] d2;
  logic [7:0] p1, p2, p3, p4, p5; logic [39:0] q6, q7, w;
  pr_t ps; logic [3:0] n; pr_t r1, r2;
  function automatic logic [7:0] h1(logic [7:0] x, logic [3:0] k, logic d); logic [7:0] y; y = x; y[k] = d; return y; endfunction
  function automatic logic [0:7] h2(logic [0:7] x, logic [3:0] k, logic d); logic [0:7] y; y = x; y[k] = d; return y; endfunction
  function automatic logic [7:0] h3(logic [7:0] x, logic [1:0] d); h3 = x; h3[4] = d[0]; h3[2:1] = d; endfunction
  function automatic logic [7:0] h4(logic [7:0] x, logic [3:0] k, logic [1:0] d); h4 = x; h4[k +: 2] = d; endfunction
  function automatic logic [7:0] h5(logic [7:0] x, int s, logic [1:0] d); h5 = x; h5[s +: 2] = d; endfunction
  function automatic logic [39:0] h6(logic [39:0] x, logic [5:0] k, logic d); h6 = x; h6[k] = d; endfunction
  function automatic logic [39:0] h7(logic [39:0] x, int s, logic [1:0] d); h7 = x; h7[s +: 2] = d; endfunction
  function automatic pr_t f1(pr_t x, logic [3:0] n); pr_t y; y = x; y.b = n; return y; endfunction
  function automatic pr_t f2(pr_t x, logic [3:0] n); f2 = x; f2.a = n; endfunction
  always_comb begin p1 = h1(v, k, d); p2 = h2(v, 4'd7 - k, d); p3 = h3(v, d2); end
  always_comb begin p4 = h4(v, k, d2); p5 = h5(v, s, d2); q6 = h6(w, {2'b0, k}, d); q7 = h7(w, s, d2); end
  always_comb begin r1 = f1(ps, n); r2 = f2(ps, n); end
  initial begin
    v = 8'bx0z00011; w = {32'h0, 8'bx0z00011}; k = 0; s = -1; d = 1'bx; d2 = 2'bz1;
    ps = 8'bz01x_0z10; n = 4'b1z0x; #1;
    $display("T %b %b %b %b %b %b %b", p1, p2, p3, p4, p5, q6[7:0], q7[7:0]);
    $display("T %b %b", r1, r2);
    k = 1; s = 6; d = 1'bz; d2 = 2'b0z; #1;
    $display("T %b %b %b %b %b %b %b", p1, p2, p3, p4, p5, q6[7:0], q7[7:0]);
    k = 4'd9; s = 8; d = 1; #1;
    $display("T %b %b %b %b %b %b %b", p1, p2, p3, p4, p5, q6[7:0], q7[7:0]);
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in [
        "T x0z0001x x0z0001x x0z10z11 x0z000z1 x0z0001z x0z0001x x0z0001z",
        "T z01x1z0x 1z0x0z10",
        "T x0z000z1 x0z000z1 x0zz00z1 x0z000z1 0zz00011 x0z000z1 0zz00011",
        "T x0z00011 x0z00011 x0zz00z1 x0z00011 x0z00011 x0z00011 x0z00011",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert!(!text.contains("[FALLBACK]"), "{text}");
    assert!(entry_hist(&text, "alwaysblk_c") > 0, "{text}");
}

/// §11.5.1: a run-time bit or part store into a 1-bit formal, local or
/// result writes the value, x and z included, when the index is in range,
/// and nothing otherwise. The splice rotated the vector by the index and
/// selected the bits above the field, an empty range for a 1-bit vector,
/// so every such store read 0. The values match Icarus Verilog 13.0.
#[test]
fn run_time_stores_into_1_bit_locals_write_the_value() {
    let text = run(
        r#"
module top;
  logic x; int k; logic d; logic o1, o2, o3;
  function automatic logic g1(logic x, int k, logic d); logic [0:0] y; y = x; y[k] = d; return y; endfunction
  function automatic [3:3] g2(input [0:0] x, input int k, input logic d); g2 = x; g2[k + 3] = d; endfunction
  function automatic logic [0:0] g3(logic [0:0] x, int k, logic d); g3 = x; g3[k +: 1] = d; endfunction
  always_comb begin o1 = g1(x, k, d); o2 = g2(x, k, d); o3 = g3(x, k, d); end
  initial begin
    x = 0; k = 0; d = 1'bx; #1 $display("T %b %b %b", o1, o2, o3);
    d = 1'bz; #1 $display("T %b %b %b", o1, o2, o3);
    d = 1; #1 $display("T %b %b %b", o1, o2, o3);
    x = 1'bz; k = 1; #1 $display("T %b %b %b", o1, o2, o3);
    x = 1; k = -1; d = 0; #1 $display("T %b %b %b", o1, o2, o3);
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let got: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
    assert_eq!(
        got,
        ["T x x x", "T z z z", "T 1 1 1", "T z z z", "T 1 1 1"],
        "{text}"
    );
    assert!(!text.contains("[FALLBACK]"), "{text}");
    assert!(entry_hist(&text, "alwaysblk_c") > 0, "{text}");
}
