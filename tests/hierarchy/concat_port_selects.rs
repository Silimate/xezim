//! §11.4.12, §11.5.1, §23.3.3: a constant select of a concatenation reads
//! the bits of the operands it names. Inlining turns a child's `i[5]`, of
//! an input wired to `{a, b, c, d, e}`, into `{a, b, c, d, e}[5]`, and a
//! continuous assignment of that select now reads `b[1]` alone. Each select
//! below, through a port or written in place, is compared with the same
//! select of a vector that holds the concatenation's value: port ranges that
//! ascend, start above 0, or are narrower or wider than the connection; a
//! 2-state port; one bit, several operands and bits of one, `+:` and `-:`;
//! nested concatenations and replications; literal, parameter, element and
//! member operands; signed operands inside signed expressions (§11.8.1);
//! x, z, out-of-range and non-constant indices; names that a child also
//! declares. Selects whose operands or index call a function keep their
//! calls.

use xezim::simulate;

#[test]
fn concat_selects_read_the_bits_they_name() {
    let src = r#"
module c_desc(input [7:0] i, output [7:0] o, output o5, output [2:0] o64, output [3:0] up, output [3:0] dn);
  assign o = {i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7]};
  assign o5 = i[5];
  assign o64 = i[6:4];
  assign up = i[2 +: 4];
  assign dn = i[7 -: 4];
endmodule
module c_asc(input [0:7] i, output [7:0] o, output o5, output [2:0] o46, output [3:0] up, output [3:0] dn);
  assign o = {i[0], i[1], i[2], i[3], i[4], i[5], i[6], i[7]};
  assign o5 = i[5];
  assign o46 = i[4:6];
  assign up = i[2 +: 4];
  assign dn = i[7 -: 4];
endmodule
module c_off(input [8:1] i, output o5, output [2:0] o75, output [3:0] up, output [3:0] dn);
  assign o5 = i[5];
  assign o75 = i[7:5];
  assign up = i[2 +: 4];
  assign dn = i[8 -: 4];
endmodule
module c_trunc(input [5:0] i, output o5, output [2:0] o42);
  assign o5 = i[5];
  assign o42 = i[4:2];
endmodule
module c_pad(input [9:0] i, output o9, output [2:0] o97);
  assign o9 = i[9];
  assign o97 = i[9:7];
endmodule
module c_two(input bit [3:0] i, output [3:0] o, output o2);
  assign o = i;
  assign o2 = i[2];
endmodule
module c_sign(input [4:0] i, output signed [7:0] y1, output signed [7:0] y2, output signed [7:0] y3);
  assign y1 = i[4] + 8'sd0;
  assign y2 = i[3:0] + 8'sd0;
  assign y3 = i[4] * -8'sd1;
endmodule
module leaf(input i_clk, output o);
  assign o = i_clk;
endmodule
module mid(input [3:0] ph, output [3:0] o);
  for (genvar j = 0; j < 4; j++) begin : g
    leaf l (.i_clk(ph[j]), .o(o[j]));
  end
