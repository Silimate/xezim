//! IEEE 1800-2023 §7.2.1, §7.4.1, §11.6.1, §11.8.1: a member reached
//! through an element select (`a.R[k].d`, `u[1].n.h`, `m2[1][k].d`, a member
//! of a union element) has its declared type's width and sign, and an
//! element of a member with several packed dimensions (`a.R[1].m[k]`,
//! `a.R[1].t[1][k]`) has the width of that element. Compiled code sized such
//! a member at 0 bits and such an element at 1 bit, so an operator under a
//! comparison, a concatenation, a cast or a shift amount worked at the wrong
//! width (`(a.R[1].d ^ a.R[0].d) == '0` was 1 for 9 and 3), and a signed
//! member read as unsigned (`a.R[1].sd < 0` was 0 for -7, and so was a
//! member of a `struct packed signed` type). Verilator 5.046 prints the
//! expected lines.

use std::process::Command;

/// Run `src` (top module `top`) and return the lines that start with `T `.
fn run(tag: &str, src: &str, env: &[(&str, &str)]) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("xezim_chainwidth_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sv = dir.join("top.sv");
    std::fs::write(&sv, src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd
        .args(["--no-cache", "-s", "top"])
        .arg(&sv)
        .current_dir(&dir)
        .output()
        .expect("failed to run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}{err}");
    text.lines()
        .filter_map(|l| l.strip_prefix("T "))
        .map(str::to_string)
        .collect()
}

/// Each way methods run (by default, compiled on the first call, and
/// interpreted) prints `want`.
fn check(tag: &str, src: &str, want: &[&str]) {
    let modes: [(&str, &[(&str, &str)]); 3] = [
        ("default", &[]),
        ("t0", &[("XEZIM_METHOD_TIER", "0")]),
        ("interp", &[("XEZIM_COMPILE_METHODS", "0")]),
    ];
    for (mode, env) in modes {
        assert_eq!(
            run(&format!("{tag}_{mode}"), src, env),
            want,
            "{tag} ({mode})"
        );
    }
}

const DECL: &str = r#"  typedef struct packed {
    logic [2:1][0:3] m;
    logic [9:6] d;
    logic signed [3:0] sd;
    logic signed [1:0][3:0] sv;
    struct packed { logic [2:0] l; logic [3:0] h; } n;
  } el_t;
  typedef struct packed { el_t [1:0] R; } one_t;
  typedef struct packed { logic [2:0] z; el_t [1:0] g; } gt;
  one_t a; el_t u [2]; el_t m2 [2][2]; gt ab;
  logic [1:0] k; logic [31:0] w;
  always_comb begin
    u[1] = a.R[1]; u[0] = a.R[0]; ab = {3'd5, a.R[1], a.R[0]};
    m2[1][0] = a.R[0]; m2[1][1] = a.R[1]; m2[0][0] = a.R[1]; m2[0][1] = a.R[0];
  end
"#;

const INIT: &str = r#"  initial begin
    w = 32'h9c5a_36e1;
    for (int i = 0; i < 4; i++) begin
      k = 2'(1 + i[0]);
      a.R[0] = '0;
      a.R[0].d = 4'(3 + 5 * i[0]); a.R[0].n = 7'(77 + i * 5); a.R[0].sd = 4'(6 - 5 * i);
      a.R[1].m[1] = 4'(1 + 8 * i[0]); a.R[1].m[2] = 4'(9 - i);
      a.R[1].d = 4'(9 - 4 * i[0] + 2 * i[1]); a.R[1].sd = 4'(i * 5 - 7);
      a.R[1].sv = 8'(8'h97 - i * 37); a.R[1].n.h = 4'(9 + i); a.R[1].n.l = 3'(i + 1);
      #1 $display("T %0d DISP", i, ARGS);
    end
    $finish;
  end
endmodule
"#;

/// A module that assigns each of `rows` to its own 41-bit variable in
/// `always_comb` and prints them all after each of four updates.
fn module(rows: &[&str]) -> String {
    let names: Vec<String> = (0..rows.len()).map(|i| format!("r{i}")).collect();
    let mut s = format!("module top;\n{DECL}  logic [40:0] {};\n", names.join(", "));
    for (i, e) in rows.iter().enumerate() {
        s += &format!("  always_comb r{i} = {e};\n");
    }
    s + &INIT
        .replace("DISP", &vec!["%h"; rows.len()].join(" "))
        .replace("ARGS", &names.join(", "))
}

