//! §11.5.1, §11.6.1: a terminal of a UDP instance or a timing check that
//! selects a bit by a constant expression names the bit its index value
//! labels, the index taken at its own width and sign: a sized or unsized
//! literal of any width (`bus[64'd1]`), a parameter or localparam of the
//! instance's own scope (`bus[P]`, `bus[P - 1]`, `bus[W + 64'd1]`), on
//! descending, ascending and offset ranges, a negative label included
//! (`n[-1]` of `wire [3:-4] n`). An index that names no bit (x, or a label
//! the range lacks: `bus[33'h1_0000_0002]` or `bus[3'sb111]` of a 4-bit
//! `bus`) reads x on an input, and an output so selected drives nothing. A terminal indexed by any literal wider than 32 bits was
//! dropped, its output left undriven and its timing check skipped, and
//! one indexed by a parameter or an expression was dropped too. The values
//! are those of Icarus Verilog 13.0, except where it rejects or truncates
//! the select; the timing checks follow §31.3.

use xezim::simulate;

fn t_lines(src: &str) -> Vec<String> {
    let res = simulate(src, 1_000_000).expect("simulate failed");
    res.output
        .iter()
        .map(|o| o.message.trim().to_string())
        .filter(|l| l.starts_with("T "))
        .collect()
}

