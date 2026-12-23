//! §11.6.1, §7.4.1, §10.6.2: the context width of a part-select of a member
//! below an array element (`v.m[1].nx[0+:1]`, `v[1].nx[1:0]` on
//! `logic [1:0][1:0] nx`) is the number of bits it selects, not the number of
//! its labels. The right-hand side of a force or an assignment to it was
//! evaluated at the label count, so a carry into its top bit was lost (`a + b`
//! of two 1-bit values forced 00, not 10). In a concatenation the member took
//! too few bits, so the bits of its neighbours moved, and so did a refresh of
//! the force. Each force is checked when it starts, after its right-hand side
//! changes, and after its release. The values match Verilator 5.046, except
//! for selects that run outside the member's range, which Verilator writes
//! outside the member: those follow §11.5.1.

use std::process::Command;

fn run(src: &str) -> Vec<String> {
    // Unique per call: these tests run as parallel threads of ONE process.
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_select_width_of_element_member_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tb.sv");
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args([
            "--simulate",
            "-s",
            "top",
            path.to_str().unwrap(),
            "--no-cache",
        ])
        .output()
        .expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .filter(|l| l.starts_with("T|"))
        .map(str::to_owned)
        .collect()
}

/// `v.m[1].nx[0+:1]`: one element of `logic [1:0][1:0] nx`, two bits. `v0`
/// takes the select alone, `v1` the select and the 3-bit net `z` in a
/// concatenation, where `+ 1` carries out of `z` into the select.
#[test]
fn an_indexed_up_select_of_a_member_of_an_element() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  in_t v0; assign v0 = d;
  in_t v1; assign v1 = d;
  wire [2:0] z; assign z = 3'd5;
  logic [0:0] a = '1; logic b = 1;
  initial begin
    #1 force v0.m[1].nx[0+:1] = a + b; force {v1.m[1].nx[0+:1], z} = {a, 3'b111} + 1'b1;
    #1 $display("T|1 %h %h", v0, {v1, z});
    a = '0; #1 $display("T|2 %h %h", v0, {v1, z});
    a = '1; #1 $display("T|3 %h %h", v0, {v1, z});
    release v0.m[1].nx[0+:1]; release {v1.m[1].nx[0+:1], z}; #1 $display("T|4 %h %h", v0, {v1, z});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 1234 091a0",
            "T|2 1134 089a0",
            "T|3 1234 091a0",
            "T|4 1234 091a5"
        ]
    );
}

/// `v.m[1].nx[1-:1]`: the other element, two bits. `v0` takes the select alone,
/// `v1` the select and the 3-bit net `z` in a concatenation, where `+ 1`
/// carries out of `z` into the select.
#[test]
fn an_indexed_down_select_of_a_member_of_an_element() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  in_t v0; assign v0 = d;
  in_t v1; assign v1 = d;
  wire [2:0] z; assign z = 3'd5;
  logic [0:0] a = '1; logic b = 1;
  initial begin
    #1 force v0.m[1].nx[1-:1] = a + b; force {v1.m[1].nx[1-:1], z} = {a, 3'b111} + 1'b1;
    #1 $display("T|1 %h %h", v0, {v1, z});
    a = '0; #1 $display("T|2 %h %h", v0, {v1, z});
    a = '1; #1 $display("T|3 %h %h", v0, {v1, z});
    release v0.m[1].nx[1-:1]; release {v1.m[1].nx[1-:1], z}; #1 $display("T|4 %h %h", v0, {v1, z});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 1a34 0d1a0",
            "T|2 1634 0b1a0",
            "T|3 1a34 0d1a0",
            "T|4 1234 091a5"
        ]
    );
}

