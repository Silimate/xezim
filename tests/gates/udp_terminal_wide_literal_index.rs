//! §11.5.1, §11.6.1: a terminal of a UDP instance or a timing check that
//! selects a bit by a literal index names the bit the literal's value
//! labels, whatever the literal's size (`bus[64'd1]`, `off[40'd5]`), on
//! descending, ascending and offset ranges. A terminal indexed by a literal
//! wider than 32 bits was dropped: the instance's output stayed undriven
//! and the timing check was skipped. A literal that names no bit
//! (`d[33'h1_0000_0002]` of a 4-bit `d`, `d[3'sb111]`) still leaves its
//! check unbuilt. A signed literal names its negative label when the range
//! has one (`n[4'sb1111]` of `logic [3:-4] n` is `n[-1]`). The UDP values
//! are those of Icarus Verilog 13.0; the timing checks follow §31.3.

use xezim::simulate;

fn lines(src: &str) -> Vec<String> {
    let res = simulate(src, 1_000_000).expect("simulate failed");
    res.output
        .iter()
        .map(|o| o.message.trim().to_string())
        .collect()
}

#[test]
fn udp_terminals_indexed_by_wide_literals() {
    let got: Vec<String> = lines(
        r#"
primitive inv(o, i); output o; input i; table 0 : 1; 1 : 0; endtable endprimitive
primitive buf2(o, a, b); output o; input a, b; table 0 0 : 0; 1 1 : 1; 0 1 : 0; 1 0 : 1; x ? : x; endtable endprimitive
primitive dff(q, c, d); output q; reg q; input c, d; table (01) 0 : ? : 0; (01) 1 : ? : 1; (?0) ? : ? : -; ? (??) : ? : -; endtable endprimitive
module top; logic clk = 0; logic [3:0] bus; logic [0:3] asc; logic [5:2] off; wire [7:0] x; wire [3:0] e = 4'bzzzz;
  buf2 n0(x[0], bus[64'd1], 1'b0); buf2 n1(x[1], asc[33'd2], 1'b1); buf2 n2(x[2], bus[64'sd3], 1'b0); buf2 n3(x[3], off[40'd5], 1'b1);
  dff q0(x[4], clk, bus[64'd2]); inv #2 i0(x[5], asc[48'd0]); dff q1(x[6], clk, off[36'd2]); inv i1(x[7], bus[2'sb01]);
  inv w1(e[64'd1], bus[64'd0]); inv w2(e[33'd2], asc[40'd3]);
  initial begin for (int k = 0; k < 8; k++) begin bus = k * 5 + 3; asc = k * 3 + 1; off = k * 7; #3 clk = 1; #3 clk = 0; #3 $display("T %0d %b %b", k, x, e); end $finish; end
endmodule
"#,
    )
    .into_iter()
    .filter(|l| l.starts_with("T "))
    .collect();
    assert_eq!(
        got,
        [
            "T 0 00100001 z00z",
            "T 1 11100100 z11z",
            "T 2 10111110 z00z",
            "T 3 01000011 z11z",
            "T 4 00011001 z00z",
            "T 5 11110100 z11z",
            "T 6 10101010 z00z",
            "T 7 01110011 z11z",
        ]
    );
}

#[test]
fn timing_check_terminals_indexed_by_wide_literals() {
    let got: Vec<String> = lines(
        r#"
`timescale 1ns/1ps
module top; logic ck = 0; logic [3:0] d = 0; logic [0:3] a = 0; int c1 = 0, c2 = 0, c3 = 0, c4 = 0, c5 = 0, c6 = 0; reg n1, n2, n3, n4, n5, n6;
  always @(n1) c1++; always @(n2) c2++; always @(n3) c3++; always @(n4) c4++; always @(n5) c5++; always @(n6) c6++;
  specify
    $setup(d[64'd1], posedge ck, 2, n1);
    $hold(posedge ck, a[40'd2], 2, n2);
    $width(posedge d[64'sd3], 3, 0, n3);
    $setup(d[33'h1_0000_0002], posedge ck, 2, n4);
    $setup(d[3'sb111], posedge ck, 2, n5);
    $setup(d[36'd0], posedge ck, 2, n6);
  endspecify
  initial begin
    #9 d = 4'b1011; a = 4'b0010; #1 ck = 1; #1 a = 4'b0000; d = 4'b0011; #4 ck = 0; #10 d = 4'b0000;
    $display("T violating %0d %0d %0d %0d %0d %0d", c1, c2, c3, c4, c5, c6);
    #5 d = 4'b1111; a = 4'b1111; #10 ck = 1; #10 d = 4'b0000; a = 4'b0000; #5 ck = 0; #5;
    $display("T clean %0d %0d %0d %0d %0d %0d", c1, c2, c3, c4, c5, c6);
    $finish;
  end
endmodule
"#,
    )
    .into_iter()
    .filter(|l| l.starts_with("T "))
    .collect();
    assert_eq!(got, ["T violating 1 1 1 0 0 1", "T clean 1 1 1 0 0 1"]);
}

/// A signed literal index names the negative label of its value when the
/// range has one: `n[4'sb1111]` is `n[-1]` of `logic [3:-4] n`, and
/// `n[64'shffff_ffff_ffff_fffc]` is `n[-4]`. The literal was read as an
/// unsigned value past the range, and the instance or check was dropped.
#[test]
fn udp_terminals_indexed_by_negative_signed_literals() {
    let got: Vec<String> = lines(
        r#"
primitive buf_u(output o, input a); table 0 : 0; 1 : 1; endtable endprimitive
module top; logic [3:-4] n; logic [-1:-4] m; logic [0:-3] a; wire [3:0] o; wire [3:-4] q = 8'bzzzzzzzz;
  buf_u u0(o[0], n[4'sb1111]); buf_u u1(o[1], n[64'shffff_ffff_ffff_fffc]); buf_u u2(o[2], m[3'sb100]); buf_u u3(o[3], a[40'shff_ffff_fffe]);
  buf_u w0(q[2'sb11], n[3]); buf_u w1(q[64'shffff_ffff_ffff_fffd], n[2]);
  initial begin for (int k = 0; k < 8; k++) begin n = k * 37; m = k * 5; a = k * 3; #1 $display("T %0d %b %b", k, o, q); end $finish; end
endmodule
"#,
    )
    .into_iter()
    .filter(|l| l.starts_with("T "))
    .collect();
    assert_eq!(
        got,
        [
            "T 0 0000 zzzz0z0z",
            "T 1 1110 zzzz0z0z",
            "T 2 1001 zzzz0z1z",
            "T 3 0111 zzzz0z1z",
            "T 4 0000 zzzz1z0z",
            "T 5 1111 zzzz1z0z",
            "T 6 1001 zzzz1z1z",
            "T 7 0110 zzzz0z0z",
        ]
    );
}

#[test]
fn timing_check_terminals_indexed_by_negative_signed_literals() {
    let got: Vec<String> = lines(
        r#"
`timescale 1ns/1ps
module top; logic ck = 0; logic [3:-4] d = 0; int c1 = 0, c2 = 0, c3 = 0; reg n1, n2, n3;
  always @(n1) c1++; always @(n2) c2++; always @(n3) c3++;
  specify
    $setup(d[4'sb1111], posedge ck, 2, n1);
    $hold(posedge ck, d[64'shffff_ffff_ffff_fffc], 2, n2);
    $setup(d[4'sb1011], posedge ck, 2, n3);
  endspecify
  initial begin
    #9 d = 8'b1111_1110; #1 ck = 1; #1 d = 8'b1111_1111; #4 ck = 0; #10;
    $display("T violating %0d %0d %0d", c1, c2, c3);
    #5 d = 8'b0000_0000; #10 ck = 1; #10 d = 8'b1111_1111; #5 ck = 0; #5;
    $display("T clean %0d %0d %0d", c1, c2, c3);
    $finish;
  end
endmodule
"#,
    )
    .into_iter()
    .filter(|l| l.starts_with("T ") || l.starts_with("** Error:"))
    .map(|l| l.split(" violation in ").next().unwrap().to_string())
    .collect();
    assert_eq!(
        got,
        [
            "** Error: $setup( d[4'sb1111]:9 ns, posedge ck:10 ns, 2 ns )",
            "** Error: $hold( posedge ck:10 ns, d[64'shffff_ffff_ffff_fffc]:11 ns, 2 ns )",
            "T violating 1 1 0",
            "T clean 1 1 0",
        ]
    );
}