#[test]
fn members_through_element_selects_have_declared_widths() {
    // r0-r9: a member reached through an element select; r10-r13: an
    // element of a member with two packed dimensions.
    let src = module(&[
        "(a.R[1].d ^ a.R[0].d) == '0",
        "(a.R[k[0]].d | 1'b0) == 1'b1",
        "(u[k[0]].d + 1'b0) == 1'b1",
        "(m2[1][k[0]].d & m2[1][k[0]].d) == 1'b1",
        "(~ab.g[1].d) == 1'b0",
        "{1'b0, a.R[1].n.h << 1}",
        "8'(a.R[k[0]].d << 1)",
        "w >> (a.R[1].d >> 1)",
        "{1'b0, k[0] ? a.R[1].n : 7'd0}",
        "a.R[1].n inside {7'h1a, 7'h2b}",
        "(a.R[1].m[1] | 1'b0) == 1'b1",
        "(-a.R[k[0]].m[k]) == 1'b1",
        "{1'b0, a.R[1].m[k] >> 1}",
        "{1'b0, u[k[0]].m[2] * 2'd3}",
    ]);
    let want = [
        "0 00000000000 00000000000 00000000000 00000000000 00000000000 00000000002 00000000012 00009c5a36e 00000000019 00000000000 00000000001 00000000000 00000000000 0000000000b",
        "1 00000000000 00000000000 00000000000 00000000000 00000000000 00000000004 00000000010 00027168db8 00000000000 00000000000 00000000000 00000000000 00000000004 00000000000",
        "2 00000000000 00000000000 00000000000 00000000000 00000000000 00000000006 00000000016 00004e2d1b7 0000000003b 00000000000 00000000001 00000000000 00000000000 00000000005",
        "3 00000000000 00000000000 00000000000 00000000000 00000000000 00000000008 00000000010 000138b46dc 00000000000 00000000000 00000000000 00000000000 00000000003 00000000000",
    ];
    check("widths", &src, &want);
}

#[test]
fn members_through_element_selects_have_declared_signs() {
    // A signed member keeps its sign under `<`, `>>>`, a wider sum and a
    // sized cast; the whole signed packed array (r5) is signed and its
    // element (r6) unsigned (§7.4.1).
    let src = module(&[
        "a.R[1].sd < 0",
        "{1'b0, a.R[k[0]].sd >>> 1}",
        "(-a.R[1].sd + 8'sd0) < 0",
        "16'(a.R[1].sd + 8'sd0)",
        "(a.R[k[0]].sd - 1) < 0",
        "a.R[1].sv < 0",
        "a.R[1].sv[1] < 0",
        "{1'b0, m2[1][k[0]].sd >>> 2}",
    ]);
    let want = [
        "0 00000000001 0000000000c 00000000000 1fffffffff9 00000000001 00000000001 00000000000 0000000000e",
        "1 00000000001 00000000000 00000000000 1fffffffffe 00000000000 00000000000 00000000000 00000000000",
        "2 00000000000 00000000001 00000000001 00000000003 00000000000 00000000000 00000000000 00000000000",
        "3 00000000001 00000000003 00000000000 1fffffffff8 00000000000 00000000000 00000000000 00000000001",
    ];
    check("signs", &src, &want);
}