/// `v.m[1].nx[1:0]`: both elements, four bits, so `a + b` of a 3-bit `a` is
/// 4'b1000. `v0` takes the select alone, `v1` the select and the 3-bit net `z`
/// in a concatenation, where `+ 1` carries out of `z` into the select.
#[test]
fn a_constant_range_of_a_member_of_an_element() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  in_t v0; assign v0 = d;
  in_t v1; assign v1 = d;
  wire [2:0] z; assign z = 3'd5;
  logic [2:0] a = '1; logic b = 1;
  initial begin
    #1 force v0.m[1].nx[1:0] = a + b; force {v1.m[1].nx[1:0], z} = {a, 3'b111} + 1'b1;
    #1 $display("T|1 %h %h", v0, {v1, z});
    a = '0; #1 $display("T|2 %h %h", v0, {v1, z});
    a = '1; #1 $display("T|3 %h %h", v0, {v1, z});
    release v0.m[1].nx[1:0]; release {v1.m[1].nx[1:0], z}; #1 $display("T|4 %h %h", v0, {v1, z});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 1834 0c1a0",
            "T|2 1134 089a0",
            "T|3 1834 0c1a0",
            "T|4 1234 091a5"
        ]
    );
}

/// `v[1].nx[0+:1]` on `f_t [1:0] v`, a packed array of structures. `v0` takes
/// the select alone, `v1` the select and the 3-bit net `z` in a concatenation,
/// where `+ 1` carries out of `z` into the select.
#[test]
fn a_select_of_a_member_of_a_packed_struct_array_element() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  f_t [1:0] v0; assign v0 = d;
  f_t [1:0] v1; assign v1 = d;
  wire [2:0] z; assign z = 3'd5;
  logic [0:0] a = '1; logic b = 1;
  initial begin
    #1 force v0[1].nx[0+:1] = a + b; force {v1[1].nx[0+:1], z} = {a, 3'b111} + 1'b1;
    #1 $display("T|1 %h %h", v0, {v1, z});
    a = '0; #1 $display("T|2 %h %h", v0, {v1, z});
    a = '1; #1 $display("T|3 %h %h", v0, {v1, z});
    release v0[1].nx[0+:1]; release {v1[1].nx[0+:1], z}; #1 $display("T|4 %h %h", v0, {v1, z});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 1234 091a0",
            "T|2 1134 089a0",
            "T|3 1234 091a0",
            "T|4 1234 091a5"
        ]
    );
}

/// `v[1].nx[0+:1]` on `f_t v [2]`, an unpacked array of structures, each
/// element driven by its own continuous assignment. `v0` takes the select
/// alone, `v1` the select and the 3-bit net `z` in a concatenation, where `+ 1`
/// carries out of `z` into the select.
#[test]
fn a_select_of_a_member_of_an_unpacked_struct_array_element() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  f_t v0 [2]; assign v0[1] = d[15:8]; assign v0[0] = d[7:0];
  f_t v1 [2]; assign v1[1] = d[15:8]; assign v1[0] = d[7:0];
  wire [2:0] z; assign z = 3'd5;
  logic [0:0] a = '1; logic b = 1;
  initial begin
    #1 force v0[1].nx[0+:1] = a + b; force {v1[1].nx[0+:1], z} = {a, 3'b111} + 1'b1;
    #1 $display("T|1 %h %h", {v0[1], v0[0]}, {{v1[1], v1[0]}, z});
    a = '0; #1 $display("T|2 %h %h", {v0[1], v0[0]}, {{v1[1], v1[0]}, z});
    a = '1; #1 $display("T|3 %h %h", {v0[1], v0[0]}, {{v1[1], v1[0]}, z});
    release v0[1].nx[0+:1]; release {v1[1].nx[0+:1], z}; #1 $display("T|4 %h %h", {v0[1], v0[0]}, {{v1[1], v1[0]}, z});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 1234 091a0",
            "T|2 1134 089a0",
            "T|3 1234 091a0",
            "T|4 1234 091a5"
        ]
    );
}