endmodule
module top;
  parameter logic [3:0] P = 4'b1x01;
  typedef struct packed { logic [2:0] f; logic g; } st_t;
  logic a; logic [2:0] b; logic c; logic [1:0] d; logic e;
  logic [7:4] u; logic [0:3] asc; logic [11:4] off; logic [1:0] sel;
  logic signed s; logic signed [3:0] sv; int ia [2]; logic [3:0] mem [0:3]; st_t st;
  logic [7:0] v; logic [0:7] va; logic [8:1] vo; logic [5:0] vt; logic [9:0] vp; bit [3:0] vb;
  wire [7:0] o1, o2; wire q1, q2, q3, q4, q5, q6; wire [2:0] r1, r2, r3, r4, r5;
  wire [3:0] u1, u2, u3, d1, d2, d3, o6, mo; wire signed [7:0] s1, s2, s3;
  c_desc m1 (.i({a, b, c, d, e}), .o(o1), .o5(q1), .o64(r1), .up(u1), .dn(d1));
  c_asc m2 (.i({a, b, c, d, e}), .o(o2), .o5(q2), .o46(r2), .up(u2), .dn(d2));
  c_off m3 (.i({a, b, c, d, e}), .o5(q3), .o75(r3), .up(u3), .dn(d3));
  c_trunc m4 (.i({a, b, c, d, e}), .o5(q4), .o42(r4));
  c_pad m5 (.i({a, b, c, d, e}), .o9(q5), .o97(r5));
  c_two m6 (.i({b, c}), .o(o6), .o2(q6));
  c_sign m7 (.i({s, sv}), .y1(s1), .y2(s2), .y3(s3));
  mid m8 (.ph({d, c, e}), .o(mo));
  wire y0 = {a, b, c, d, e}[5];
  wire [2:0] y1 = {a, b, c, d, e}[6:4];
  wire [3:0] y2 = {a, b, c, d, e}[2 +: 4];
  wire [3:0] y3 = {a, b, c, d, e}[7 -: 4];
  wire [5:0] y4 = {a, {b, c}, {2{d}}, e}[8:3];
  wire [2:0] y5 = {3{a, e}}[4:2];
  wire [1:0] y6 = {u, asc}[5:4];
  wire [1:0] y7 = {u, asc}[2:1];
  wire [4:0] y8 = {off[9:6], u[6 -: 3], asc[1:2]}[7:3];
  wire [2:0] y9 = {4'b1x10, a, 3'b0z1}[5:3];
  wire [3:0] y10 = {a, P, b}[6:3];
  wire [2:0] y11 = {P, a}[3:1];
  wire [3:0] y12 = {mem[1], mem[2]}[7:4];
  wire [1:0] y13 = {mem[1], mem[2]}[5:4];
  wire [2:0] y14 = {st.f, st.g, a}[4:2];
  wire [3:0] y15 = {st, a}[4:1];
  wire signed [39:0] y16 = {s, ia[1]}[31:0] + 40'sd0;
  wire signed [7:0] y17 = {s, sv}[4] + 8'sd0;
  wire signed [7:0] y18 = {s, sv}[3:0] + 8'sd0;
  wire y19 = {a, e}[1'bx];
  wire y20 = {a, e}[5];
  wire [1:0] y21 = {a, e}[2:1];
  wire y22 = {a, e}[sel];
  wire [1:0] y23 = {a, b, c, d, e}[sel +: 2];
  wire [1:0] y24 = {a, b}[3'b1z0 -: 2];
  int bad = 0, n = 0;
  task automatic check(string what, logic [63:0] got, logic [63:0] want);
    n++;
    if (got !== want) begin
      bad++;
      $display("bad %s: %b, want %b", what, got, want);
    end
  endtask
  initial begin
    for (int k = 0; k < 96; k++) begin
      {a, b, c, d, e} = k * 37;
      if (k % 7 == 3) b[1] = 1'bx;
      if (k % 11 == 5) e = 1'bz;
      {u, asc, off, sel} = k * 12345;
      {s, sv} = k * 7; ia[1] = -k * 1000; mem[1] = k; mem[2] = ~k; st = k * 3;
      v = {a, b, c, d, e}; va = v; vo = v; vt = v; vp = v; vb = {b, c};
      #1;
      check("desc", {o1, q1, r1, u1, d1}, {v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[5], v[6:4], v[5:2], v[7:4]});
      check("asc", {o2, q2, r2, u2, d2}, {va[0], va[1], va[2], va[3], va[4], va[5], va[6], va[7], va[5], va[4:6], va[2:5], va[4:7]});
      check("offset", {q3, r3, u3, d3}, {vo[5], vo[7:5], vo[5:2], vo[8:5]});
      check("truncated", {q4, r4}, {vt[5], vt[4:2]});
      check("padded", {q5, r5}, {vp[9], vp[9:7]});
      check("two-state", {o6, q6}, {vb, vb[2]});
      check("signed", {s1, s2, s3}, {{7'd0, s}, {4'd0, sv}, {s ? 8'hff : 8'h00}});
      check("generate", mo, {d, c, e});
      check("bit", y0, v[5]);
      check("several", {y1, y2, y3}, {v[6:4], v[5:2], v[7:4]});
      check("nested", {y4, y5}, {{b, c, d}, {e, a, e}});
      check("vectors", {y6, y7, y8}, {u[5:4], asc[1:2], {off[8:6], u[6:5]}});
      check("literal", y9, {2'b10, a});
      check("parameter", {y10, y11}, {P, P[2:0]});
      check("elements", {y12, y13}, {mem[1], mem[1][1:0]});
      check("members", {y14, y15}, {st.f, st});
      check("signed int", y16, {8'd0, ia[1]});
      check("signed part", {y17, y18}, {{7'd0, s}, {4'd0, sv}});
      check("x index", {y19, y20, y21}, {1'bx, 1'bx, 1'bx, a});
      check("index", {y22, y23}, {sel == 2'd1 ? a : sel == 2'd0 ? e : 1'bx, v[sel +: 2]});
      check("z index", y24, 2'bxx);
    end
    $display("checked %0d, bad %0d", n, bad);
  end
endmodule
"#;
    let sim = simulate(src, 10_000).expect("simulate failed");
    let msgs: Vec<String> = sim.output.iter().map(|o| o.message.clone()).collect();
    assert!(
        msgs.iter().any(|m| m == "checked 2016, bad 0"),
        "a select read other bits: {msgs:#?}"
    );
}

#[test]
fn concat_selects_keep_their_calls() {
    let src = r#"

module calls;
  logic a, b, c;
  int fc = 0, rc = 0, gc = 0, hc = 0;
  function automatic logic [1:0] f(logic x);
    fc++;
    return {x, ~x};
  endfunction
  function automatic logic [1:0] r(logic x);
    rc++;
    return {x, ~x};
  endfunction
  function automatic int g(logic x);
    gc++;
    return x;
  endfunction
  function automatic int h(logic x);
    hc++;
    return x;
  endfunction
  // A select whose operand or index calls a function keeps the call: each
  // runs as often as the same call outside a select.
  wire y0 = {f(a), b}[0];
  wire [2:0] y1 = {r(a), b};
  wire y2 = {a, b, c}[g(c)];
  wire [31:0] y3 = h(c) + {a, b, c};
  initial begin
    for (int k = 0; k < 8; k++) begin
      {a, b, c} = k;
      #1;
      if (y0 !== b || y2 !== (c ? b : c)) $display("bad calls %0d: %b %b", k, y0, y2);
    end
    $display("calls %0d %0d", fc == rc, gc == hc);
  end
endmodule
"#;
    let sim = simulate(src, 1_000).expect("simulate failed");
    let msgs: Vec<String> = sim.output.iter().map(|o| o.message.clone()).collect();
    assert!(
        msgs.iter().any(|m| m == "calls 1 1") && !msgs.iter().any(|m| m.starts_with("bad")),
        "a call was dropped or a select read other bits: {msgs:#?}"
    );
}

#[test]
fn concat_selects_read_the_signals_their_scope_names() {
    let src = r#"
module kid1(output [1:0] y, output [1:0] z);
  // Locals named like the parent's nets, of other widths: the child's
  // `a` and `b`, not the parent's, are read.
  wire [5:0] a = 6'b101100;
  wire [2:0] b = 3'b011;
  assign y = {a, b}[4:3];
  assign z = {b, a}[7:6];
endmodule
module kid2(input [8:0] i, output [2:0] y);
  // The port carries the parent's `a` and `b`, which these shadow.
  wire [7:0] a = 8'hff;
  wire b = 1'b0;
  assign y = i[5:3];
endmodule
module kid3(input [8:0] i, output w);
  assign w = i[7];
endmodule
module top;
  logic [3:0] a;
  logic [4:0] b;
  logic [8:0] v;
  wire [1:0] y1, z1;
  wire [2:0] y2, t;
  wire w3;
  kid1 u1(.y(y1), .z(z1));
  kid2 u2(.i({a, b}), .y(y2));
  kid3 u3(.i({a, b}), .w(w3));
  assign t = {a, b}[5:3];
  int bad = 0;
  initial begin
    for (int k = 0; k < 512; k += 37) begin
      {a, b} = 9'(k);
      v = {a, b};
      #1 if (y1 !== 2'b00 || z1 !== 2'b11 || y2 !== v[5:3] || w3 !== v[7] || t !== v[5:3])
        bad++;
    end
    $display("scoped bad %0d", bad);
  end
endmodule
"#;
    let sim = simulate(src, 1_000).expect("simulate failed");
    let msgs: Vec<String> = sim.output.iter().map(|o| o.message.clone()).collect();
    assert!(
        msgs.iter().any(|m| m == "scoped bad 0"),
        "a select read a signal of another scope: {msgs:#?}"
    );
}