#[test]
fn interpreted_selects_in_clocked_blocks_have_declared_widths() {
    // In a clocked block a select that compiled code leaves to the
    // interpreter (a nested index into a member, a member of a union
    // element) sits in a compiled expression, which sizes it by its type.
    let src = r#"module top;
  typedef struct packed { logic [1:0][3:0][1:0] t; logic [3:0] d; } el_t;
  typedef struct packed { el_t [1:0] R; } one_t;
  typedef union packed { el_t e; logic [19:0] b; } un_t;
  one_t a; un_t q [2]; logic [1:0] k; logic clk = 0;
  logic [40:0] e0, e1, e2, e3, e4;
  always_comb begin q[1].e = a.R[1]; q[0].e = a.R[0]; end
  // In a clocked block, a select the compiled code leaves to the
  // interpreter is sized by its declared type in the expression around it.
  always_ff @(posedge clk) e0 <= (~a.R[1].t[1][k[0]]) == 1'b0;
  always_ff @(posedge clk) e1 <= (-a.R[k[0]].t[0][2]) == 1'b1;
  always_ff @(posedge clk) e2 <= {1'b0, a.R[1].t[k[0]][3] << 1};
  always_ff @(posedge clk) e3 <= (q[k[0]].e.d ^ 1'b1) == 1'b0;
  always_ff @(posedge clk) e4 <= 8'(q[1].e.d << 1);
  initial begin
    for (int i = 0; i < 4; i++) begin
      k = 2'(1 + i[0]);
      a = 40'(40'h6d_ff_b1_93_5a * (i + 3));
      #1 clk = 1; #1 clk = 0;
      $display("T %0d %h %h %h %h %h", i, e0, e1, e2, e3, e4);
    end
    $finish;
  end
endmodule
"#;
    check(
        "clocked",
        src,
        &[
            "0 00000000000 00000000001 00000000002 00000000001 00000000002",
            "1 00000000001 00000000000 00000000002 00000000000 00000000018",
            "2 00000000000 00000000001 00000000000 00000000000 0000000000e",
            "3 00000000001 00000000000 00000000002 00000000000 00000000004",
        ],
    );
}

#[test]
fn members_of_elements_keep_their_sign_off_zero_based_arrays() {
    // The element of a member array declared `[4:3]` is read by another
    // path than one declared `[1:0]`; a member of a signed packed structure
    // type is signed, and a packed array of that type is not (§7.4.1).
    let src = r#"module top;
  typedef struct packed signed { logic signed [5:1] h; logic [1:0] s; } in_t;
  typedef struct packed { logic signed [3:0] d; in_t [1:0] g; in_t n; logic signed [4:1] sd; } el_t;
  typedef struct packed { el_t [1:0] R; } b_t;
  typedef struct packed { el_t [4:3] R; logic [1:0] z; } c_t;
  b_t b; c_t c; logic [3:0] k;
  logic [40:0] r0, r1, r2, r3, r4, r5, r6, r7;
  // Members of an element of a member array declared [4:3]; `n` is a
  // signed packed structure; `g`, an array of one, is unsigned (r6).
  always_comb r0 = 8'(c.R[3 + k[0]].sd);
  always_comb r1 = c.R[4].sd < 0;
  always_comb r2 = {1'b0, c.R[3 + k[0]].n >>> 1};
  always_comb r3 = (c.R[4].n - 1) < 0;
  always_comb r4 = 8'(c.R[4].d << 1);
  always_comb r5 = b.R[k[0]].n < 0;
  always_comb r6 = c.R[3 + k[0]].g < 0;
  always_comb r7 = k[1] ? c.R[3 + k[0]].sd : 4'sd0;
  initial begin
    for (int i = 0; i < 4; i++) begin
      k = 4'(i);
      b = '0; c = '0;
      c.R[3].sd = 4'(6 - 5 * i); c.R[4].sd = 4'(i * 5 - 7);
      c.R[3].d = 4'(9 - 3 * i); c.R[4].d = 4'(12 - 5 * i);
      c.R[3].n = 7'(7'h65 + i * 29); c.R[4].n = 7'(7'h23 + i * 41);
      c.R[3].g = 14'(14'h2a5c + i * 977); c.R[4].g = 14'(14'h3c3a - i * 1311);
      b.R[0].n = 7'(7'h65 + i * 29); b.R[1].n = 7'(7'h23 + i * 41);
      #1 $display("T %0d %h %h %h %h %h %h %h %h", i, r0, r1, r2, r3, r4, r5, r6, r7);
    end
    $finish;
  end
endmodule
"#;
    check(
        "signs_off_zero",
        src,
        &[
            "0 00000000006 00000000001 00000000072 00000000000 1fffffffff8 00000000001 00000000000 00000000000",
            "1 1fffffffffe 00000000001 00000000066 00000000001 0000000000e 00000000001 00000000000 00000000000",
            "2 1fffffffffc 00000000000 0000000000f 00000000001 00000000004 00000000000 00000000000 1fffffffffc",
            "3 1fffffffff8 00000000001 0000000000f 00000000000 1fffffffffa 00000000000 00000000000 1fffffffff8",
        ],
    );
}