/// A blocking assignment to each of the five selects, alone (`p_*`) and in a
/// concatenation (`c_*`, with `y_*`), takes its right-hand side at the same
/// width as the force.
#[test]
fn blocking_assignments_to_the_selects_keep_the_carry() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [15:0] d = 16'h1234;
  logic [0:0] a1 = '1; logic [2:0] a3 = '1; logic b = 1;
  in_t p_m1p; in_t c_m1p; logic [2:0] y_m1p;
  in_t p_m1d; in_t c_m1d; logic [2:0] y_m1d;
  in_t p_m1c; in_t c_m1c; logic [2:0] y_m1c;
  f_t [1:0] p_pas; f_t [1:0] c_pas; logic [2:0] y_pas;
  f_t p_uas [2]; f_t c_uas [2]; logic [2:0] y_uas;
  initial begin
    p_m1p = d; c_m1p = d; y_m1p = 3'd5;
    p_m1d = d; c_m1d = d; y_m1d = 3'd5;
    p_m1c = d; c_m1c = d; y_m1c = 3'd5;
    p_pas = d; c_pas = d; y_pas = 3'd5;
    {p_uas[1], p_uas[0]} = d; {c_uas[1], c_uas[0]} = d; y_uas = 3'd5;
    #1 p_m1p.m[1].nx[0+:1] = a1 + b; {c_m1p.m[1].nx[0+:1], y_m1p} = {a1, 3'b111} + 1'b1;
    p_m1d.m[1].nx[1-:1] = a1 + b; {c_m1d.m[1].nx[1-:1], y_m1d} = {a1, 3'b111} + 1'b1;
    p_m1c.m[1].nx[1:0] = a3 + b; {c_m1c.m[1].nx[1:0], y_m1c} = {a3, 3'b111} + 1'b1;
    p_pas[1].nx[0+:1] = a1 + b; {c_pas[1].nx[0+:1], y_pas} = {a1, 3'b111} + 1'b1;
    p_uas[1].nx[0+:1] = a1 + b; {c_uas[1].nx[0+:1], y_uas} = {a1, 3'b111} + 1'b1;
    #1 $display("T|a %h %h %h %h %h", p_m1p, p_m1d, p_m1c, p_pas, {p_uas[1], p_uas[0]});
    $display("T|c %h %h %h %h %h", {c_m1p, y_m1p}, {c_m1d, y_m1d}, {c_m1c, y_m1c}, {c_pas, y_pas}, {{c_uas[1], c_uas[0]}, y_uas});
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|a 1234 1a34 1834 1234 1234",
            "T|c 091a0 0d1a0 0c1a0 091a0 091a0"
        ]
    );
}

/// A continuous assignment to each select of a net, alone and in a
/// concatenation, takes its right-hand side at the same width; the other bits
/// of each member have drivers of their own.
#[test]
fn continuous_assignments_to_the_selects_keep_the_carry() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  logic [0:0] a1 = '1; logic [2:0] a3 = '1; logic b = 1;
  wire in_t w1, w2, w3, c1, c3; wire f_t [1:0] w4, c4; wire [2:0] y1, y3, y4;
  assign w1.m[1].nx[0+:1] = a1 + b; assign w1.m[1].nx[1+:1] = 2'b01;
  assign w2.m[1].nx[1-:1] = a1 + b; assign w2.m[1].nx[0-:1] = 2'b01;
  assign w3.m[1].nx[1:0] = a3 + b;
  assign w4[1].nx[0+:1] = a1 + b; assign w4[1].nx[1+:1] = 2'b01;
  assign {c1.m[1].nx[0+:1], y1} = {a1, 3'b111} + 1'b1; assign c1.m[1].nx[1+:1] = 2'b01;
  assign {c3.m[1].nx[1:0], y3} = {a3, 3'b111} + 1'b1;
  assign {c4[1].nx[0+:1], y4} = {a1, 3'b111} + 1'b1; assign c4[1].nx[1+:1] = 2'b01;
  initial begin
    #1 $display("T|a %h %h %h %h", w1.m[1].nx, w2.m[1].nx, w3.m[1].nx, w4[1].nx);
    $display("T|c %h %h %h %h %h %h", c1.m[1].nx, y1, c3.m[1].nx, y3, c4[1].nx, y4);
    a1 = '0; a3 = '0; #1 $display("T|a %h %h %h %h", w1.m[1].nx, w2.m[1].nx, w3.m[1].nx, w4[1].nx);
    $display("T|c %h %h %h %h %h %h", c1.m[1].nx, y1, c3.m[1].nx, y3, c4[1].nx, y4);
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|a 6 9 8 6",
            "T|c 6 0 8 0 6 0",
            "T|a 5 5 1 5",
            "T|c 5 0 1 0 5 0"
        ]
    );
}

/// An index between the member and the part-select (`v.a[1].tw[1][0+:1]` on
/// `logic [2:0][1:0][1:0] tw`): each element of `tw[1]` is two bits.
/// Assignments, then forces of a net that are refreshed and released.
#[test]
fn a_select_after_an_index_of_the_member() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [2:0][1:0][1:0] tw; } t_t;
typedef struct packed { t_t [1:0] a; } ta_t;
module top;
  ta_t v0, v1; ta_t w0, w1; assign w0 = '0; assign w1 = '0;
  logic [2:0] z; wire [2:0] zw; assign zw = 3'd5;
  logic [0:0] a = '1; logic one = 1;
  initial begin
    v0 = '0; v1 = '0; z = 3'd5;
    #1 v0.a[1].tw[1][0+:1] = a + one; {v1.a[1].tw[1][1-:1], z} = {a, 3'b111} + one;
    force w0.a[1].tw[1][0+:1] = a + one; force {w1.a[1].tw[2][1:0], zw} = {a, 2'b11, 3'b111} + one;
    #1 $display("T|1 %h %h %h %h %h", v0, {v1, z}, w0, w1, zw);
    a = '0; #1 $display("T|2 %h %h %h", w0, w1, zw);
    release w0.a[1].tw[1][0+:1]; release {w1.a[1].tw[2][1:0], zw}; #1 $display("T|3 %h %h %h", w0, w1, zw);
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T|1 00200000 004000000 00200000 08000000 0",
            "T|2 00100000 04000000 0",
            "T|3 00000000 00000000 5"
        ]
    );
}

