// §26.3, §26.6: as 26.3_pkg_body_bare_names_top.sv, in instances of a module
// below the top. `dute` reaches pb::g1 only through pc, which imports and
// exports it; its body's `helper` is still pb's. Its expected lines
// are Verilator 5.046's.
package pa;
  parameter logic [7:0] K = 8'h30;
  logic [7:0] pv = 8'h05;
  function automatic logic [7:0] helper(logic [7:0] a);
    return a + 8'd1;
  endfunction
  function automatic logic [7:0] f(logic [7:0] a);
    return helper(a) ^ K;
  endfunction
  function automatic logic [7:0] fv(logic [7:0] a);
    return a + pv;
  endfunction
endpackage
package pb;
  function automatic logic [7:0] helper(logic [7:0] a);
    return a + 8'd3;
  endfunction
  function automatic logic [7:0] h(logic [7:0] a);
    return helper(a) << 1;
  endfunction
  function automatic logic [7:0] g(logic [7:0] a);
    return h(a) + 8'd7;
  endfunction
  function automatic logic [7:0] gg(logic [7:0] a);
    return g(a) ^ 8'h55;
  endfunction
  function automatic logic [7:0] g1(logic [7:0] a);
    return helper(a);
  endfunction
endpackage
package pc;
  import pb::g1;
  export pb::g1;
endpackage
module dut;
  import pa::f;
  import pa::fv;
  import pb::*;
  parameter logic [7:0] K = 8'h0c;
  function automatic logic [7:0] helper(logic [7:0] a);
    return a - 8'd1;
  endfunction
  function automatic logic [7:0] h(logic [7:0] a);
    return a ^ 8'hff;
  endfunction
  function automatic logic [7:0] g(logic [7:0] a);
    return h(a) + 8'd2;
  endfunction
  function automatic logic [7:0] own(logic [7:0] a);
    return helper(a) + K;
  endfunction
  logic clk = 0;
  logic [7:0] x = 8'h05;
  logic [7:0] a1, a2, a3, a4, a5, a6, a7;
  logic [7:0] b1, b2, b3, b4, b5, b6, b7;
  logic [7:0] c1, c2, c3, c4, c5, c6, c7;
  assign a1 = g1(x);
  assign a2 = gg(x);
  assign a3 = pb::g(x);
  assign a4 = f(x);
  assign a5 = fv(x);
  assign a6 = own(x);
  assign a7 = g(x) ^ helper(x);
  always_comb begin
    b1 = g1(x);
    b2 = gg(x);
    b3 = pb::g(x);
    b4 = f(x);
    b5 = fv(x);
    b6 = own(x);
    b7 = g(x) ^ helper(x);
  end
  always @(posedge clk) begin
    c1 <= g1(x);
    c2 <= gg(x);
    c3 <= pb::g(x);
    c4 <= f(x);
    c5 <= fv(x);
    c6 <= own(x);
    c7 <= g(x) ^ helper(x);
  end
  initial begin
    for (int k = 0; k < 4; k++) begin
      x = 8'h11 * k + 8'h05;
      if (k == 2) pa::pv = 8'h09;
      #1 clk = 1;
      #1 clk = 0;
      #1 $display("T|%0d %h | %h %h %h %h %h %h %h | %h %h %h %h %h %h %h | %h %h %h %h %h %h %h", k, x,
                  a1, a2, a3, a4, a5, a6, a7, b1, b2, b3, b4, b5, b6, b7,
                  c1, c2, c3, c4, c5, c6, c7);
    end
  end
endmodule
module dute;
  import pc::*;
  function automatic logic [7:0] helper(logic [7:0] a);
    return a - 8'd1;
  endfunction
  logic clk = 0;
  logic [7:0] x = 8'h05;
  logic [7:0] e1, e2, e3;
  assign e1 = g1(x);
  always_comb e2 = g1(x);
  always @(posedge clk) e3 <= g1(x);
  initial begin
    for (int k = 0; k < 3; k++) begin
      x = 8'h11 * k + 8'h05;
      #1 clk = 1;
      #1 clk = 0;
      #1 $display("T|e%0d %h | %h %h %h", k, x, e1, e2, e3);
    end
  end
endmodule
module top;
  dut u_a();
  dute u_e();
  initial #20 $finish;
endmodule
