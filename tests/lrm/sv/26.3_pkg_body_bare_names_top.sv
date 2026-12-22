// §26.3: inside a package subroutine a bare name names the package's own
// declaration, ahead of a same-named one of the calling module, even when
// the subroutine runs inlined in the module's continuous assignments,
// always_comb and clocked blocks. The module declares its own helper, h, g
// and K and reaches the package code through an explicit import (f, fv), a
// wildcard import (g1, gg) and a qualified call (pb::g). Its own function
// `own` still calls the module's helper and reads the module's K. fv reads
// pa's variable `pv`, which the module writes as `pa::pv`; the module
// declares no `pv` of its own, since importing fv would make the two one
// variable. Expected lines are Verilator 5.046's.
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
module top;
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
  initial #20 $finish;
endmodule