/// A select partly outside the member's range (§11.5.1): `nx[0-:2]` is four
/// bits wide, but only `nx[0]` is written, with the top two bits of the value;
/// of `nx[1+:2]` only `nx[1]` is written, with the bottom two. The context is
/// the select's full width, so in a concatenation `y` takes its own bits.
#[test]
fn a_select_partly_outside_the_member_keeps_its_full_width() {
    let got = run(
        r#"typedef struct packed { logic [3:0] we; logic [1:0][1:0] nx; } f_t;
typedef struct packed { f_t [1:0] m; } in_t;
module top;
  in_t v0, v1, v2, v3; in_t w; assign w = '0;
  logic [2:0] y1, z1, y3, z3; logic [2:0] a = '1; logic one = 1;
  initial begin
    v0 = '0; v1 = '0; v2 = '0; v3 = '0; {y1, z1, y3, z3} = '0;
    #1 v0.m[1].nx[0-:2] = a + one;
    {y1, v1.m[1].nx[0-:2], z1} = {3'b001, 1'b0, a, 3'b111} + one;
    v2.m[1].nx[1+:2] = {1'b0, a} + 4'b0011;
    {y3, v3.m[1].nx[1+:2], z3} = {3'b001, 4'b0101, 3'b111} + one;
    force w.m[1].nx[0-:2] = a + one;
    #1 $display("T|1 %h %h %h %h %h %h %h %h", v0, y1, v1, z1, v2, y3, v3, z3);
    $display("T|2 %h", w);
    release w.m[1].nx[0-:2]; #1 $display("T|3 %h", w);
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        ["T|1 0200 1 0200 0 0800 1 0800 0", "T|2 0200", "T|3 0000"]
    );
}