#[test]
fn selects_through_two_dimensional_arrays_place_their_members() {
    // A select of a member of an element of a two-dimensional unpacked
    // array takes its labels from the member's declared range (§7.4.1),
    // for each dimension descending or ascending, based at 0 or not. A read
    // with an index out of either dimension's range, or with an x index,
    // gives x for a 4-state element and 0 for a 2-state one (§7.4.6), also
    // where the flattened position would be a valid element (o2, o4, o9,
    // o11). Verilator prints the other rows; it reads those as 2-state.
    let src = r#"module top;
  typedef struct packed {
    logic [9:6] d;
    logic [0:3] a;
    logic signed [3:0] sd;
    logic [1:0][2:0] ma;
    struct packed { logic [2:0] l; logic [1:4] h; } n;
  } el_t;
  typedef struct packed { bit [9:6] d; bit signed [3:0] sd; bit [1:0][2:0] ma; } b_t;
  el_t md [1:0][2:1]; el_t ma [2:3][0:1]; el_t mc [3][2]; el_t mz [3:2][4:5];
  b_t q2 [1:2][3:1];
  logic [3:0] i, j, b; logic [1:0] ix;
  logic [40:0] r0, r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, r13, r14, r15, r16;
  logic [40:0] o0, o1, o2, o3, o4, o5, o6, o7, o8, o9, o10, o11, o12, o13;
  // In range: each unpacked dimension descending or ascending, based at 0
  // or not, indexed by a constant or a variable.
  always_comb r0 = (~md[i % 2][1 + j % 2].d[7 + b % 3]) == 1'b0;
  always_comb r1 = md[1][2].d[8:7];
  always_comb r2 = (ma[2 + i % 2][1].a[b % 4] + 1'b1) == '0;
  always_comb r3 = ma[3][j % 2].a[1:2];
  always_comb r4 = mc[i % 3][j % 2].ma[b % 2];
  always_comb r5 = (~mc[2][j % 2].d[6 + b % 4]) == 1'b0;
  always_comb r6 = md[i % 2][2].n.h[1 + b % 4];
  always_comb r7 = {1'b0, ma[2][j % 2].n.h[2:3] << 1};
  always_comb r8 = md[i % 2][1 + j % 2].sd < 0;
  always_comb r9 = {1'b0, ma[2 + i % 2][j % 2].sd >>> 1};
  always_comb r10 = md[i % 2][1].sd[3];
  always_comb r11 = (q2[1 + i % 2][1 + j % 3].d[6 + b % 4] ^ 1'b1) == 1'b0;
  always_comb r12 = q2[2][3].sd < 0;
  always_comb r13 = {1'b0, q2[1 + i % 2][2].ma[b % 2] >> 1};
  always_comb r14 = mz[2 + i % 2][5].d[8 - b % 3];
  always_comb r15 = (mz[3][4 + j % 2].a[b % 4] ^ 1'b1) == 1'b0;
  always_comb r16 = {1'b0, mz[2 + i % 2][4 + j % 2].sd >>> 1};
  // Out of range in either dimension (o2, o4, o9 and o11 would land on a
  // valid element if the two indices were flattened), and an x index.
  always_comb o0 = md[2][1].d[7];
  always_comb o1 = md[1][3].d[7];
  always_comb o2 = mc[0][2].d[7];
  always_comb o3 = mc[i + 3][0].d[7];
  always_comb o4 = ma[2][j + 2].a[1];
  always_comb o5 = md[ix][1].d[7];
  always_comb o6 = q2[0][1].d[7];
  always_comb o7 = q2[1][4].sd < 0;
  always_comb o8 = (~mc[0][2].d[7]) == 1'b0;
  always_comb o9 = q2[1][j * 0].d[7];
  always_comb o10 = mz[1][4].d[7];
  always_comb o11 = mz[3][6].d[7];
  always_comb o12 = q2[1][ix + 2'd1].d[7];
  always_comb o13 = ma[3][ix].a[2];
  class C;
    static function logic [40:0] f0(int k);
      return md[k % 2][1 + k % 2].d[7 + k % 3];
    endfunction
    static function logic [40:0] f1(int k);
      return {1'b0, mc[k % 3][k % 2].ma[k % 2] >> 1};
    endfunction
    static function logic [40:0] f2(int k);
      return md[k % 2][1 + k % 2].sd < 0;
    endfunction
    static function logic [40:0] f3(int k);
      return md[2 + k % 2][1].d[7];
    endfunction
  endclass
  initial begin
    for (int e = 0; e < 4; e++) begin
      md[e / 2][1 + e % 2] = 25'(25'h1a2b3c5 * (e + 3));
      ma[2 + e / 2][e % 2] = 25'(25'h0f1e2d3 * (e + 5));
      mz[2 + e / 2][4 + e % 2] = 25'(25'h1c3a5e7 * (e + 9));
      q2[1 + e / 2][1 + e % 3] = 18'(18'h2c5a7 * (e + 7));
    end
    for (int e = 0; e < 6; e++) mc[e / 2][e % 2] = 25'(25'h13579bd * (e + 2));
    q2[1][3] = 18'h3_a5c3; q2[2][2] = 18'h1_5a3c;
    for (int t = 0; t < 4; t++) begin
      i = 4'(t); j = 4'(t * 3 + 1); b = 4'(t * 5 + 2); ix = t == 3 ? 2'bx1 : 2'(t % 2);
      #1 $display("T %0d %h %h %h %h %h %h %h %h %h %h %h %h %h %h %h %h %h", t, r0, r1, r2, r3, r4,
                  r5, r6, r7, r8, r9, r10, r11, r12, r13, r14, r15, r16);
      $display("T o%0d %h %h %h %h %h %h %h %h %h %h %h %h %h %h", t, o0, o1, o2, o3, o4, o5, o6, o7,
               o8, o9, o10, o11, o12, o13);
      $display("T f%0d %h %h %h %h", t, C::f0(t), C::f1(t), C::f2(t), C::f3(t));
    end
    $finish;
  end
endmodule
"#;
    check(
        "two_dim",
        src,
        &[
            "0 00000000000 00000000003 00000000000 00000000003 00000000002 00000000000 00000000000 00000000002 00000000000 0000000000d 00000000000 00000000000 00000000001 00000000000 00000000001 00000000000 00000000001",
            "o0 0000000000X 0000000000X 0000000000X 0000000000X 0000000000X 00000000001 00000000000 00000000000 0000000000X 00000000000 0000000000X 0000000000X 00000000000 00000000001",
            "f0 00000000001 00000000003 00000000000 0000000000X",
            "1 00000000000 00000000003 00000000001 00000000003 00000000001 00000000001 00000000000 00000000002 00000000001 0000000000c 00000000001 00000000000 00000000001 00000000003 00000000000 00000000000 00000000000",
            "o1 0000000000X 0000000000X 0000000000X 0000000000X 0000000000X 00000000000 00000000000 00000000000 0000000000X 00000000000 0000000000X 0000000000X 00000000001 00000000001",
            "f1 00000000001 00000000000 00000000000 0000000000X",
            "2 00000000000 00000000003 00000000000 00000000003 00000000000 00000000001 00000000000 00000000002 00000000000 0000000000d 00000000000 00000000001 00000000001 00000000000 00000000001 00000000000 00000000001",
            "o2 0000000000X 0000000000X 0000000000X 0000000000X 0000000000X 00000000001 00000000000 00000000000 0000000000X 00000000000 0000000000X 0000000000X 00000000000 00000000001",
            "f2 00000000000 00000000002 00000000000 0000000000X",
            "3 00000000000 00000000003 00000000001 00000000003 00000000004 00000000001 00000000001 00000000002 00000000001 0000000000c 00000000001 00000000001 00000000001 00000000003 00000000000 00000000001 00000000000",
            "o3 0000000000X 0000000000X 0000000000X 0000000000X 0000000000X 0000000000X 00000000000 00000000000 0000000000X 00000000000 0000000000X 0000000000X 00000000000 0000000000X",
            "f3 00000000001 00000000001 00000000000 0000000000X",
        ],
    );
}