#[test]
fn literal_and_parameter_indexed_udp_terminals() {
    let got = t_lines(
        r#"
primitive inv(o, i); output o; input i; table 0 : 1; 1 : 0; endtable endprimitive
primitive dff(q, c, d); output q; reg q; input c, d; table (01) 0 : ? : 0; (01) 1 : ? : 1; (?0) ? : ? : -; ? (??) : ? : -; endtable endprimitive
module top; logic [3:0] bus = 4'b0110; logic [0:3] asc = 4'b0110; logic [7:4] off = 4'b1010; logic clk = 0; parameter P = 2; parameter [63:0] W = 64'd1; localparam longint L = 3;
  wire [15:0] a, b, c, d, e;
  inv u0(a[0], bus[1]); inv u1(a[1], bus[64'd1]); inv u2(a[2], bus[33'd2]); inv u3(a[3], bus[32'd3]); inv u4(a[4], bus[2'd2]); inv u5(a[5], bus[3'sd1]); inv u6(a[6], bus[P]); inv u7(a[7], bus[W]); inv u8(a[8], bus[L]); inv u9(a[9], bus[64'sd3]); inv u10(a[10], bus['d1]); inv u11(a[11], bus['h2]); inv u12(a[12], bus[40'h0]); inv u13(a[13], bus[P - 1]); inv u14(a[14], bus[W + 64'd1]);
  not g0(b[0], asc[64'd1]); not g1(b[1], asc[33'd0]); not g2(b[2], off[64'd5]); not g3(b[3], off[40'd7]); not g4(b[4], asc[P]); not g5(b[5], off[P + 3]); not g6(b[6], asc[1]); not g7(b[7], off[4]);
  inv v0(c[0], asc[64'd1]); inv v1(c[1], asc[33'd0]); inv v2(c[2], off[64'd5]); inv v3(c[3], off[40'd7]); inv v4(c[4], asc[P]); inv v5(c[5], off[P + 3]); inv v6(c[6], asc[1]); inv v7(c[7], off[4]);
  dff f0(d[0], clk, bus[64'd1]); dff f1(d[1], clk, off[64'd6]); dff f2(d[2], clk, asc[36'd3]); dff f3(d[3], clk, bus[0]);
  inv w0(e[64'd0], bus[0]); inv w1(e[33'd1], bus[1]); not w2(e[64'd2], bus[2]); inv w3(e[3], bus[3]);
  initial begin for (int k = 0; k < 16; k++) begin bus = k * 7; asc = k * 5; off = k * 3; #1 clk = 1; #1 clk = 0; #1 $display("T %0d %b %b %b %b %b", k, a[14:0], b[7:0], c[7:0], d[3:0], e[3:0]); end $finish; end endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T 0 111111111111111 11111111 11111111 0000 1111",
            "T 1 000001100001000 00011010 00011010 1101 1000",
            "T 2 001000000000000 11001001 11001001 0011 0001",
            "T 3 010011110101011 00100100 00100100 1100 1010",
            "T 4 011010010100011 10110110 10110110 0010 0011",
            "T 5 100101101011100 01010001 01010001 1111 1100",
            "T 6 101100001010100 10001000 10001000 0001 0101",
            "T 7 110111111111111 01101111 01101111 1110 1110",
            "T 8 111110011110111 11110101 11110101 0000 0111",
            "T 9 000000000000000 00010000 00010000 1101 0000",
            "T 10 001001100001000 11000011 11000011 0011 1001",
            "T 11 010010010100011 00101110 00101110 1100 0010",
            "T 12 011011110101011 10111100 10111100 0010 1011",
            "T 13 100100001010100 01011011 01011011 1111 0100",
            "T 14 101101101011100 10000010 10000010 0001 1101",
            "T 15 110110011110111 01100101 01100101 1110 0110",
        ]
    );
}

#[test]
fn udp_terminals_in_parameterized_and_generated_scopes() {
    let got = t_lines(
        r#"
primitive inv(o, i); output o; input i; table 0 : 1; 1 : 0; endtable endprimitive
primitive buf2(o, a, b); output o; input a, b; table 0 0 : 0; 1 1 : 1; 0 1 : 0; 1 0 : 1; x ? : x; endtable endprimitive
primitive dff(q, c, d); output q; reg q; input c, d; table (01) 0 : ? : 0; (01) 1 : ? : 1; (?0) ? : ? : -; ? (??) : ? : -; endtable endprimitive
module sub #(parameter P = 1, parameter [63:0] W = 64'd2, parameter logic signed [3:0] S = -1) (input logic [3:0] bus, input logic [0:3] asc, input logic clk, output wire [7:0] o);
  localparam L = P + 1;
  inv a0(o[0], bus[P]); inv a1(o[1], asc[P]); inv a2(o[2], bus[L]); inv a3(o[3], bus[W - P]);
  inv a4(o[64'd4], bus[S + 4'sd3]); dff a5(o[5], clk, bus[P + 64'd0]);
  inv #3 a6(o[6], asc[L]); inv a7(o[7], bus[3 - P]);
endmodule
module top; logic [3:0] bus = 0; logic [0:3] asc = 0; logic [7:4] off = 0; logic clk = 0; parameter P = 2;
  wire [7:0] o1, o2; wire [15:0] x; wire [3:0] g; wire [3:0] e = 4'bzzzz;
  sub #(.P(1)) c1(bus, asc, clk, o1);
  sub #(.P(2), .W(64'd3), .S(-4'sd2)) c2(bus, asc, clk, o2);
  for (genvar k = 0; k < 4; k++) begin : gl inv u(g[k], bus[3 - k]); end
  // a select that names no bit reads x
  buf2 n0(x[0], bus[4], 1'b0); buf2 n1(x[1], bus[3'sb111], 1'b1); buf2 n2(x[2], bus[33'h1_0000_0002], 1'b0);
  buf2 n3(x[3], bus[64'sd5], 1'b1); buf2 n4(x[4], bus[P - 3], 1'b0); buf2 n5(x[5], bus[1'bx], 1'b1);
  buf2 n6(x[6], off[3], 1'b0); buf2 n7(x[7], asc[64'sd4], 1'b1); buf2 n8(x[8], off[64'd8], 1'b0);
  // and in range
  buf2 n9(x[9], bus[2'sb01], 1'b0); buf2 n10(x[10], off[64'd7], 1'b0); buf2 n11(x[11], asc[33'd3], 1'b0);
  buf2 n12(x[12], bus[64'hffff_ffff_ffff_fffd + 64'd4], 1'b0); buf2 n13(x[13], bus[40'd3 - 40'd2], 1'b0);
  inv w1(e[64'd1], bus[1]); inv w2(e[33'd2], bus[2]);
  initial begin
    for (int k = 0; k < 8; k++) begin
      bus = k * 7 + 1; asc = k * 5 + 2; off = k * 3 + 1; #1 clk = 1; #1 clk = 0; #4;
      $display("T %0d %b %b %b %b %b", k, o1, o2, g, x[13:0], e);
    end
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T 0 10011111 11011101 0111 00000xxxxxxxxx z11z",
            "T 1 10011101 10011001 1110 00100xxxxxxxxx z11z",
            "T 2 01100000 01100010 0000 11001xxxxxxxxx z00z",
            "T 3 01100010 00100110 1001 11111xxxxxxxxx z00z",
            "T 4 00001001 11111000 0100 00010xxxxxxxxx z01z",
            "T 5 00001011 10111100 1101 00100xxxxxxxxx z01z",
            "T 6 11110110 01000011 0010 11001xxxxxxxxx z10z",
            "T 7 11110100 00000111 1011 11101xxxxxxxxx z10z",
        ]
    );
}

#[test]
fn udp_terminals_that_name_no_bit() {
    let got = t_lines(
        r#"
primitive inv(o, i); output o; input i; table 0 : 1; 1 : 0; endtable endprimitive
primitive buf2(o, a, b); output o; input a, b; table 0 0 : 0; 1 1 : 1; 0 1 : 0; 1 0 : 1; x ? : x; endtable endprimitive
module top; logic [3:0] bus = 0; wire [3:0] e; wire [1:0] x; parameter P = 4;
  assign e = 4'bzzzz;
  inv w0(e[4], bus[0]); inv w1(e[33'h1_0000_0002], bus[1]); inv w2(e[3'sb111], bus[2]); inv w3(e[P - 1], bus[3]);
  buf2 n0(x[0], bus[72'h1_0000_0000_0000_0001], 1'b0); buf2 n1(x[1], bus[P], 1'b1);
  initial begin bus = 4'b0110; #1 $display("T %b %b", e, x); bus = 4'b1001; #1 $display("T %b %b", e, x); $finish; end
endmodule
"#,
    );
    assert_eq!(got, ["T 1zzz xx", "T 0zzz xx"]);
}

#[test]
fn timing_check_terminals_indexed_by_literals_and_parameters() {
    let src = r#"
`timescale 1ns/1ps
module chk #(parameter P = 1) (input wire ck, input wire [3:0] d);
  reg n1 = 0, n2 = 0, n3 = 0, n4 = 0, n5 = 0; int c1 = 0, c2 = 0, c3 = 0, c4 = 0, c5 = 0;
  specify
    $setup(d[64'd1], posedge ck, 2, n1);
    $hold(posedge ck, d[P], 2, n2);
    $width(posedge d[P + 64'd1], 3, 0, n3);
    $setup(d[33'h1_0000_0002], posedge ck, 2, n4);
    $setup(d[3'sb111], posedge ck, 2, n5);
  endspecify
  always @(n1) c1++; always @(n2) c2++; always @(n3) c3++; always @(n4) c4++; always @(n5) c5++;
endmodule
module top;
  reg ck = 0; reg [3:0] d = 0;
  chk #(.P(1)) u1(ck, d);
  chk #(.P(0)) u0(ck, d);
  initial begin
    #9 d = 4'b1111; #1 ck = 1; #1 d = 4'b1101; #4 ck = 0; #10 d = 4'b0000;
    $display("T violating u1 %0d %0d %0d %0d %0d u0 %0d %0d %0d %0d %0d", u1.c1, u1.c2, u1.c3, u1.c4, u1.c5, u0.c1, u0.c2, u0.c3, u0.c4, u0.c5);
    #5 d = 4'b1111; #10 ck = 1; #10 d = 4'b0000; #5 ck = 0; #5;
    $display("T clean u1 %0d %0d %0d %0d %0d u0 %0d %0d %0d %0d %0d", u1.c1, u1.c2, u1.c3, u1.c4, u1.c5, u0.c1, u0.c2, u0.c3, u0.c4, u0.c5);
    $finish;
  end
endmodule
"#;
    let res = simulate(src, 1_000_000).expect("simulate failed");
    let lines: Vec<String> = res
        .output
        .iter()
        .map(|o| o.message.trim().to_string())
        .collect();
    let t: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("T "))
        .collect();
    assert_eq!(
        t,
        [
            "T violating u1 1 1 0 0 0 u0 1 0 1 0 0",
            "T clean u1 1 1 0 0 0 u0 1 0 1 0 0",
        ]
    );
    let errors: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("** Error:"))
        .map(|l| l.split(" violation in ").next().unwrap())
        .collect();
    assert_eq!(
        errors,
        [
            "** Error: $setup( d[64'd1]:9 ns, posedge ck:10 ns, 2 ns )",
            "** Error: $setup( d[64'd1]:9 ns, posedge ck:10 ns, 2 ns )",
            "** Error: $hold( posedge ck:10 ns, d[P]:11 ns, 2 ns )",
            "** Error: $width( posedge d[P + 64'd1]:9 ns, negedge d[P + 64'd1]:11 ns, 3 ns )",
        ]
    );
}

/// The fused gates read the same literal indices: a wide literal names its
/// bit, and one that names no bit reads x.
#[test]
fn gate_operands_indexed_by_wide_literals() {
    let got = t_lines(
        r#"
module top; logic [3:0] bus = 0; logic [0:3] asc = 0; wire [7:0] o; wire [3:0] g;
  assign o[0] = bus[64'd1] & bus[40'd2]; assign o[1] = ~bus[33'h1_0000_0002]; assign o[2] = bus[3'sb111] | 1'b0;
  assign o[3] = asc[64'd0] ^ bus[64'sd3]; assign o[4] = bus[65'd2]; assign o[5] = ~asc[36'd3];
  assign o[6] = bus[2'sb10]; assign o[7] = bus[1'sb1] | bus[1'b1];
  and a0(g[0], bus[64'd3], bus[64'd2]); not a1(g[1], bus[33'h1_0000_0002]); buf a2(g[2], asc[40'd1]); or a3(g[3], bus[3'sb111], bus[0]);
  initial for (int k = 0; k < 6; k++) begin bus = k * 5 + 3; asc = k * 3 + 1; #1 $display("T %0d %b %b", k, o, g); end
endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T 0 1x000xx0 10x0",
            "T 1 xx101xx0 x1x0",
            "T 2 xx011xx0 11x1",
            "T 3 1x101xx0 x0x0",
            "T 4 1x011xx1 11x0",
            "T 5 xx111xx0 x0x1",
        ]
    );
}

/// A terminal's index names a negative label when the range has one
/// (`n[-1]` and `n[S]`, `S = -1`, of `wire [3:-4] n`; `m[-4]` of
/// `[-1:-4] m`; `n[g - 4]` in a generate loop), and reads x only when the
/// range lacks it (`v[4]`, `v[P + 9]`). A negative index read x and an
/// output so selected drove nothing.
#[test]
fn udp_terminals_indexed_by_negative_labels() {
    let got = t_lines(
        r#"
primitive buf_u(output o, input a); table 0 : 0; 1 : 1; endtable endprimitive
primitive and_u(output o, input a, input b); table 0 ? : 0; ? 0 : 0; 1 1 : 1; endtable endprimitive
module sub #(parameter int P = 2, parameter logic signed [2:0] S = -1)(input wire [3:0] v, input wire [3:-4] n, input wire [-1:-4] m, input wire [0:7] a, output wire [16:0] o); localparam L = P + 1; localparam C = 2;
  buf_u u0(o[0], v[P]); buf_u u1(o[1], n[-1]); buf_u u2(o[2], n[S]); buf_u u3(o[3], m[-4]); buf_u u4(o[4], a[L]); buf_u u5(o[5], v[C]); buf_u u6(o[6], v[1]); buf_u u7(o[7], n[P - 4]);
  and_u u8(o[24 - P * 8], v[3], n[3]); buf_u u9(o[9], v[4]); buf_u ua(o[10], v[P + 9]); buf_u ub(o[11], a['h7]); buf_u uc(o[12], v[L]); buf_u ud(o[13], n[-32'sd2]); buf_u ue(o[14], v[2]); buf_u uf(o[15], v[~32'hfffffffe]);
endmodule
module top; logic [3:0] v; logic [3:-4] n; logic [-1:-4] m; logic [0:7] a; wire [16:0] o, p; wire [15:0] q; genvar g; sub s(v, n, m, a, o); sub #(1, -2) t(v, n, m, a, p); for (g = 0; g < 4; g++) begin : gb buf_u u(q[g * 2], v[3 - g]); buf_u w(q[g * 2 + 1], n[g - 4]); buf_u x(q[8 + g], n[-g]); end
  initial begin for (int i = 0; i < 24; i++) begin v = i * 7; n = i * 37; m = i * 5; a = i * 29; #1 $display("T %0d %b %b %b", i, o, p, q[11:0]); end $finish; end endmodule
"#,
    );
    assert_eq!(
        got,
        [
            "T 0 z00000xx000000000 000000xxz00000000 000000000000",
            "T 1 z11101xx011111001 011111xxz01101101 010001110110",
            "T 2 z11010xx001110111 011010xxz11110011 101010011101",
            "T 3 z01101xx010111111 001111xxz10101110 111011101110",
            "T 4 z01110xx110110001 101110xxz00110100 010100100101",
            "T 5 z10001xx001011110 010001xxz01001011 001111010010",
            "T 6 z10110xx111000110 110100xxz11010111 111110111001",
            "T 7 z00001xx000001000 000001xxz10001000 100001001010",
            "T 8 z00010xx000000110 000000xxz00010010 001010000001",
            "T 9 z11111xx011101111 011111xxz01101111 011011110111",
            "T 10 z11000xx001100001 011010xxz11110001 100100011100",
            "T 11 z01111xx110111001 101111xxz10111100 110101101111",
            "T 12 z01100xx010110111 001110xxz00100110 011110100100",
            "T 13 z10011xx101011000 110001xxz01011001 000001010011",
            "T 14 z10100xx011010000 010100xxz11000101 110000111000",
            "T 15 z00011xx000011110 000001xxz10011010 101011001011",
            "T 16 z00000xx000010000 000000xxz00000000 000100000000",
            "T 17 z11101xx011101001 011111xxz01111101 010101110110",
            "T 18 z11010xx101100111 111010xxz11100011 101110011101",
            "T 19 z01101xx010101111 001111xxz10111110 111111101110",
            "T 20 z01110xx110100001 101110xxz00100100 010000100101",
            "T 21 z10001xx001001110 010001xxz01011011 001011010010",
            "T 22 z10110xx011010110 010100xxz11010111 111010111001",
            "T 23 z00001xx000011000 000001xxz10001000 100101001010",
        ]
    );
}

/// A timing check on a negative label is built (`d[S]`, `S = -1`, and
/// `d[P - 6]` of `wire [3:-4] d`); one on a label the range lacks
/// (`d[S - 4]`) is not.
#[test]
fn timing_check_terminals_indexed_by_negative_labels() {
    let res = simulate(
        r#"
`timescale 1ns/1ps
module chk #(parameter P = 2, parameter logic signed [2:0] S = -1) (input wire ck, input wire [3:-4] d);
  reg n1 = 0, n2 = 0, n3 = 0; int c1 = 0, c2 = 0, c3 = 0;
  specify
    $setup(d[S], posedge ck, 2, n1);
    $hold(posedge ck, d[P - 6], 2, n2);
    $setup(d[S - 4], posedge ck, 2, n3);
  endspecify
  always @(n1) c1++; always @(n2) c2++; always @(n3) c3++;
endmodule
module top; reg ck = 0; reg [3:-4] d = 0;
  chk #(2, -1) u1(ck, d);
  chk #(3, -2) u2(ck, d);
  initial begin
    #9 d = 8'b1111_1100; #1 ck = 1; #1 d = 8'b1111_1111; #4 ck = 0; #10;
    $display("T violating %0d %0d %0d %0d %0d %0d", u1.c1, u1.c2, u1.c3, u2.c1, u2.c2, u2.c3);
    #5 d = 8'b0000_0000; #10 ck = 1; #10 d = 8'b1111_1111; #5 ck = 0; #5;
    $display("T clean %0d %0d %0d %0d %0d %0d", u1.c1, u1.c2, u1.c3, u2.c1, u2.c2, u2.c3);
    $finish;
  end
endmodule
"#,
        1_000_000,
    )
    .expect("simulate failed");
    let lines: Vec<String> = res
        .output
        .iter()
        .map(|o| o.message.trim().to_string())
        .collect();
    let t: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("T "))
        .collect();
    assert_eq!(
        t,
        ["T violating 1 1 0 1 1 0", "T clean 1 1 0 1 1 0"]
    );
    let errors: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("** Error:"))
        .map(|l| l.split(" violation in ").next().unwrap())
        .collect();
    assert_eq!(
        errors,
        [
            "** Error: $setup( d[S]:9 ns, posedge ck:10 ns, 2 ns )",
            "** Error: $setup( d[S]:9 ns, posedge ck:10 ns, 2 ns )",
            "** Error: $hold( posedge ck:10 ns, d[P - 6]:11 ns, 2 ns )",
            "** Error: $hold( posedge ck:10 ns, d[P - 6]:11 ns, 2 ns )",
        ]
    );
}
