//! §7.4.1, §7.4.2, §11.5.1: a bit- or part-select of an element of an
//! unpacked array (`logic [0:7] m [4]; m[i][2]`) names a label of the
//! element's packed range. When that range is ascending or does not start
//! at 0 the label has to be mapped to a bit, and such reads stayed on the
//! AST interpreter: every continuous assign reading one was an AST entry
//! (`contassign_ast`), and every procedural statement a fallback
//! (`bit_sel_base_maps`, `range_sel_base_maps`). The values below match
//! Icarus Verilog 13.0, including the labels outside the range and the x
//! index, which read x.

fn run(src: &str, env: (&str, &str)) -> String {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_ascending_elem_selects_{}_{}",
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

/// Continuous assigns reading constant and dynamic bits, constant
/// part-selects and indexed part-selects of elements declared `[0:7]`,
/// `[3:10]` and `[8:1]`, while an `always_ff` writes some of those bits.
/// All of the assigns compile.
#[test]
fn continuous_reads_of_ascending_elements_compile() {
    let text = run(
        r#"
module top;
  logic       clk = 0;
  logic [0:7] m  [0:3];
  logic [3:10] oa [0:1];
  logic [8:1] da [0:1];
  integer j;
  logic [1:0] k;
  wire [0:3] r0 = {m[0][0], m[0][7], m[1][j], m[k][2]};
  wire [0:3] r1 = m[1][2:5];
  wire [0:5] r2 = {m[2][j +: 2], m[2][j -: 2], m[3][1 +: 2]};
  wire [0:2] r3 = {oa[0][3], oa[0][10], oa[1][j+3]};
  wire [0:3] r4 = {oa[1][4:5], oa[0][j +: 2]};
  wire [0:3] r5 = {da[0][8], da[0][1], da[1][j], da[1][j+5]};
  wire [0:2] r6 = {m[0][12], m[0][j+8], da[0][0]};
  wire [0:1] r7 = {m[0][1'bx], m[k^2'bxx][0]};
  always @(posedge clk) begin
    m[0][j] <= ~m[0][j];
    m[1][j +: 2] <= 2'b10;
    oa[0][j + 3] <= 1'b0;
    da[1][j + 1] <= 1'b0;
  end
  initial begin
    m[0] = 8'b1001_0110; m[1] = 8'b0011_1010; m[2] = 8'b1100_0101; m[3] = 8'b0101_1001;
    oa[0] = 8'b1110_0001; oa[1] = 8'b0010_1101;
    da[0] = 8'b1000_0110; da[1] = 8'b0111_1011;
    j = 2; k = 1;
    #1 $display("t1 %b %b %b %b %b %b %b %b", r0, r1, r2, r3, r4, r5, r6, r7);
    clk = 1; #1;
    $display("t2 %b %b %b %b %b %b %b", m[0], m[1], oa[0], da[1], r0, r2, r4);
    j = 5; k = 3; clk = 0; #1;
    $display("t3 %b %b %b %b %b %b %b %b", r0, r1, r2, r3, r4, r5, r6, r7);
    clk = 1; #1;
    $display("t4 %b %b %b %b %b %b %b", m[0], m[1], oa[0], da[1], r0, r2, r4);
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in [
        "t1 1011 1110 001010 111 01x1 1011 xxx xx",
        "t2 10110110 00101010 11000001 01111011 1011 001010 01x1",
        "t3 1000 1010 100110 111 0100 101x xxx xx",
        "t4 10110010 00101100 11000001 01011011 1010 100110 0100",
    ] {
        assert!(text.contains(want), "missing `{want}`:\n{text}");
    }
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
    assert!(entry_hist(&text, "contassign_c") > 0, "{text}");
}

/// The same reads in an `always @*` block compile, so none of its
/// statements falls back to the interpreter.
#[test]
fn procedural_reads_of_ascending_elements_compile() {
    let text = run(
        r#"
module top;
  logic [0:7] m  [0:3];
  logic [3:10] oa [0:1];
  integer j;
  logic [1:0] k;
  logic [5:0] p;
  always @* begin
    p[5] = m[1][j];
    p[4:3] = m[k][j +: 2];
    p[2] = oa[1][j + 4];
    p[1] = m[3][9];
    p[0] = ^m[2][1:6];
  end
  initial begin
    m[0] = 8'b1001_0110; m[1] = 8'b0011_1010; m[2] = 8'b1100_0101; m[3] = 8'b0101_1001;
    oa[0] = 8'b1110_0001; oa[1] = 8'b0010_1101;
    j = 2; k = 1;
    #1 $display("p1 %b", p);
    j = 5; k = 3; #1 $display("p2 %b", p);
    m[2][3] = 1'b1; m[1][5] = 1'b0; #1 $display("p3 %b", p);
  end
endmodule
"#,
        ("XEZIM_FALLBACK_SITES", "1"),
    );
    for want in ["p1 1110x0", "p2 0000x0", "p3 0000x1"] {
        assert!(text.contains(want), "missing `{want}`:\n{text}");
    }
    assert!(!text.contains("[FALLBACK]"), "{text}");
}

/// §11.5.1, §11.6.1: a constant index or bound of a select of such an
/// element is taken at its own width and sign (`P7 + 3'd1` on a 3-bit `P7`
/// of 7 is label 0, `3'sb111` is -1), an x parameter reads x, and a
/// run-time index maps against a negative bound at its own width. Folding
/// in 32-bit integers read the wrong bit for those. Icarus Verilog 13.0
/// reads label -9 for the unsigned index 2^32 - 9; that index is outside
/// `[-10:-3]` and reads x.
#[test]
fn element_select_indices_take_their_own_width() {
    let text = run(
        r#"
module top;
  localparam logic [2:0] PU = 3'd1;
  localparam logic [2:0] P7 = 3'd7;
  localparam logic [3:0] PX = 4'bx;
  localparam bit [63:0] PW = 64'h1_0000_0003;
  logic [0:7] m [0:1];
  logic [-10:-3] n [0:1];
  longint li = -9;
  logic [31:0] big = 32'hFFFF_FFF7;
  wire r1 = m[0][P7 + 3'd1];
  wire r2 = m[0][-3'd1];
  wire r3 = m[1][PU - 3'd4];
  wire r4 = m[0][3'sb111];
  wire r5 = m[0][33'h1_0000_0003];
  wire r6 = m[0][PW];
  wire r7 = m[0][PX];
  wire [1:0] r8 = m[1][P7 + 3'd2 +: 2];
  wire [1:0] r9 = m[1][~3'd6 : 3'd2];
  wire [1:0] r10 = m[0][PX +: 2];
  wire r11 = n[0][li];
  wire r12 = n[1][big];
  wire [1:0] r13 = n[0][li -: 2];
  logic p1, p2, p3, p4;
  logic [1:0] p5;
  initial begin
    m[0] = 8'b1000_0011; m[1] = 8'b0110_0100; n[0] = 8'b0100_0000; n[1] = 8'b1111_1111;
    #1;
    p1 = m[0][P7 + 3'd1]; p2 = m[0][3'sb111]; p3 = m[0][PX]; p4 = n[0][li]; p5 = m[1][P7 + 3'd2 +: 2];
    $display("v1 %b %b %b %b %b %b %b", r1, r2, r3, r4, r5, r6, r7);
    $display("v2 %b %b %b %b %b %b", r8, r9, r10, r11, r12, r13);
    $display("v3 %b %b %b %b %b", p1, p2, p3, p4, p5);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["v1 1 1 1 x x x x", "v2 11 11 xx 1 x 01", "v3 1 x x 1 11"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
}

/// §7.4.1, §11.5.1: an unsigned run-time index is never negative, so on an
/// element with negative labels a large one reads x. Taken at the index's
/// own width, `R - i` wrapped onto a negative label when only the left
/// bound was negative: `32'hffff_fff7` read label -9 of `[-10:20]`, and
/// `33'h1_ffff_fffe` and `3'd2 - 32'd4` label -2 of `[-4:3]`. Icarus Verilog
/// 13.0 reads those labels too; §11.5.1 reads x outside the address range.
/// A select of an element with a negative label keeps the interpreter
/// (`elem_slot_exact`).
#[test]
fn unsigned_indices_on_elements_with_negative_labels() {
    let text = run(
        r#"
module top;
  localparam logic [31:0] P4 = 32'd4;
  logic [-10:20] v [0:1];
  logic [-4:3] c [0:1];
  logic [31:0] k = 32'hffff_fff7;
  logic [31:0] kp = 32'd5;
  logic [32:0] u = 33'h1_ffff_fffe;
  logic [2:0] k3 = 3'd2;
  wire r1 = v[0][k];
  wire r2 = v[0][kp];
  wire r3 = c[1][u];
  wire r4 = c[1][k3 - P4];
  wire [1:0] r5 = c[1][u -: 2];
  logic p1, p2, p3;
  initial begin
    v[0] = '1; v[1] = '1; c[0] = '1; c[1] = '1;
    #1;
    p1 = v[0][k]; p2 = c[1][u]; p3 = c[1][k3 - P4];
    $display("w1 %b %b %b %b %b", r1, r2, r3, r4, r5);
    $display("w2 %b %b %b", p1, p2, p3);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["w1 x 1 x x xx", "w2 x x x"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
}

/// §11.5.1: the select instructions take a run-time slot as 32 bits, so an
/// element select whose slot can pass that keeps the interpreter and reads
/// x, as it did before: a 32-bit unsigned base that wraps to just past the
/// element (`32'hffff_ffff +: 2` read label 0 as label 2^32), a 33-bit
/// index (`33'sh1 - 33'h1_0000_0000` read bit 62), a 64-bit one
/// (`-64'sd4 >> 1` read a byte) and a 32-bit index on an element with a
/// negative label (`32'hffff_fffc` read label -4 of `[-1:-4]`). Icarus
/// Verilog 13.0 truncates all four to 32 bits. Signed 32-bit and narrower
/// indices still compile.
#[test]
fn element_slots_past_32_bits_read_x() {
    let text = run(
        r#"
module top;
  localparam logic [32:0] P4 = 33'h1_0000_0000;
  logic [0:7] m [0:1];
  logic [8:1] n [0:1];
  logic [0:63] w [0:1];
  logic [0:15] s [0:1];
  logic [-1:-4] g [0:1];
  logic [31:0] k = 32'hffff_ffff;
  logic [31:0] kc = 32'hffff_fffc;
  logic signed [32:0] k5 = 33'sh1;
  logic signed [63:0] k3 = -64'sd4;
  int ki = -1;
  logic [2:0] j = 3'd6;
  wire [1:0] r1 = m[0][k +: 2];
  wire [2:0] r2 = n[0][k +: 3];
  wire r3 = w[0][k5 - P4];
  wire [7:0] r4 = s[1][k3 >> 1 +: 8];
  wire r5 = g[0][kc];
  wire [1:0] r6 = m[0][ki +: 2];
  wire r7 = m[1][k];
  wire [1:0] r8 = m[1][j +: 2];
  logic [1:0] p1;
  logic [2:0] p2;
  logic p3, p4;
  initial begin
    m[0] = '1; m[1] = '1; n[0] = '1; n[1] = '1; w[0] = '1; w[1] = '1;
    s[0] = '1; s[1] = '1; g[0] = '0; g[1] = '0;
    #1;
    p1 = m[0][k +: 2]; p2 = n[0][k +: 3]; p3 = w[0][k5 - P4]; p4 = g[0][kc];
    $display("u1 %b %b %b %b %b %b %b %b", r1, r2, r3, r4, r5, r6, r7, r8);
    $display("u2 %b %b %b %b", p1, p2, p3, p4);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["u1 xx xxx x xxxxxxxx x x1 x 11", "u2 xx xxx x x"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
}

/// §11.5.1, §11.6.1: a constant bit-select index is evaluated at its own
/// width and sign and then names a label of the vector's range. Folded in
/// 32 bits with no sign, `v[-3]` on `logic [-3:12] v` and `a[-3'd2]` on
/// `logic [0:7] a` read x, `d[3'd6 + 3'd4]` read bit 10 of a byte (x), not
/// bit 2, and `e[P6 + 3'd3]` read label 9 of `[8:1]`. A literal index went
/// through the one-bit copy path, which read `d[3'sb111]` as `d[7]` and
/// `d[33'h1_0000_0002]` as `d[2]`; both name no bit of `d` and read x. So
/// do an x index and a label outside the range. The values match Icarus
/// Verilog 13.0, which also takes `-3'd2` on an element of `[0:7]`.
#[test]
fn constant_bit_select_indices_take_their_own_width() {
    let text = run(
        r#"
module top;
  localparam logic [2:0] P6 = 3'd6;
  localparam logic [3:0] PX = 4'bx;
  logic [-3:12] v = 16'h89e0;
  logic [7:0] d = 8'b1010_0110;
  logic [0:7] a = 8'b1010_0110;
  logic [8:1] e = 8'b1010_0110;
  logic [0:7] m [0:1];
  logic [-3:4] n [0:1];
  wire r1 = v[-3];
  wire r2 = v[12];
  wire r3 = d[(3'd6 + 3'd4)];
  wire r4 = a[-3'd2];
  wire r5 = e[P6 + 3'd3];
  wire r6 = d[PX];
  wire r7 = d[8];
  wire r8 = v[-4];
  wire r9 = d[3'sb111];
  wire r10 = d[33'h1_0000_0002];
  wire r11 = m[1][-3'd2];
  wire r12 = n[0][-3];
  wire r13 = n[1][P6 + 3'd3];
  logic p1, p2, p3, p4, p5, p6, p7, p8;
  always_comb begin
    p1 = v[-3]; p2 = d[(3'd6 + 3'd4)]; p3 = a[-3'd2]; p4 = e[P6 + 3'd3];
    p5 = d[33'h1_0000_0002]; p6 = d[3'sb111]; p7 = m[1][-3'd2]; p8 = n[0][-3];
  end
  initial begin
    m[0] = 8'b0; m[1] = 8'b0000_0010; n[0] = 8'b1000_0000; n[1] = 8'b0000_1000;
    #1;
    $display("b1 %b %b %b %b %b %b %b %b %b %b %b %b %b", r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, r13);
    $display("b2 %b %b %b %b %b %b %b %b", p1, p2, p3, p4, p5, p6, p7, p8);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["b1 1 0 1 1 0 x x x x x 1 1 1", "b2 1 1 1 0 x x 1 1"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §6.8, §13.4: a formal, local or function result declared signed with a
/// packed range other than `[N-1:0]` is signed, so a value read from it
/// sign-extends in a wider context. Inlined, such a variable had no type,
/// and its value kept the sign of whatever was written to it: `return z`
/// of `logic signed [-2:5] z` into `logic [15:0]` gave `16'h00fe` for
/// `8'hfe`, `z < 0` was false, and `fr(w)` with a `logic signed [-2:5]`
/// result zero-extended into a signed 32-bit variable. An addition with an
/// unsigned operand (`z + 16'h0`) is unsigned and zero-extends. The values
/// match Icarus Verilog 13.0 and Verilator 5.046.
#[test]
fn signed_offset_range_variables_of_inlined_functions_sign_extend() {
    let text = run(
        r#"
function automatic logic [15:0] fz(logic signed [-2:5] z);
  return z;
endfunction
function automatic logic fl(logic signed [8:1] z);
  return z < 0;
endfunction
function automatic logic [15:0] ft(logic [7:0] w);
  logic signed [-2:5] t;
  t = w;
  return t;
endfunction
function automatic logic [15:0] fu(logic [7:0] w);
  logic signed [1:8] t = w;
  return t;
endfunction
function automatic logic signed [-2:5] fr(logic [7:0] w);
  return w;
endfunction
function automatic logic signed [3:10] fs(logic [7:0] w);
  fs = w;
endfunction
function automatic logic [15:0] fa(logic signed [0:7] z);
  return z + 16'h0;
endfunction
module top;
  logic [7:0] w = 8'hfe;
  logic [0:7] q [0:1];
  logic [15:0] o1, o4, o5, o8;
  logic o2;
  logic signed [31:0] o6, o7;
  wire [15:0] o3 = ft(w);
  wire [15:0] o9 = fz(q[0]);
  wire signed [31:0] o10 = fr(q[1]);
  always_comb o1 = fz(w);
  always_comb o2 = fl(w);
  always_comb o4 = fu(w);
  always_comb o5 = fa(w);
  always_comb o6 = fr(w);
  always_comb o7 = fs(w);
  always_comb o8 = fz(q[1]) + fr(q[0]);
  initial begin
    q[0] = 8'hfe; q[1] = 8'h7e;
    #1 $display("s1 %h %b %h %h %h %h %h %h %h %h", o1, o2, o3, o4, o5, o6, o7, o8, o9, o10);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "s1 fffe 1 fffe fffe 00fe fffffffe fffffffe 017c fffe 0000007e";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §7.4.1, §13.4.1: a function that selects a formal, local or result
/// declared with a range other than `[N-1:0]` is not inlined
/// (`selects_offset_range_var`), and a select in the value of a `return`
/// counts. The scan stopped at `return`, so `return z[0]` of
/// `logic [0:7] z` was inlined as bit 0 of `z`, `return z[k +: 4]` of
/// `logic [8:1] z` read the bits one place up, and `return z[6 -: 1]` of
/// `logic signed [-2:5] z` read bit 6 instead of x. Element-select
/// arguments, which now compile, reached those inlined bodies too. The
/// values match Icarus Verilog 13.0.
#[test]
fn selects_in_returned_values_keep_the_interpreter() {
    let text = run(
        r#"
function automatic logic [31:0] f6(logic [0:7] z);
  return z[0];
endfunction
function automatic logic signed [31:0] f4(logic signed [-2:5] z);
  return z[6 -: 1];
endfunction
function automatic logic [3:0] f7(logic [8:1] z, logic [2:0] k);
  if (k == 0) return 4'h5;
  return z[k +: 4];
endfunction
function automatic logic signed [31:0] f2(logic [3:10] y, logic signed [-2:5] z, logic [6:0] u);
  return ($unsigned(y[7 -: 5]) * {z[6 -: 1], y[u]});
endfunction
module top;
  logic [7:0] w = 8'h8e;
  logic [0:2] v4 = 3'b0;
  logic [2:0] k = 3'd1;
  logic [6:0] u = 7'd4;
  int j = 5;
  logic [0:7] r [0:1];
  logic [1:2] v5 [0:3];
  wire [6:0] o1 = f6(w);
  wire [6:0] o2 = f4(v4[k]);
  wire [3:0] o3 = f7(w, k);
  wire [3:0] o4 = f7(w, 3'd0);
  wire [6:0] o5 = f6(r[1]);
  wire [6:0] o6 = f2((v4[1] & v5[j][1:2]), v4[k], u);
  logic [6:0] p1, p2;
  always_comb begin p1 = f6(r[0]); p2 = f4(r[1][k]); end
  initial begin
    r[0] = 8'h7f; r[1] = 8'h80; v5[0] = 2'd1; v5[1] = 2'd2; v5[2] = 2'd0; v5[3] = 2'd3;
    #1 $display("rt %h %h %h %h %h %h %h %h", o1, o2, o3, o4, o5, o6, p1, p2);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "rt 01 0X e 5 01 xx 00 0X";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
}

/// §11.5.1: a signed run-time index keeps its sign, so a negative one
/// names no bit and reads x. On a vector declared `[N-1:0]` a narrow signed
/// index was taken unsigned: `v3[s]` with a 6-bit `s` of -29 read bit 35,
/// and `d[t]` with a 3-bit `t` of -1 read `d[7]`, on elements too. The
/// values match Icarus Verilog 13.0.
#[test]
fn narrow_signed_bit_select_indices_keep_their_sign() {
    let text = run(
        r#"
module top;
  logic [39:0] v3 = 40'h5c49bf2423;
  logic [7:0] d = 8'hff;
  logic [7:0] q [0:1];
  logic [0:7] r [0:1];
  logic signed [5:0] s = -6'sd29;
  logic signed [2:0] t = -3'sd1;
  logic signed [2:0] t3 = 3'sd3;
  wire w1 = v3[s];
  wire w2 = d[t];
  wire w3 = d[t3];
  wire w4 = q[1][t];
  wire w5 = r[1][t];
  wire [39:0] w6 = v3[s] + 3'd5;
  logic p1, p2;
  always_comb begin p1 = v3[s]; p2 = q[0][t]; end
  initial begin
    q[0] = '1; q[1] = '1; r[0] = '1; r[1] = '1;
    #1 $display("sx %b %b %b %b %b %h %b %b", w1, w2, w3, w4, w5, w6, p1, p2);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "sx x x 1 x x xxxxxxxxxx x x";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.8.1: a bit-select of an element of an unpacked array is unsigned
/// whatever the element's sign, so an operation with it is unsigned and
/// zero-extends the element: `w2[j] + w2[j][3]` of
/// `logic signed [15:0] w2 [0:3]` in a 40-bit context. The element kept its
/// sign and was sign-extended. The values match Icarus Verilog 13.0 and
/// Verilator 5.046.
#[test]
fn bit_selects_of_signed_elements_are_unsigned_operands() {
    let text = run(
        r#"
module top;
  logic signed [15:0] w2 [0:3];
  logic signed [0:15] v2 [0:3];
  int j = 1;
  logic [2:0] k = 3'd7;
  logic [39:0] o1, o2, o3, o4;
  wire [39:0] o5 = w2[j] + w2[j][3];
  always_comb begin
    o1 = w2[j] + w2[j][k - 3'd2];
    o2 = v2[j] + v2[j][k - 3'd2];
    o3 = v2[j] + v2[j][3];
    o4 = w2[j] - w2[j][15];
  end
  initial begin
    w2[1] = 16'h87cd; v2[1] = 16'h87cd;
    #1 $display("se %h %h %h %h %h", o1, o2, o3, o4, o5);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "se 00000087cd 00000087ce 00000087cd 00000087cc 00000087ce";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
}

/// §11.4.2, §11.6.1: an x or z bit anywhere in an operand of `+`, `-` or
/// `*` makes the whole result x, and the operands take the expression's
/// width before the result is cut to the target. Compiled at the width of
/// a narrower target, `{a, b} + c` into one bit dropped the x of `a` and
/// read 0. The bitwise operators keep the target's width, which gives the
/// same bits. The values match Icarus Verilog 13.0.
#[test]
fn arithmetic_under_a_narrow_target_keeps_the_x_of_high_bits() {
    let text = run(
        r#"
module top;
  logic [0:8] v1 [0:3];
  logic [0:8] q;
  logic [6:0] u, n;
  logic [2:0] a, m;
  logic b, c;
  int i;
  logic o1, o2, o3, o4, o5, o6;
  logic [1:0] o7;
  logic [3:0] o8;
  wire w1 = a + 3'd1;
  wire [1:0] w2 = m * 3'd3;
  wire w3 = {2'bxx, v1[3][1]} - (u + v1[i][6 -: 4]);
  always_comb begin
    o1 = ({2'bxx, q[1]} - (u + q[6 -: 4]));
    o2 = ({a, b} + c);
    o3 = m * 2'd3;
    o4 = (a - 1'b1);
    o5 = {2'bxx, b} & 3'b111;
    o6 = ({2'bxx, v1[3][1]} - (u + v1[i][6 -: 4]));
    o7 = n + 7'd1;
    o8 = u + 7'd5;
  end
  initial begin
    v1[0] = 9'h113; v1[3] = 9'h1de; q = 9'h113; u = 7'd10; n = 7'bx000_011;
    a = 3'bx10; m = 3'bx01; b = 1'b0; c = 1'b0; i = 0;
    #1 $display("ar %b %b %b %b %b %b %b %h | %b %b %b", o1, o2, o3, o4, o5, o6, o7, o8, w1, w2, w3);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "ar x x x x 0 x xx f | x xx x";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.5.1: a continuous assignment of one bit selected by a constant
/// index is a one-bit copy, also when the index is a signed literal or a
/// genvar that is not negative: a plain `5`, `3'sd2` and `32'sd6` are
/// signed. Taking only unsigned literals left such copies as compiled
/// assignments. The values match Icarus Verilog 13.0.
#[test]
fn signed_literal_and_genvar_bit_selects_stay_one_bit_copies() {
    let text = run(
        r#"
module top;
  logic [0:7] d = 8'b1011_0010;
  logic [7:0] e = 8'b1011_0010;
  wire r1 = d[5];
  wire r2 = d[3'sd2];
  wire r3 = e[32'sd6];
  wire [3:0] g;
  for (genvar i = 0; i < 4; i++) begin : u
    assign g[i] = e[i];
  end
  initial begin
    #1 $display("T| %b %b %b %b", r1, r2, r3, g);
    d = ~d; e = ~e;
    #1 $display("T| %b %b %b %b", r1, r2, r3, g);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["T| 0 1 0 0010", "T| 1 0 1 1101"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert_eq!(entry_hist(&text, "gate"), 7, "{text}");
}

/// §11.5.1: a bit-select whose index has an x or z bit names no bit and
/// reads x, whether the x comes from a literal or a parameter and however
/// the index combines it; a store through one writes nothing. Folded in 64
/// bits, such an index read bit 0. The values match Icarus Verilog 13.0.
#[test]
fn x_and_z_constant_indices_read_x() {
    let text = run(
        r#"
module top;
  localparam logic [3:0] PX = 4'bx;
  localparam logic [3:0] PZ = 4'b1z;
  logic [7:0] d = 8'b1010_0111;
  logic [0:7] a = 8'b1010_0111;
  wire r1 = d[PX];
  wire r2 = d[4'bx];
  wire r3 = d[2'bz1];
  wire r4 = a[PZ];
  wire r5 = d[PX + 4'd1];
  wire r6 = d[-PX];
  logic p1, p2, p3;
  logic [7:0] q1, q2;
  logic [0:7] q3;
  always_comb begin
    p1 = d[PX]; p2 = a[4'bx]; p3 = d[PX + 4'd1];
    q1 = d; q1[PX] = 1'b0;
    q2 = d; q2[4'bz] = 1'b0; q2[PX - 1] = 1'b0;
    q3 = a; q3[PZ] = 1'b0;
  end
  initial #1 $display("xi %b %b %b %b %b %b | %b %b %b | %b %b %b", r1, r2, r3, r4, r5, r6, p1, p2, p3, q1, q2, q3);
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "xi x x x x x x | x x x | 10100111 10100111 10100111";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.5.1: an index with an x bit reads x also when the x comes from a
/// package parameter (`pk::PX`) or a member of a structure parameter
/// (`SP.a`); folded as 0, each read bit 0. Concatenations and replications
/// with x bits read x as well. The values match Icarus Verilog 13.0, except
/// those through `SP`, whose members it does not take; they follow §11.5.1.
#[test]
fn package_and_member_parameters_with_x_bits_read_x() {
    let text = run(
        r#"
package pk;
  localparam logic [3:0] PX = 4'b0x10;
  localparam logic [2:0] P2 = 3'd2;
endpackage
module top;
  typedef struct packed { logic [2:0] a; logic [2:0] b; } s_t;
  localparam s_t SP = {3'bx01, 3'd3};
  logic [7:0] d = 8'b1010_0111;
  logic [0:7] a = 8'b1010_0111;
  wire r1 = d[pk::PX];
  wire r2 = d[SP.a];
  wire r3 = d[{1'b0, 2'bx1}];
  wire r4 = d[{2{1'bx}}];
  wire r5 = a[pk::PX + 4'd1];
  wire r6 = d[SP.b];
  wire r7 = d[pk::P2];
  wire r8 = d[{1'b0, 2'b11}];
  logic p1, p2, p3, p4;
  always_comb begin p1 = d[pk::PX]; p2 = d[SP.a]; p3 = d[{1'b0, 2'bx1}]; p4 = a[{2{1'bz}}]; end
  initial #1 $display("xj %b %b %b %b %b %b %b %b | %b %b %b %b", r1, r2, r3, r4, r5, r6, r7, r8, p1, p2, p3, p4);
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    let want = "xj x x x x x 0 1 0 | x x x x";
    assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.5.1: a run-time index outside its own packed dimension selects no
/// element and reads x, and a signed index keeps its sign. The compiled
/// offset summed the indices unchecked, so `pv[1][i]` with `i` -3 read a
/// bit of `pv[0]`, and took a narrow signed index unsigned, so `pv[1][s3]`
/// with a 3-bit `s3` of -1 read bit 7. This held for chained selects of
/// descending, ascending, offset and three-dimensional packed vectors, for
/// packed selects of unpacked array elements, for members of packed
/// structures, and for a middle dimension (`p3[1][s3]`). Each `T` line
/// matches the `I` line the procedural code prints, by the interpreter;
/// the in-range values match Verilator 5.046.
#[test]
fn packed_element_indices_outside_their_dimension_read_x() {
    let text = run(
        r#"
module top;
  logic signed [2:0] s3; logic signed [5:0] s; logic [2:0] u3; logic [1:0] u2; int k, i;
  logic [3:0][7:0] pv; logic [0:3][0:7] pa; logic [5:2][9:2] po; logic [3:0][1:0][7:0] p3;
  logic [3:0][7:0] um [2]; logic [0:3][0:7] ua [2];
  typedef struct packed { logic [1:0][7:0] a; logic [7:0] b; } st_t; st_t st;
  wire c01 = pv[1][s3];
  wire c02 = pv[k][s3];
  wire c03 = pv[1][s];
  wire c04 = pv[1][i];
  wire c05 = pa[1][s3];
  wire c06 = pa[k][s3];
  wire c07 = pa[1][i];
  wire c08 = p3[1][1][s3];
  wire c09 = p3[1][k][s];
  wire c10 = um[1][1][s3];
  wire c11 = um[k][1][i];
  wire c12 = st.a[1][s3];
  wire c13 = st.b[s3];
  wire c14 = pv[1][u3];
  wire c15 = po[i][s3 + 4];
  wire c16 = po[3][i];
  wire c17 = ua[1][1][s3];
  wire c18 = pv[s3][1];
  wire c19 = pv[u2][u3];
  wire c20 = p3[s3][1][1];
  wire [7:0] e1 = pv[s3];
  wire [7:0] e2 = pa[s3];
  wire [7:0] e3 = um[1][s3];
  wire [15:0] e4 = p3[s3];
  wire [7:0] e5 = st.a[s3];
  wire [7:0] e6 = p3[1][s3];
  wire [7:0] e7 = po[i];
  initial begin
    pv = 32'h5a3c_cdef; pa = 32'h12cd_ef34; po = 32'h9876_5432; p3 = 64'h1234_5678_cdef_ffff; um[1] = pv; um[0] = ~pv; ua[1] = pa; ua[0] = ~pa;
    st = 24'hcdefff; k = 1;
    for (int j = -4; j < 4; j++) begin
      s3 = j; s = j; i = j; u3 = j; u2 = j;
      #1 $display("T %0d %b%b%b%b%b%b%b%b%b%b %b%b%b%b%b%b%b%b%b%b %h %h %h %h %h %h %h", j, c01, c02, c03, c04, c05, c06, c07, c08, c09, c10,
        c11, c12, c13, c14, c15, c16, c17, c18, c19, c20, e1, e2, e3, e4, e5, e6, e7);
      $display("I %0d %b%b%b%b%b%b%b%b%b%b %b%b%b%b%b%b%b%b%b%b %h %h %h %h %h %h %h", j,
        pv[1][s3], pv[k][s3], pv[1][s], pv[1][i], pa[1][s3], pa[k][s3], pa[1][i], p3[1][1][s3], p3[1][k][s], um[1][1][s3],
        um[k][1][i], st.a[1][s3], st.b[s3], pv[1][u3], po[i][s3 + 4], po[3][i], ua[1][1][s3], pv[s3][1], pv[u2][u3], p3[s3][1][1],
        pv[s3], pa[s3], um[1][s3], p3[s3], st.a[s3], p3[1][s3], po[i]);
    end
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in [
        "T -4 xxxxxxxxxx xxx0xxxx0x xx xx xx xxxx xx xx xx",
        "T -3 xxxxxxxxxx xxx0xxxx0x xx xx xx xxxx xx xx xx",
        "T -2 xxxxxxxxxx xxx1xxxx0x xx xx xx xxxx xx xx xx",
        "T -1 xxxxxxxxxx xxx1xxxx0x xx xx xx xxxx xx xx xx",
        "T 0 1111111111 1111xx1111 ef 12 ef ffff ef ef xx",
        "T 1 0000111000 0010xx1000 cd cd cd cdef cd cd xx",
        "T 2 1111000111 1111100011 3c ef 3c 5678 xx xx 32",
        "T 3 1111000111 1111000111 5a 34 5a 1234 xx xx 54",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
        let interp = format!("I{}", &want[1..]);
        assert!(
            text.lines().any(|l| l == interp),
            "missing {interp:?}:\n{text}"
        );
    }
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.5.1: a block that also selects from an ascending array element
/// compiles, and so reads packed elements through the compiled offset; an
/// index outside its dimension there reads x as well (`pv[1][s3]` with
/// `s3` -1, `pv[1][i]` with `i` -3).
#[test]
fn compiled_blocks_with_element_selects_read_x_outside_a_dimension() {
    let text = run(
        r#"
module top;
  logic signed [2:0] s3; int i; logic [1:0] ix; logic [2:0] k; logic [3:0][7:0] pv; logic [0:7] qa [4]; logic [1:0] a, b, c;
  always_comb begin a = {pv[1][s3], qa[ix][k]}; end
  always_comb begin b = {pv[1][i], qa[ix][k]}; end
  always_comb begin c = {pv[1][s3], pv[1][i]}; end
  initial begin pv = 32'h0000_cdef; foreach (qa[j]) qa[j] = 8'h96 + j; ix = 1; k = 3; s3 = -1; i = -3; #1 $display("T %b %b %b", a, b, c); s3 = 2; i = 2; #1 $display("T %b %b %b", a, b, c); $finish; end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in ["T x1 x1 xx", "T 11 11 11"] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert!(entry_hist(&text, "alwaysblk_c") > 0, "{text}");
}

/// §11.5.1: one run-time index of a packed vector selects a whole element,
/// and the same rules hold there: a signed index keeps its sign and one
/// outside the dimension reads x or writes nothing. With a 3-bit `s` of -4,
/// `pv[s]` on `[4:1]` read element 4 and `wb[s] = '1` and `wn[s] <= '1`
/// wrote it; with `s` -1, `pn[s]` on `[-1:-2]` and the struct member
/// `st.m[s]` on `[1:-2]` read x. Each `E` line's selects match the `F` line
/// the procedural code prints, by the interpreter; the in-range values
/// match Verilator 5.046.
#[test]
fn packed_element_selects_and_stores_keep_a_signed_index() {
    let text = run(
        r#"
module top;
  logic clk = 0; logic signed [2:0] s3; int i;
  logic [4:1][3:0] pv; logic [-1:-2][3:0] pn; logic [1:4][3:0] pa;
  typedef struct packed { logic [1:0] h; logic [1:-2][1:0] m; } t_t; t_t st;
  logic [4:1][3:0] wb, wn; logic [1:4][3:0] wa;
  wire [3:0] c1 = pv[s3];
  wire [3:0] c2 = pn[s3];
  wire [3:0] c3 = pa[s3];
  wire [1:0] c4 = st.m[s3];
  wire [3:0] c5 = pv[i];
  always @(posedge clk) begin
    wb = 0; wb[s3] = '1;
    wn <= 0; wn[s3] <= '1;
    wa = 0; wa[i] = '1;
  end
  initial begin
    pv = 16'h4321; pn = 8'h65; pa = 16'h89ab; st = 10'h2e4;
    for (int j = -4; j < 4; j++) begin
      s3 = j; i = j;
      #1 clk = 1; #1 clk = 0;
      #1 $display("E %0d %h %h %h %b %h %h %h %h", j, c1, c2, c3, c4, c5, wb, wn, wa);
      $display("F %0d %h %h %h %b %h", j, pv[s3], pn[s3], pa[s3], st.m[s3], pv[i]);
    end
    $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in [
        "E -4 x x x xx x 0000 0000 0000",
        "E -3 x x x xx x 0000 0000 0000",
        "E -2 x 5 x 00 x 0000 0000 0000",
        "E -1 x 6 x 01 x 0000 0000 0000",
        "E 0 x x x 10 x 0000 0000 0000",
        "E 1 1 x 8 11 1 000f 000f f000",
        "E 2 2 x 9 xx 2 00f0 00f0 0f00",
        "E 3 3 x a xx 3 0f00 0f00 00f0",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
        let fields: Vec<&str> = want.split(' ').take(7).collect();
        let interp = format!("F {}", fields[1..].join(" "));
        assert!(
            text.lines().any(|l| l == interp),
            "missing {interp:?}:\n{text}"
        );
    }
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
}

/// §11.5.1: the offset of an index outside its packed dimension is one past
/// the vector, not an x constant, so a block that reads packed elements
/// through `int` loop indices still runs on the two-state path, which bails
/// at run time only when such an index occurs. With an x constant every
/// evaluation of the block ran four-state. The sum matches Verilator 5.046.
#[test]
fn checked_packed_element_indices_keep_the_two_state_path() {
    let text = run(
        r#"
module top; parameter N = 1000;
  logic clk = 0; logic [7:0][7:0] pv; logic [0:7][7:0] pa; logic [15:0] acc; logic [2:0] u;
  always @(posedge clk) begin
    for (int j = 0; j < 8; j++)
      for (int k = 0; k < 8; k++) acc = acc + pv[j][k] + pa[k][j];
    for (int j = 0; j < 8; j++) begin u = j; acc = acc ^ pv[u][u] ^ pv[u]; end
    pv = {pv[6:0], pv[7] ^ acc[7:0]};
  end
  initial begin
    pv = 64'h0123456789abcdef; pa = 64'hfedcba9876543210; acc = 0;
    repeat (N) begin #1 clk = 1; #1 clk = 0; end
    $display("acc %h", acc); $finish;
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    assert!(text.lines().any(|l| l == "acc c597"), "{text}");
    let evals = text
        .lines()
        .find_map(|l| l.strip_prefix("[PROF] two_state_evals="))
        .and_then(|v| v.split(' ').next())
        .and_then(|v| v.parse::<u64>().ok());
    assert_eq!(evals, Some(1000), "{text}");
}

/// §11.5.1: a constant-count loop's index needs no check where the loop
/// stays inside the dimension (`pv[j][k]` for `j` 0 to 3 on `[3:0]`), and
/// gets one where it does not: `pv[j][1]` for `j` 4 and 5 and `pv[1][j]`
/// for `j` -2 and -1 read x. The in-range bits match Verilator 5.046.
#[test]
fn loop_indices_of_packed_elements_are_checked_only_past_the_dimension() {
    let text = run(
        r#"
module top;
  logic [3:0][7:0] pv; logic [7:0] a, b, c;
  always_comb begin
    a = 0;
    for (int j = 0; j < 4; j++)
      for (int k = 0; k < 8; k++) a[k] = a[k] ^ pv[j][k];
    b = 0;
    for (int j = 0; j < 6; j++) b[j] = pv[j][1];
    c = 0;
    for (int j = -2; j < 2; j++) c[j + 2] = pv[1][j];
  end
  initial begin
    pv = 32'h5a3c_cdef;
    #1 $display("L %b %b %b", a, b, c);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    assert!(
        text.lines().any(|l| l == "L 01000100 00xx1001 000001xx"),
        "{text}"
    );
    assert!(entry_hist(&text, "alwaysblk_c") > 0, "{text}");
}

/// §10.7, §11.8.1: a store extends its value to the target's width by the
/// value's own signedness. Under the JIT a signed value narrower than its
/// target was stored zero-extended: `v <= s2` with a 2-bit `s2` of -2 wrote
/// 8'h02, and so did the nonblocking stores into a constant range, an
/// array element and the element read `r <= m[i]` of a signed array.
/// Every store kind below, into ascending and descending targets, must
/// match the interpreter, whose values match Verilator 5.046 where they
/// hold no x; a sign bit of x extends as x.
#[cfg(feature = "jit")]
#[test]
fn jit_stores_extend_a_narrow_signed_value_by_its_sign() {
    let src = r#"
module top;
  logic clk = 0; int i = 3; int e = 4;
  logic signed [1:0] s2 = -2; logic signed [2:0] s3 = -3; logic signed [1:0] sx = 2'sbx0; logic [1:0] u2 = 2'b10;
  logic signed [3:0] sm [0:3]; logic [0:7] sa [0:3]; logic [7:0] sd [0:3];
  logic [7:0] v0 = 0, v1 = 0, v2 = 0, v3 = 0, v4 = 0, v5 = 0, v6 = 0, v7 = 0;
  logic [0:7] a0 = 0, a1 = 0, a2 = 0;
  logic [15:0] p0 = 0, p1 = 0, p2 = 0, p3 = 0; logic [0:15] q0 = 0, q1 = 0, q2 = 0, q3 = 0;
  logic [7:0] n0 [0:3], n1 [0:3], b0 [0:3], b1 [0:3]; logic [0:7] na [0:3], ba [0:3];
  logic [11:0] r0 = 0, r1 = 0; logic [7:0] d0 = 0, d1 = 0;
  always @(posedge clk) v0 <= s2;
  always @(posedge clk) v1 = s3;
  always @(posedge clk) v2 <= sx;
  always @(posedge clk) v3 <= $signed(u2);
  always @(posedge clk) v4 <= 2'sb10;
  always @(posedge clk) begin v5 = s2; v6 <= s3; end
  always @(posedge clk) v7 <= sm[i];
  always @(posedge clk) a0 <= s2;
  always @(posedge clk) a1 = s3;
  always @(posedge clk) a2 <= sx;
  always @(posedge clk) p0[11:4] <= s2;
  always @(posedge clk) p1[11:4] = s3;
  always @(posedge clk) p2[i +: 8] <= s2;
  always @(posedge clk) p3[e +: 8] = s3;
  always @(posedge clk) q0[4:11] <= s2;
  always @(posedge clk) q1[4:11] = s3;
  always @(posedge clk) q2[i +: 8] <= s2;
  always @(posedge clk) q3[e +: 8] = sx;
  always @(posedge clk) begin n0[1] <= s2; n1[i] <= s3; na[i] <= s2; end
  always @(posedge clk) begin b0[2] = s2; b1[i] = s3; ba[i] = sx; end
  always @(posedge clk) begin sd[i] <= sm[1]; sa[i] <= sm[2]; end
  always @(posedge clk) r0 <= #1 s3;
  always @(posedge clk) r1[9:2] <= #1 s2;
  always @(posedge clk) #1 d0 = s2;
  always @(posedge clk) d1 <= s2 + s3;
  initial begin
    foreach (n0[k]) begin
      n0[k] = 0; n1[k] = 0; b0[k] = 0; b1[k] = 0; na[k] = 0; ba[k] = 0; sd[k] = 0; sa[k] = 0;
    end
    sm[0] = -1; sm[1] = -2; sm[2] = -7; sm[3] = -8;
    #1 clk = 1; #3;
    $display("S v %h %h %h %h %h %h %h %h", v0, v1, v2, v3, v4, v5, v6, v7);
    $display("S a %h %h %h", a0, a1, a2);
    $display("S p %h %h %h %h q %h %h %h %h", p0, p1, p2, p3, q0, q1, q2, q3);
    $display("S n %h %h %h b %h %h %h", n0[1], n1[3], na[3], b0[2], b1[3], ba[3]);
    $display("S s %h %h r %h %h d %h %h", sd[3], sa[3], r0, r1, d0, d1);
    $finish;
  end
endmodule
"#;
    let want = [
        "S v fe fd xX fe fe fe fd f8",
        "S a fe fd xX",
        "S p 0fe0 0fd0 07f0 0fd0 q 0fe0 0fd0 1fc0 0xX0",
        "S n fe fd fe b fe fd xX",
        "S s fe f9 r ffd 3f8 d fe fb",
    ];
    for jit in ["0", "1"] {
        let text = run(src, ("XEZIM_JIT", jit));
        assert!(!text.contains("init failed"), "{text}");
        for w in want {
            assert!(
                text.lines().any(|l| l == w),
                "XEZIM_JIT={jit}: missing {w:?}:\n{text}"
            );
        }
    }
}

/// §10.7: a store extends a signed value by its sign bit when that bit is
/// x or z, as Icarus Verilog 13.0 does. A nonblocking store into an array
/// element zero-extended such a value: `m[1] <= s` with a 7-bit `s` of
/// 7'bx01101x wrote 26'b0...0x01101x, while `v <= s` wrote x above it.
#[test]
fn nonblocking_element_stores_extend_an_x_sign_bit() {
    let text = run(
        r#"
module top;
  logic clk = 0; int i = 1;
  logic signed [6:0] s3 = 7'bx01101x; logic signed [1:0] s2 = 2'sbz0;
  logic [25:0] a [0:3], b [0:3], c [0:3]; logic [0:25] d [0:3]; logic [25:0] v;
  always @(posedge clk) a[0] <= s3;
  always @(posedge clk) b[i] <= s3;
  always @(posedge clk) c[i + 1] <= s2;
  always @(posedge clk) d[3] <= s2;
  always @(posedge clk) v <= s3;
  initial begin
    foreach (a[q]) begin a[q] = 0; b[q] = 0; c[q] = 0; d[q] = 0; end
    #1 clk = 1; #1;
    $display("S %b %b %b", a[0], b[1], v);
    $display("S %b %b", c[2], d[3]);
    $finish;
  end
endmodule
"#,
        ("XEZIM_JIT", "0"),
    );
    let x = "xxxxxxxxxxxxxxxxxxxx01101x";
    let z = "zzzzzzzzzzzzzzzzzzzzzzzzz0";
    for want in [format!("S {x} {x} {x}"), format!("S {z} {z}")] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
}

/// §10.7: a nonblocking store into a part of a vector, or of an array
/// element, extends a signed value whose sign bit is x or z by that bit, as
/// Icarus Verilog 13.0 does. `t[13:6] <= s` and `m[1][j +: 8] <= s` with a
/// 3-bit `s` of 3'bx01 wrote 00000x01 into the part, while the blocking
/// `t[13:6] = s` wrote xxxxxx01.
#[test]
fn nonblocking_part_stores_extend_an_x_sign_bit() {
    let text = run(
        r#"
module top;
  logic clk = 0; int j = 3;
  logic signed [2:0] sx = 3'bx01; logic [2:0] ux = 3'bz01;
  logic [15:0] t1 = 0, t2 = 0, t3 = 0, t4 = 0; logic [0:15] t5 = 0; logic [15:0] m [0:3];
  always @(posedge clk) t1[13:6] <= sx;
  always @(posedge clk) t2[13:6] <= $signed(ux);
  always @(posedge clk) t3[j +: 8] <= sx;
  always @(posedge clk) t4[13:6] = sx;
  always @(posedge clk) t5[2:9] <= sx;
  always @(posedge clk) m[1][j +: 8] <= sx;
  initial begin
    m[1] = 0;
    #1 clk = 1; #1;
    $display("S %b %b %b", t1, t2, t3);
    $display("S %b %b %b", t4, t5, m[1]);
    $finish;
  end
endmodule
"#,
        ("XEZIM_JIT", "0"),
    );
    for want in [
        "S 00xxxxxx01000000 00zzzzzz01000000 00000xxxxxx01000",
        "S 00xxxxxx01000000 00xxxxxx01000000 00000xxxxxx01000",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
}

/// §10.7, §11.8.1: a bit, part or indexed select is unsigned, so a store
/// zero-extends it. Under the JIT a register that a `case` arm reused after
/// a signed value kept that value's sign when a select was loaded into it,
/// and the store sign-extended the select: `a[i] <= u8[3:0]` after
/// `a[i] <= s4` wrote 8'hf9 for 8'h09. The values are those of Verilator
/// 5.046.
#[cfg(feature = "jit")]
#[test]
fn jit_stores_of_unsigned_selects_after_signed_values_zero_extend() {
    let src = r#"
module top; logic clk = 0; logic [1:0] sel; int i; logic signed [3:0] s4; logic [7:0] u8; logic signed [7:0] s8; logic [7:0] a [0:3], b [0:3], v, w, x, y, z; logic [15:0] p, q; logic signed [3:0] m [0:3];
  always @(posedge clk) case (sel) 0: a[i] <= s4; 1: a[i] <= u8[3:0]; 2: a[i] <= s8[3:0]; default: a[i] <= u8[i +: 4]; endcase
  always @(posedge clk) case (sel) 0: v <= s4; 1: v <= u8[3]; 2: v <= s8[i]; default: v <= s8[7:4]; endcase
  always @(posedge clk) if (sel[0]) w <= s4; else w <= u8[7:4];
  always @(posedge clk) begin if (sel[0]) x = s4; else x = s8[i +: 3]; y <= x[3:0]; end
  always @(posedge clk) begin p[11:4] <= sel[1] ? s8[3:0] : u8[3:0]; if (sel[0]) q[11:4] <= s4; else q[11:4] <= s8[3:0]; end
  always @(posedge clk) case (sel) 0: b[i] = s4; 1: b[i] = u8[3:0]; 2: b[i] = m[i]; default: b[i] = m[i][2:0]; endcase
  always @(posedge clk) case (sel) 0: z <= m[i]; 1: z <= {u8[3:0]}; 2: z <= m[i][3:1]; default: z <= s4 + m[i]; endcase
  initial begin p = 0; q = 0; for (int k = 0; k < 4; k++) begin a[k] = 0; b[k] = 0; m[k] = k * 5 + 9; end for (int k = 0; k < 64; k++) begin sel = k; i = (k / 4) % 4; s4 = k * 7; u8 = k * 37; s8 = k * 91; #1 clk = 1; #1 clk = 0; $display("T %0d %h %h %h %h %h %h %h %h %h", k, a[i], v, w, x, y, p, q, b[i], z); end $finish; end endmodule
"#;
    let want = [
        "T 0 00 00 00 00 00 0000 0000 00 f9",
        "T 1 05 00 07 07 07 0050 0070 05 05",
        "T 2 06 00 04 06 06 0060 0060 f9 04",
        "T 3 0f 01 05 05 05 0010 0050 01 fe",
        "T 4 fc fc 09 06 06 0040 00c0 fc fe",
        "T 5 09 01 03 03 03 0090 0030 09 09",
        "T 6 02 01 0d 01 01 0020 0020 fe 07",
        "T 7 01 07 01 01 01 00d0 0010 06 ff",
        "T 8 f8 f8 02 06 06 0080 0080 f8 03",
        "T 9 0d 01 ff ff 0f 00d0 0ff0 0d 0d",
        "T 10 0e 01 07 03 03 00e0 00e0 03 01",
        "T 11 05 0e fd fd 0d 0090 0fd0 03 00",
        "T 12 04 04 0b 00 00 00c0 0040 04 f8",
        "T 13 01 00 fb fb 0b 0010 0fb0 01 01",
        "T 14 0a 01 00 07 07 00a0 00a0 f8 04",
        "T 15 05 05 f9 f9 09 0050 0f90 00 f1",
        "T 16 00 00 05 00 00 0000 0000 00 f9",
        "T 17 05 00 07 07 07 0050 0070 05 05",
        "T 18 06 00 09 06 06 0060 0060 f9 04",
        "T 19 0f 0c 05 05 05 0010 0050 01 fe",
        "T 20 fc fc 0e 06 06 0040 00c0 fc fe",
        "T 21 09 01 03 03 03 0090 0030 09 09",
        "T 22 02 01 02 01 01 0020 0020 fe 07",
        "T 23 09 02 01 01 01 00d0 0010 06 ff",
        "T 24 f8 f8 07 02 02 0080 0080 f8 03",
        "T 25 0d 01 ff ff 0f 00d0 0ff0 0d 0d",
        "T 26 0e 01 0c 07 07 00e0 00e0 03 01",
        "T 27 09 09 fd fd 0d 0090 0fd0 03 00",
        "T 28 04 04 00 06 06 00c0 0040 04 f8",
        "T 29 01 00 fb fb 0b 0010 0fb0 01 01",
        "T 30 0a 01 05 05 05 00a0 00a0 f8 04",
        "T 31 0f 00 f9 f9 09 0050 0f90 00 f1",
        "T 32 00 00 0a 00 00 0000 0000 00 f9",
        "T 33 05 00 07 07 07 0050 0070 05 05",
        "T 34 06 00 0e 06 06 0060 0060 f9 04",
        "T 35 0f 07 05 05 05 0010 0050 01 fe",
        "T 36 fc fc 03 06 06 0040 00c0 fc fe",
        "T 37 09 01 03 03 03 0090 0030 09 09",
        "T 38 02 01 07 01 01 0020 0020 fe 07",
        "T 39 01 0d 01 01 01 00d0 0010 06 ff",
        "T 40 f8 f8 0c 06 06 0080 0080 f8 03",
        "T 41 0d 01 ff ff 0f 00d0 0ff0 0d 0d",
        "T 42 0e 01 01 03 03 00e0 00e0 03 01",
        "T 43 0d 04 fd fd 0d 0090 0fd0 03 00",
        "T 44 04 04 05 04 04 00c0 0040 04 f8",
        "T 45 01 00 fb fb 0b 0010 0fb0 01 01",
        "T 46 0a 01 0a 03 03 00a0 00a0 f8 04",
        "T 47 09 0b f9 f9 09 0050 0f90 00 f1",
        "T 48 00 00 0f 00 00 0000 0000 00 f9",
        "T 49 05 00 07 07 07 0050 0070 05 05",
        "T 50 06 00 03 06 06 0060 0060 f9 04",
        "T 51 0f 02 05 05 05 0010 0050 01 fe",
        "T 52 fc fc 08 06 06 0040 00c0 fc fe",
        "T 53 09 01 03 03 03 0090 0030 09 09",
        "T 54 02 01 0c 01 01 0020 0020 fe 07",
        "T 55 09 08 01 01 01 00d0 0010 06 ff",
        "T 56 f8 f8 01 02 02 0080 0080 f8 03",
        "T 57 0d 01 ff ff 0f 00d0 0ff0 0d 0d",
        "T 58 0e 01 06 07 07 00e0 00e0 03 01",
        "T 59 01 0f fd fd 0d 0090 0fd0 03 00",
        "T 60 04 04 0a 02 02 00c0 0040 04 f8",
        "T 61 01 00 fb fb 0b 0010 0fb0 01 01",
        "T 62 0a 01 0f 01 01 00a0 00a0 f8 04",
        "T 63 03 06 f9 f9 09 0050 0f90 00 f1",
    ];
    for jit in ["0", "1"] {
        let text = run(src, ("XEZIM_JIT", jit));
        let got: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(got, want, "XEZIM_JIT={jit}:\n{text}");
    }
}

/// §6.8, §10.7, §13.4.1: a local or a function's result written on both
/// sides of an `if` or a `case`, by a signed value on one and an unsigned
/// select on the other, holds its declared type after the join, and a
/// store extends it by that type. Under the JIT the select's register kept
/// the other arm's sign: `return b[3:0]` from a signed 8-bit function was
/// extended from its fourth bit. The values are those of Verilator 5.046.
#[cfg(feature = "jit")]
#[test]
fn jit_stores_after_branches_extend_by_the_declared_type() {
    let src = r#"
module top; logic clk = 0; logic [1:0] sel; int i; logic signed [3:0] s4; logic [7:0] u8; logic signed [7:0] s8;
  logic [15:0] v0, v1, v2, v3, v4, v5, v6, v7, v8, v9;
  function automatic logic [7:0] fu(input logic c, input logic signed [3:0] a, input logic [7:0] b); if (c) return a; else return b[3:0]; endfunction
  function automatic logic signed [7:0] fs(input logic c, input logic signed [3:0] a, input logic [7:0] b); if (c) return a; else return b[3:0]; endfunction
  function automatic logic [15:0] fl(input logic c, input logic signed [3:0] a, input logic [7:0] b); logic [7:0] loc; if (c) loc = a; else loc = b[3:0]; fl = loc; endfunction
  function automatic logic [15:0] fls(input logic c, input logic signed [3:0] a, input logic [7:0] b); logic signed [7:0] loc; if (c) loc = b[3:0]; else loc = a; return loc; endfunction
  always @(posedge clk) begin automatic logic [7:0] loc; if (sel[0]) loc = s4; else loc = u8[3:0]; v0 <= loc; end
  always @(posedge clk) begin automatic logic signed [7:0] loc; if (sel[0]) loc = u8[3:0]; else loc = s4; v1 <= loc; end
  always @(posedge clk) begin automatic logic signed [5:0] loc; case (sel) 0: loc = s4; 1: loc = u8[5:2]; 2: loc = s8[i +: 3]; default: loc = s8; endcase v2 <= loc; end
  always @(posedge clk) begin automatic logic [5:0] loc; case (sel) 0: loc = s4; 1: loc = u8[5:2]; 2: loc = s8[3:0]; default: loc = s8; endcase v3 <= loc; end
  always @(posedge clk) begin v4 <= fu(sel[0], s4, u8); v5 <= fs(sel[1], s4, u8); v6 <= fl(sel[0], s4, u8); v7 <= fls(sel[1], s4, u8); end
  always @(posedge clk) begin automatic logic signed [3:0] t; t = sel[0] ? s4 : s8[3:0]; v8 <= sel[1] ? t : s4; end
  always @(posedge clk) begin automatic int k; k = 0; for (int j = 0; j < 2; j++) if (sel[j]) k = k + s4; else k = k + u8[3:0]; v9 <= k; end
  initial begin for (int k = 0; k < 64; k++) begin sel = k; i = (k / 4) % 4; s4 = k * 7; u8 = k * 37; s8 = k * 91; #1 clk = 1; #1 clk = 0; $display("T %0d %h %h %h %h %h %h %h %h %h %h", k, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9); end $finish; end endmodule
"#;
    let want = [
        "T 0 0000 0000 0000 0000 0000 0000 0000 0000 0000 0000",
        "T 1 0007 0005 0009 0009 0007 0005 0007 0007 0007 000c",
        "T 2 000a fffe 0006 0006 000a fffe 000a 000a 0006 0008",
        "T 3 0005 000f 0011 0011 0005 0005 0005 000f 0005 000a",
        "T 4 0004 fffc fffc 003c 0004 0004 0004 fffc fffc 0008",
        "T 5 0003 0009 000e 000e 0003 0009 0003 0003 0003 000c",
        "T 6 000e fffa 0001 0002 000e fffa 000e 000e 0002 0008",
        "T 7 0001 0003 fffd 003d 0001 0001 0001 0003 0001 0002",
        "T 8 0008 fff8 fff8 0038 0008 0008 0008 fff8 fff8 0010",
        "T 9 00ff 000d 0003 0003 00ff 000d 00ff ffff ffff 000c",
        "T 10 0002 0006 0003 000e 0002 0006 0002 0002 fffe 0008",
        "T 11 00fd 0007 ffe9 0029 00fd fffd 00fd 0007 fffd fffa",
        "T 12 000c 0004 0004 0004 000c 000c 000c 0004 0004 0018",
        "T 13 00fb 0001 0008 0008 00fb 0001 00fb fffb fffb fffc",
        "T 14 0006 0002 0007 000a 0006 0002 0006 0006 fffa 0008",
        "T 15 00f9 000b 0015 0015 00f9 fff9 00f9 000b fff9 fff2",
        "T 16 0000 0000 0000 0000 0000 0000 0000 0000 0000 0000",
        "T 17 0007 0005 000d 000d 0007 0005 0007 0007 0007 000c",
        "T 18 000a fffe 0006 0006 000a fffe 000a 000a 0006 0008",
        "T 19 0005 000f 0001 0001 0005 0005 0005 000f 0005 000a",
        "T 20 0004 fffc fffc 003c 0004 0004 0004 fffc fffc 0008",
        "T 21 0003 0009 0002 0002 0003 0009 0003 0003 0003 000c",
        "T 22 000e fffa 0001 0002 000e fffa 000e 000e 0002 0008",
        "T 23 0001 0003 ffed 002d 0001 0001 0001 0003 0001 0002",
        "T 24 0008 fff8 fff8 0038 0008 0008 0008 fff8 fff8 0010",
        "T 25 00ff 000d 0007 0007 00ff 000d 00ff ffff ffff 000c",
        "T 26 0002 0006 0007 000e 0002 0006 0002 0002 fffe 0008",
        "T 27 00fd 0007 0019 0019 00fd fffd 00fd 0007 fffd fffa",
        "T 28 000c 0004 0004 0004 000c 000c 000c 0004 0004 0018",
        "T 29 00fb 0001 000c 000c 00fb 0001 00fb fffb fffb fffc",
        "T 30 0006 0002 0005 000a 0006 0002 0006 0006 fffa 0008",
        "T 31 00f9 000b 0005 0005 00f9 fff9 00f9 000b fff9 fff2",
        "T 32 0000 0000 0000 0000 0000 0000 0000 0000 0000 0000",
        "T 33 0007 0005 0001 0001 0007 0005 0007 0007 0007 000c",
        "T 34 000a fffe 0006 0006 000a fffe 000a 000a 0006 0008",
        "T 35 0005 000f fff1 0031 0005 0005 0005 000f 0005 000a",
        "T 36 0004 fffc fffc 003c 0004 0004 0004 fffc fffc 0008",
        "T 37 0003 0009 0006 0006 0003 0009 0003 0003 0003 000c",
        "T 38 000e fffa 0001 0002 000e fffa 000e 000e 0002 0008",
        "T 39 0001 0003 001d 001d 0001 0001 0001 0003 0001 0002",
        "T 40 0008 fff8 fff8 0038 0008 0008 0008 fff8 fff8 0010",
        "T 41 00ff 000d 000b 000b 00ff 000d 00ff ffff ffff 000c",
        "T 42 0002 0006 0003 000e 0002 0006 0002 0002 fffe 0008",
        "T 43 00fd 0007 0009 0009 00fd fffd 00fd 0007 fffd fffa",
        "T 44 000c 0004 0004 0004 000c 000c 000c 0004 0004 0018",
        "T 45 00fb 0001 0000 0000 00fb 0001 00fb fffb fffb fffc",
        "T 46 0006 0002 0003 000a 0006 0002 0006 0006 fffa 0008",
        "T 47 00f9 000b fff5 0035 00f9 fff9 00f9 000b fff9 fff2",
        "T 48 0000 0000 0000 0000 0000 0000 0000 0000 0000 0000",
        "T 49 0007 0005 0005 0005 0007 0005 0007 0007 0007 000c",
        "T 50 000a fffe 0006 0006 000a fffe 000a 000a 0006 0008",
        "T 51 0005 000f ffe1 0021 0005 0005 0005 000f 0005 000a",
        "T 52 0004 fffc fffc 003c 0004 0004 0004 fffc fffc 0008",
        "T 53 0003 0009 000a 000a 0003 0009 0003 0003 0003 000c",
        "T 54 000e fffa 0001 0002 000e fffa 000e 000e 0002 0008",
        "T 55 0001 0003 000d 000d 0001 0001 0001 0003 0001 0002",
        "T 56 0008 fff8 fff8 0038 0008 0008 0008 fff8 fff8 0010",
        "T 57 00ff 000d 000f 000f 00ff 000d 00ff ffff ffff 000c",
        "T 58 0002 0006 0007 000e 0002 0006 0002 0002 fffe 0008",
        "T 59 00fd 0007 fff9 0039 00fd fffd 00fd 0007 fffd fffa",
        "T 60 000c 0004 0004 0004 000c 000c 000c 0004 0004 0018",
        "T 61 00fb 0001 0004 0004 00fb 0001 00fb fffb fffb fffc",
        "T 62 0006 0002 0001 000a 0006 0002 0006 0006 fffa 0008",
        "T 63 00f9 000b ffe5 0025 00f9 fff9 00f9 000b fff9 fff2",
    ];
    for jit in ["0", "1"] {
        let text = run(src, ("XEZIM_JIT", jit));
        let got: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(got, want, "XEZIM_JIT={jit}:\n{text}");
    }
}

/// §10.7, §12.5: a `case` whose arms assign constants to one variable,
/// which is lowered to a table, stores each constant extended by its own
/// sign: `y1 = 4'sb1010` into an 8-bit `y1` writes 8'hfa and `y1 = 4'd13`
/// writes 8'h0d. Under the JIT a table mixing signed and unsigned entries
/// zero-extended every one. The values are those of Verilator 5.046.
#[cfg(feature = "jit")]
#[test]
fn jit_case_tables_extend_each_entry_by_its_own_sign() {
    let src = r#"
module top; logic clk = 0; logic [1:0] sel; logic [7:0] y0, y1, y2; logic [15:0] v0, v1, v2;
  always @(posedge clk) begin case (sel) 2'd0: y0 = 4'sb1010; 2'd1: y0 = 4'sd3; 2'd2: y0 = -4'sd2; default: y0 = 4'sb1000; endcase v0 <= y0; end
  always @(posedge clk) begin case (sel) 2'd0: y1 = 4'sb1010; 2'd1: y1 = 4'd13; 2'd2: y1 = 6'sb100001; default: y1 = 3'sb101; endcase v1 <= y1; end
  always @(posedge clk) begin automatic logic signed [11:0] t; case (sel) 2'd0: t = 4'sb1010; 2'd1: t = 4'd13; 2'd2: t = 6'sb100001; default: t = 3'sb101; endcase v2 <= t; end
  initial begin for (int k = 0; k < 8; k++) begin sel = k; #1 clk = 1; #1 clk = 0; $display("T %0d %h %h %h", k, v0, v1, v2); end $finish; end endmodule
"#;
    let want = [
        "T 0 00fa 00fa fffa",
        "T 1 0003 000d 000d",
        "T 2 00fe 00e1 ffe1",
        "T 3 00f8 00fd fffd",
        "T 4 00fa 00fa fffa",
        "T 5 0003 000d 000d",
        "T 6 00fe 00e1 ffe1",
        "T 7 00f8 00fd fffd",
    ];
    for jit in ["0", "1"] {
        let text = run(src, ("XEZIM_JIT", jit));
        let got: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(got, want, "XEZIM_JIT={jit}:\n{text}");
    }
}

/// §6.8, §10.7, §11.8.1, §13.4.1: a value of one sign and width on one side
/// of a branch and another on the other is fitted on each path to the type
/// of what holds it, a function local, a block local or a function result,
/// or to the type of the `?:` (unsigned when either arm is), and a store
/// into a wider whole variable, constant range or array element extends it
/// by that type, under the JIT whichever path it came by. The arms come in
/// both orders, and an early `return` or a `break` (whose loop stays
/// interpreted) lies between them. The values are those of Verilator 5.046.
#[cfg(feature = "jit")]
#[test]
fn jit_stores_of_values_whose_branches_differ_in_sign_and_width() {
    let src = r#"
module top;
  logic clk = 0; logic [3:0] sel = 0; int i = 0;
  logic signed [3:0] s4 = 0; logic [7:0] u8 = 0; logic signed [7:0] s8 = 0; logic [2:0] u3 = 0; logic signed [5:0] s6 = 0;
  logic [15:0] w_fl00 = 0, r_fl00 = 0; logic [15:0] a_fl00 [0:3];
  logic [15:0] w_fl01 = 0, r_fl01 = 0; logic [15:0] a_fl01 [0:3];
  logic [15:0] w_fl10 = 0, r_fl10 = 0; logic [15:0] a_fl10 [0:3];
  logic [15:0] w_fl11 = 0, r_fl11 = 0; logic [15:0] a_fl11 [0:3];
  logic [15:0] w_bl00 = 0, r_bl00 = 0; logic [15:0] a_bl00 [0:3];
  logic [15:0] w_bl01 = 0, r_bl01 = 0; logic [15:0] a_bl01 [0:3];
  logic [15:0] w_bl10 = 0, r_bl10 = 0; logic [15:0] a_bl10 [0:3];
  logic [15:0] w_bl11 = 0, r_bl11 = 0; logic [15:0] a_bl11 [0:3];
  logic [15:0] w_fr00 = 0, r_fr00 = 0; logic [15:0] a_fr00 [0:3];
  logic [15:0] w_fr01 = 0, r_fr01 = 0; logic [15:0] a_fr01 [0:3];
  logic [15:0] w_fr10 = 0, r_fr10 = 0; logic [15:0] a_fr10 [0:3];
  logic [15:0] w_fr11 = 0, r_fr11 = 0; logic [15:0] a_fr11 [0:3];
  logic [15:0] w_fe00 = 0, r_fe00 = 0; logic [15:0] a_fe00 [0:3];
  logic [15:0] w_fe01 = 0, r_fe01 = 0; logic [15:0] a_fe01 [0:3];
  logic [15:0] w_fe10 = 0, r_fe10 = 0; logic [15:0] a_fe10 [0:3];
  logic [15:0] w_fe11 = 0, r_fe11 = 0; logic [15:0] a_fe11 [0:3];
  logic [15:0] w_fb00 = 0, r_fb00 = 0; logic [15:0] a_fb00 [0:3];
  logic [15:0] w_fb01 = 0, r_fb01 = 0; logic [15:0] a_fb01 [0:3];
  logic [15:0] w_fb10 = 0, r_fb10 = 0; logic [15:0] a_fb10 [0:3];
  logic [15:0] w_fb11 = 0, r_fb11 = 0; logic [15:0] a_fb11 [0:3];
  logic [15:0] w_bb00 = 0, r_bb00 = 0; logic [15:0] a_bb00 [0:3];
  logic [15:0] w_bb01 = 0, r_bb01 = 0; logic [15:0] a_bb01 [0:3];
  logic [15:0] w_bb10 = 0, r_bb10 = 0; logic [15:0] a_bb10 [0:3];
  logic [15:0] w_bb11 = 0, r_bb11 = 0; logic [15:0] a_bb11 [0:3];
  logic [15:0] w_tb00 = 0, r_tb00 = 0; logic [15:0] a_tb00 [0:3];
  logic [15:0] w_tb01 = 0, r_tb01 = 0; logic [15:0] a_tb01 [0:3];
  logic [15:0] w_tb10 = 0, r_tb10 = 0; logic [15:0] a_tb10 [0:3];
  logic [15:0] w_tb11 = 0, r_tb11 = 0; logic [15:0] a_tb11 [0:3];
  logic [15:0] w_tf00 = 0, r_tf00 = 0; logic [15:0] a_tf00 [0:3];
  logic [15:0] w_tf01 = 0, r_tf01 = 0; logic [15:0] a_tf01 [0:3];
  logic [15:0] w_tf10 = 0, r_tf10 = 0; logic [15:0] a_tf10 [0:3];
  logic [15:0] w_tf11 = 0, r_tf11 = 0; logic [15:0] a_tf11 [0:3];
  function automatic logic [5:0] f_fl00(input logic c); logic [5:0] loc; if (c) loc = s4; else loc = u8[6:2]; return loc; endfunction
  function automatic logic [5:0] f_fl01(input logic c); logic [5:0] loc; if (c) loc = u8[6:2]; else loc = s4; return loc; endfunction
  function automatic logic signed [5:0] f_fl10(input logic c); logic signed [5:0] loc; if (c) loc = s8[5:3]; else loc = s6; return loc; endfunction
  function automatic logic signed [5:0] f_fl11(input logic c); logic signed [5:0] loc; if (c) loc = s6; else loc = s8[5:3]; return loc; endfunction
  function automatic logic [5:0] f_fr00(input logic c); if (c) return u3; else return $signed(u8[7:1]); endfunction
  function automatic logic [5:0] f_fr01(input logic c); if (c) return $signed(u8[7:1]); else return u3; endfunction
  function automatic logic signed [5:0] f_fr10(input logic c); if (c) return -s4; else return u8; endfunction
  function automatic logic signed [5:0] f_fr11(input logic c); if (c) return u8; else return -s4; endfunction
  function automatic logic [5:0] f_fe00(input logic c, input logic d); if (c) return -s4; if (d) return u8; return u8[i]; endfunction
  function automatic logic [5:0] f_fe01(input logic c, input logic d); if (c) return u8; if (d) return -s4; return u8[2:0]; endfunction
  function automatic logic signed [5:0] f_fe10(input logic c, input logic d); if (c) return s4; if (d) return u8[6:2]; return u8[2:0]; endfunction
  function automatic logic signed [5:0] f_fe11(input logic c, input logic d); if (c) return u8[6:2]; if (d) return s4; return s4; endfunction
  function automatic logic [5:0] f_fb00(input logic [1:0] j); logic [5:0] loc; loc = s4; for (int k = 0; k < 3; k++) begin if (k == j) begin loc = u8[6:2]; break; end loc = u8[2:0]; end return loc; endfunction
  function automatic logic [5:0] f_fb01(input logic [1:0] j); logic [5:0] loc; loc = u8[6:2]; for (int k = 0; k < 3; k++) begin if (k == j) begin loc = s4; break; end loc = s4; end return loc; endfunction
  function automatic logic signed [5:0] f_fb10(input logic [1:0] j); logic signed [5:0] loc; loc = s8[5:3]; for (int k = 0; k < 3; k++) begin if (k == j) begin loc = s6; break; end loc = s4; end return loc; endfunction
  function automatic logic signed [5:0] f_fb11(input logic [1:0] j); logic signed [5:0] loc; loc = s6; for (int k = 0; k < 3; k++) begin if (k == j) begin loc = s8[5:3]; break; end loc = s6; end return loc; endfunction
  function automatic logic [5:0] f_tf00(input logic c); return c ? -s4 : u8; endfunction
  function automatic logic [5:0] f_tf01(input logic c); return c ? u8 : -s4; endfunction
  function automatic logic signed [5:0] f_tf10(input logic c); return c ? s4 : u8[6:2]; endfunction
  function automatic logic signed [5:0] f_tf11(input logic c); return c ? u8[6:2] : s4; endfunction
  always @(posedge clk) begin w_fl00 = f_fl00(sel[0]); r_fl00[13:2] <= f_fl00(sel[0]); a_fl00[i] = f_fl00(sel[0]); end
  always @(posedge clk) begin w_fl01 <= f_fl01(sel[0]); r_fl01[13:2] = f_fl01(sel[0]); a_fl01[i] <= f_fl01(sel[0]); end
  always @(posedge clk) begin w_fl10 <= f_fl10(sel[0]); r_fl10[13:2] <= f_fl10(sel[0]); a_fl10[i] = f_fl10(sel[0]); end
  always @(posedge clk) begin w_fl11 = f_fl11(sel[0]); r_fl11[13:2] = f_fl11(sel[0]); a_fl11[i] <= f_fl11(sel[0]); end
  always @(posedge clk) begin automatic logic [5:0] loc; if (sel[0]) loc = s8[5:3]; else loc = s6; w_bl00 = loc; r_bl00[13:2] <= loc; a_bl00[i] <= loc; end
  always @(posedge clk) begin automatic logic [5:0] loc; if (sel[0]) loc = s6; else loc = s8[5:3]; w_bl01 <= loc; r_bl01[13:2] = loc; a_bl01[i] = loc; end
  always @(posedge clk) begin automatic logic signed [5:0] loc; if (sel[0]) loc = u3; else loc = $signed(u8[7:1]); w_bl10 <= loc; r_bl10[13:2] <= loc; a_bl10[i] <= loc; end
  always @(posedge clk) begin automatic logic signed [5:0] loc; if (sel[0]) loc = $signed(u8[7:1]); else loc = u3; w_bl11 = loc; r_bl11[13:2] = loc; a_bl11[i] = loc; end
  always @(posedge clk) begin w_fr00 = f_fr00(sel[0]); r_fr00[13:2] <= f_fr00(sel[0]); a_fr00[i] = f_fr00(sel[0]); end
  always @(posedge clk) begin w_fr01 <= f_fr01(sel[0]); r_fr01[13:2] = f_fr01(sel[0]); a_fr01[i] <= f_fr01(sel[0]); end
  always @(posedge clk) begin w_fr10 <= f_fr10(sel[0]); r_fr10[13:2] <= f_fr10(sel[0]); a_fr10[i] = f_fr10(sel[0]); end
  always @(posedge clk) begin w_fr11 = f_fr11(sel[0]); r_fr11[13:2] = f_fr11(sel[0]); a_fr11[i] <= f_fr11(sel[0]); end
  always @(posedge clk) begin w_fe00 = f_fe00(sel[0], sel[1]); r_fe00[13:2] <= f_fe00(sel[0], sel[1]); a_fe00[i] <= f_fe00(sel[0], sel[1]); end
  always @(posedge clk) begin w_fe01 <= f_fe01(sel[0], sel[1]); r_fe01[13:2] = f_fe01(sel[0], sel[1]); a_fe01[i] = f_fe01(sel[0], sel[1]); end
  always @(posedge clk) begin w_fe10 <= f_fe10(sel[0], sel[1]); r_fe10[13:2] <= f_fe10(sel[0], sel[1]); a_fe10[i] <= f_fe10(sel[0], sel[1]); end
  always @(posedge clk) begin w_fe11 = f_fe11(sel[0], sel[1]); r_fe11[13:2] = f_fe11(sel[0], sel[1]); a_fe11[i] = f_fe11(sel[0], sel[1]); end
  always @(posedge clk) begin w_fb00 = f_fb00(sel[3:2]); r_fb00[13:2] <= f_fb00(sel[3:2]); a_fb00[i] = f_fb00(sel[3:2]); end
  always @(posedge clk) begin w_fb01 <= f_fb01(sel[3:2]); r_fb01[13:2] = f_fb01(sel[3:2]); a_fb01[i] <= f_fb01(sel[3:2]); end
  always @(posedge clk) begin w_fb10 <= f_fb10(sel[3:2]); r_fb10[13:2] <= f_fb10(sel[3:2]); a_fb10[i] = f_fb10(sel[3:2]); end
  always @(posedge clk) begin w_fb11 = f_fb11(sel[3:2]); r_fb11[13:2] = f_fb11(sel[3:2]); a_fb11[i] <= f_fb11(sel[3:2]); end
  always @(posedge clk) begin automatic logic [5:0] loc; loc = s8[5:3]; for (int k = 0; k < 3; k++) begin if (k == sel[3:2]) begin loc = s6; break; end loc = s4; end w_bb00 = loc; r_bb00[13:2] <= loc; a_bb00[i] <= loc; end
  always @(posedge clk) begin automatic logic [5:0] loc; loc = s6; for (int k = 0; k < 3; k++) begin if (k == sel[3:2]) begin loc = s8[5:3]; break; end loc = s6; end w_bb01 <= loc; r_bb01[13:2] = loc; a_bb01[i] = loc; end
  always @(posedge clk) begin automatic logic signed [5:0] loc; loc = u3; for (int k = 0; k < 3; k++) begin if (k == sel[3:2]) begin loc = $signed(u8[7:1]); break; end loc = s6; end w_bb10 <= loc; r_bb10[13:2] <= loc; a_bb10[i] <= loc; end
  always @(posedge clk) begin automatic logic signed [5:0] loc; loc = $signed(u8[7:1]); for (int k = 0; k < 3; k++) begin if (k == sel[3:2]) begin loc = u3; break; end loc = u8[i]; end w_bb11 = loc; r_bb11[13:2] = loc; a_bb11[i] = loc; end
  always @(posedge clk) begin w_tb00 = sel[0] ? u3 : $signed(u8[7:1]); r_tb00[13:2] <= sel[0] ? u3 : $signed(u8[7:1]); a_tb00[i] = sel[0] ? u3 : $signed(u8[7:1]); end
  always @(posedge clk) begin w_tb01 <= sel[0] ? $signed(u8[7:1]) : u3; r_tb01[13:2] = sel[0] ? $signed(u8[7:1]) : u3; a_tb01[i] <= sel[0] ? $signed(u8[7:1]) : u3; end
  always @(posedge clk) begin w_tb10 <= sel[0] ? -s4 : u8; r_tb10[13:2] <= sel[0] ? -s4 : u8; a_tb10[i] = sel[0] ? -s4 : u8; end
  always @(posedge clk) begin w_tb11 = sel[0] ? u8 : -s4; r_tb11[13:2] = sel[0] ? u8 : -s4; a_tb11[i] <= sel[0] ? u8 : -s4; end
  always @(posedge clk) begin w_tf00 = f_tf00(sel[0]); r_tf00[13:2] <= f_tf00(sel[0]); a_tf00[i] <= f_tf00(sel[0]); end
  always @(posedge clk) begin w_tf01 <= f_tf01(sel[0]); r_tf01[13:2] = f_tf01(sel[0]); a_tf01[i] = f_tf01(sel[0]); end
  always @(posedge clk) begin w_tf10 <= f_tf10(sel[0]); r_tf10[13:2] <= f_tf10(sel[0]); a_tf10[i] <= f_tf10(sel[0]); end
  always @(posedge clk) begin w_tf11 = f_tf11(sel[0]); r_tf11[13:2] = f_tf11(sel[0]); a_tf11[i] = f_tf11(sel[0]); end
  initial begin
    foreach (a_fl00[q]) a_fl00[q] = 0; foreach (a_fl01[q]) a_fl01[q] = 0; foreach (a_fl10[q]) a_fl10[q] = 0; foreach (a_fl11[q]) a_fl11[q] = 0; foreach (a_bl00[q]) a_bl00[q] = 0; foreach (a_bl01[q]) a_bl01[q] = 0; foreach (a_bl10[q]) a_bl10[q] = 0; foreach (a_bl11[q]) a_bl11[q] = 0; foreach (a_fr00[q]) a_fr00[q] = 0; foreach (a_fr01[q]) a_fr01[q] = 0; foreach (a_fr10[q]) a_fr10[q] = 0; foreach (a_fr11[q]) a_fr11[q] = 0; foreach (a_fe00[q]) a_fe00[q] = 0; foreach (a_fe01[q]) a_fe01[q] = 0; foreach (a_fe10[q]) a_fe10[q] = 0; foreach (a_fe11[q]) a_fe11[q] = 0; foreach (a_fb00[q]) a_fb00[q] = 0; foreach (a_fb01[q]) a_fb01[q] = 0; foreach (a_fb10[q]) a_fb10[q] = 0; foreach (a_fb11[q]) a_fb11[q] = 0; foreach (a_bb00[q]) a_bb00[q] = 0; foreach (a_bb01[q]) a_bb01[q] = 0; foreach (a_bb10[q]) a_bb10[q] = 0; foreach (a_bb11[q]) a_bb11[q] = 0; foreach (a_tb00[q]) a_tb00[q] = 0; foreach (a_tb01[q]) a_tb01[q] = 0; foreach (a_tb10[q]) a_tb10[q] = 0; foreach (a_tb11[q]) a_tb11[q] = 0; foreach (a_tf00[q]) a_tf00[q] = 0; foreach (a_tf01[q]) a_tf01[q] = 0; foreach (a_tf10[q]) a_tf10[q] = 0; foreach (a_tf11[q]) a_tf11[q] = 0;
    for (int k = 0; k < 12; k++) begin
      sel = (k * 7 + k / 4) % 16; i = k & 3; s4 = k * 5 + 9; u8 = k * 53 + 7; s8 = k * 91 + 3; u3 = k * 3 + 5; s6 = k * 13 + 33;
      #1 clk = 1; #2 clk = 0; #1;
      $display("T %0d fl %h %h %h %h %h %h %h %h %h %h %h %h", k, w_fl00, r_fl00, a_fl00[i], w_fl01, r_fl01, a_fl01[i], w_fl10, r_fl10, a_fl10[i], w_fl11, r_fl11, a_fl11[i]);
      $display("T %0d bl %h %h %h %h %h %h %h %h %h %h %h %h", k, w_bl00, r_bl00, a_bl00[i], w_bl01, r_bl01, a_bl01[i], w_bl10, r_bl10, a_bl10[i], w_bl11, r_bl11, a_bl11[i]);
      $display("T %0d fr %h %h %h %h %h %h %h %h %h %h %h %h", k, w_fr00, r_fr00, a_fr00[i], w_fr01, r_fr01, a_fr01[i], w_fr10, r_fr10, a_fr10[i], w_fr11, r_fr11, a_fr11[i]);
      $display("T %0d fe %h %h %h %h %h %h %h %h %h %h %h %h", k, w_fe00, r_fe00, a_fe00[i], w_fe01, r_fe01, a_fe01[i], w_fe10, r_fe10, a_fe10[i], w_fe11, r_fe11, a_fe11[i]);
      $display("T %0d fb %h %h %h %h %h %h %h %h %h %h %h %h", k, w_fb00, r_fb00, a_fb00[i], w_fb01, r_fb01, a_fb01[i], w_fb10, r_fb10, a_fb10[i], w_fb11, r_fb11, a_fb11[i]);
      $display("T %0d bb %h %h %h %h %h %h %h %h %h %h %h %h", k, w_bb00, r_bb00, a_bb00[i], w_bb01, r_bb01, a_bb01[i], w_bb10, r_bb10, a_bb10[i], w_bb11, r_bb11, a_bb11[i]);
      $display("T %0d tb %h %h %h %h %h %h %h %h %h %h %h %h", k, w_tb00, r_tb00, a_tb00[i], w_tb01, r_tb01, a_tb01[i], w_tb10, r_tb10, a_tb10[i], w_tb11, r_tb11, a_tb11[i]);
      $display("T %0d tf %h %h %h %h %h %h %h %h %h %h %h %h", k, w_tf00, r_tf00, a_tf00[i], w_tf01, r_tf01, a_tf01[i], w_tf10, r_tf10, a_tf10[i], w_tf11, r_tf11, a_tf11[i]);
    end
    $finish;
  end
endmodule
"#;
    let want = [
        "T 0 fl 0001 0004 0001 0039 00e4 0039 ffe1 3f84 ffe1 0000 0000 0000",
        "T 0 bl 0021 0084 0021 0000 0000 0000 0003 000c 0003 0005 0014 0005",
        "T 0 fr 0003 000c 0003 0005 0014 0005 0007 001c 0007 0007 001c 0007",
        "T 0 fe 0001 0004 0001 0007 001c 0007 0007 001c 0007 fff9 3fe4 fff9",
        "T 0 fb 0001 0004 0001 0039 00e4 0039 ffe1 3f84 ffe1 0000 0000 0000",
        "T 0 bb 0021 0084 0021 0000 0000 0000 0003 000c 0003 0005 0014 0005",
        "T 0 tb 0003 000c 0003 0005 0014 0005 0007 001c 0007 fff7 3fdc fff7",
        "T 0 tf 0007 001c 0007 0037 00dc 0037 0001 0004 0001 0009 0024 0009",
        "T 1 fl 003e 00f8 003e 000f 003c 000f 0003 000c 0003 ffee 3fb8 ffee",
        "T 1 bl 0003 000c 0003 002e 00b8 002e 0000 0000 0000 001e 0078 001e",
        "T 1 fr 0000 0000 0000 001e 0078 001e 0002 0008 0002 fffc 3ff0 fffc",
        "T 1 fe 0002 0008 0002 003c 00f0 003c fffe 3ff8 fffe 000f 003c 000f",
        "T 1 fb 000f 003c 000f 003e 00f8 003e ffee 3fb8 ffee 0003 000c 0003",
        "T 1 bb 002e 00b8 002e 0003 000c 0003 001e 0078 001e 0000 0000 0000",
        "T 1 tb 0000 0000 0000 001e 0078 001e fff2 3fc8 fff2 003c 00f0 003c",
        "T 1 tf 0032 00c8 0032 003c 00f0 003c 000e 0038 000e 000f 003c 000f",
        "T 2 fl 001c 0070 001c 0003 000c 0003 fffb 3fec fffb 0007 001c 0007",
        "T 2 bl 003b 00ec 003b 0007 001c 0007 fff8 3fe0 fff8 0003 000c 0003",
        "T 2 fr 0038 00e0 0038 0003 000c 0003 fff1 3fc4 fff1 fffd 3ff4 fffd",
        "T 2 fe 0031 00c4 0031 003d 00f4 003d 001c 0070 001c 0003 000c 0003",
        "T 2 fb 0001 0004 0001 0003 000c 0003 0003 000c 0003 fffb 3fec fffb",
        "T 2 bb 0003 000c 0003 003b 00ec 003b fffb 3fec fffb 0000 0000 0000",
        "T 2 tb 0038 00e0 0038 0003 000c 0003 0071 01c4 0071 fffd 3ff4 fffd",
        "T 2 tf 0031 00c4 0031 003d 00f4 003d 001c 0070 001c 0003 000c 0003",
        "T 3 fl 0038 00e0 0038 0009 0024 0009 0002 0008 0002 0008 0020 0008",
        "T 3 bl 0002 0008 0002 0008 0020 0008 0006 0018 0006 0013 004c 0013",
        "T 3 fr 0006 0018 0006 0013 004c 0013 0008 0020 0008 ffe6 3f98 ffe6",
        "T 3 fe 0008 0020 0008 0026 0098 0026 fff8 3fe0 fff8 0009 0024 0009",
        "T 3 fb 0009 0024 0009 0038 00e0 0038 0008 0020 0008 0002 0008 0002",
        "T 3 bb 0008 0020 0008 0002 0008 0002 0013 004c 0013 0006 0018 0006",
        "T 3 tb 0006 0018 0006 0053 014c 0053 fff8 3fe0 fff8 00a6 0298 00a6",
        "T 3 tf 0038 00e0 0038 0026 0098 0026 0008 0020 0008 0009 0024 0009",
        "T 4 fl 003d 00f4 003d 0016 0058 0016 0005 0014 0005 0015 0054 0015",
        "T 4 bl 0005 0014 0005 0015 0054 0015 0001 0004 0001 ffed 3fb4 ffed",
        "T 4 fr 0001 0004 0001 002d 00b4 002d 0003 000c 0003 001b 006c 001b",
        "T 4 fe 0003 000c 0003 001b 006c 001b fffd 3ff4 fffd 0016 0058 0016",
        "T 4 fb 0003 000c 0003 003d 00f4 003d fffd 3ff4 fffd 0015 0054 0015",
        "T 4 bb 003d 00f4 003d 0015 0054 0015 0015 0054 0015 0001 0004 0001",
        "T 4 tb 0001 0004 0001 006d 01b4 006d fff3 3fcc fff3 00db 036c 00db",
        "T 4 tf 0033 00cc 0033 001b 006c 001b 000d 0034 000d 0016 0058 0016",
        "T 5 fl 0004 0010 0004 0002 0008 0002 ffe2 3f88 ffe2 0001 0004 0001",
        "T 5 bl 0022 0088 0022 0001 0004 0001 0008 0020 0008 0004 0010 0004",
        "T 5 fr 0008 0020 0008 0004 0010 0004 0010 0040 0010 fffe 3ff8 fffe",
        "T 5 fe 0000 0000 0000 0000 0000 0000 0000 0000 0000 0002 0008 0002",
        "T 5 fb 0004 0010 0004 0002 0008 0002 ffe2 3f88 ffe2 0001 0004 0001",
        "T 5 bb 0022 0088 0022 0001 0004 0001 0008 0020 0008 0004 0010 0004",
        "T 5 tb 0008 0020 0008 0004 0010 0004 0010 0040 0010 fffe 3ff8 fffe",
        "T 5 tf 0010 0040 0010 003e 00f8 003e 0004 0010 0004 0002 0008 0002",
        "T 6 fl 0007 001c 0007 0011 0044 0011 0004 0010 0004 ffef 3fbc ffef",
        "T 6 bl 0004 0010 0004 002f 00bc 002f 0007 001c 0007 ffe2 3f88 ffe2",
        "T 6 fr 0007 001c 0007 0022 0088 0022 fff9 3fe4 fff9 0005 0014 0005",
        "T 6 fe 0039 00e4 0039 0005 0014 0005 0007 001c 0007 0011 0044 0011",
        "T 6 fb 0011 0044 0011 0007 001c 0007 ffef 3fbc ffef 0004 0010 0004",
        "T 6 bb 002f 00bc 002f 0004 0010 0004 ffe2 3f88 ffe2 0007 001c 0007",
        "T 6 tb 0007 001c 0007 0022 0088 0022 fff9 3fe4 fff9 0045 0114 0045",
        "T 6 tf 0039 00e4 0039 0005 0014 0005 0007 001c 0007 0011 0044 0011",
        "T 7 fl 001e 0078 001e 003c 00f0 003c fffc 3ff0 fffc 0000 0000 0000",
        "T 7 bl 003c 00f0 003c 0000 0000 0000 fffd 3ff4 fffd 0002 0008 0002",
        "T 7 fr 003d 00f4 003d 0002 0008 0002 fffa 3fe8 fffa 0004 0010 0004",
        "T 7 fe 003a 00e8 003a 0004 0010 0004 001e 0078 001e fffc 3ff0 fffc",
        "T 7 fb 001e 0078 001e 003c 00f0 003c fffc 3ff0 fffc 0000 0000 0000",
        "T 7 bb 003c 00f0 003c 0000 0000 0000 fffd 3ff4 fffd 0002 0008 0002",
        "T 7 tb 003d 00f4 003d 0002 0008 0002 007a 01e8 007a fff4 3fd0 fff4",
        "T 7 tf 003a 00e8 003a 0034 00d0 0034 001e 0078 001e 000c 0030 000c",
        "T 8 fl 000b 002c 000b 0001 0004 0001 0009 0024 0009 0003 000c 0003",
        "T 8 bl 0009 0024 0009 0003 000c 0003 0017 005c 0017 0005 0014 0005",
        "T 8 fr 0017 005c 0017 0005 0014 0005 ffef 3fbc ffef ffff 3ffc ffff",
        "T 8 fe 002f 00bc 002f 003f 00fc 003f 000b 002c 000b 0001 0004 0001",
        "T 8 fb 000b 002c 000b 0001 0004 0001 0009 0024 0009 0003 000c 0003",
        "T 8 bb 0009 0024 0009 0003 000c 0003 0017 005c 0017 0005 0014 0005",
        "T 8 tb 0057 015c 0057 0005 0014 0005 00af 02bc 00af ffff 3ffc ffff",
        "T 8 tf 002f 00bc 002f 003f 00fc 003f 000b 002c 000b 0001 0004 0001",
        "T 9 fl 0006 0018 0006 0019 0064 0019 0006 0018 0006 0016 0058 0016",
        "T 9 bl 0006 0018 0006 0016 0058 0016 0000 0000 0000 fff2 3fc8 fff2",
        "T 9 fr 0000 0000 0000 0032 00c8 0032 fffa 3fe8 fffa ffe4 3f90 ffe4",
        "T 9 fe 003a 00e8 003a 0024 0090 0024 0006 0018 0006 0019 0064 0019",
        "T 9 fb 0019 0064 0019 0006 0018 0006 0016 0058 0016 0006 0018 0006",
        "T 9 bb 0016 0058 0016 0006 0018 0006 fff2 3fc8 fff2 0000 0000 0000",
        "T 9 tb 0000 0000 0000 0072 01c8 0072 fffa 3fe8 fffa 00e4 0390 00e4",
        "T 9 tf 003a 00e8 003a 0024 0090 0024 0006 0018 0006 0019 0064 0019",
        "T 10 fl 0006 0018 0006 003b 00ec 003b ffe3 3f8c ffe3 0002 0008 0002",
        "T 10 bl 0023 008c 0023 0002 0008 0002 000c 0030 000c 0003 000c 0003",
        "T 10 fr 000c 0030 000c 0003 000c 0003 0019 0064 0019 0005 0014 0005",
        "T 10 fe 0000 0000 0000 0001 0004 0001 0001 0004 0001 fffb 3fec fffb",
        "T 10 fb 0006 0018 0006 003b 00ec 003b ffe3 3f8c ffe3 0002 0008 0002",
        "T 10 bb 0023 008c 0023 0002 0008 0002 000c 0030 000c 0003 000c 0003",
        "T 10 tb 000c 0030 000c 0003 000c 0003 0019 0064 0019 fff5 3fd4 fff5",
        "T 10 tf 0019 0064 0019 0035 00d4 0035 0006 0018 0006 000b 002c 000b",
        "T 11 fl 0000 0000 0000 0013 004c 0013 0005 0014 0005 fff0 3fc0 fff0",
        "T 11 bl 0005 0014 0005 0030 00c0 0030 0006 0018 0006 ffe7 3f9c ffe7",
        "T 11 fr 0006 0018 0006 0027 009c 0027 0000 0000 0000 000e 0038 000e",
        "T 11 fe 0000 0000 0000 000e 0038 000e 0000 0000 0000 0013 004c 0013",
        "T 11 fb 0006 0018 0006 0000 0000 0000 0000 0000 0000 fff0 3fc0 fff0",
        "T 11 bb 0000 0000 0000 0030 00c0 0030 fff0 3fc0 fff0 0001 0004 0001",
        "T 11 tb 0006 0018 0006 0027 009c 0027 0000 0000 0000 004e 0138 004e",
        "T 11 tf 0000 0000 0000 000e 0038 000e 0000 0000 0000 0013 004c 0013",
    ];
    for jit in ["0", "1"] {
        let text = run(src, ("XEZIM_JIT", jit));
        let got: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(got, want, "XEZIM_JIT={jit}:\n{text}");
    }
}
