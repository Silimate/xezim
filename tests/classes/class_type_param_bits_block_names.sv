// §8.25, §23.9, §27.6: a constant of a generate block selects bits of a vector that doesn't
// end at 0, and hides one of the compilation unit or of the module. An object with an
// argument that it sizes keeps every bit.
localparam int IN_UNIT = 9;

class holder #(type T = logic [1:0]);
  T v;
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

package pk;
  localparam logic [4:1] K = 4'b1011;
endpackage

module sub;
  localparam int IN_MODULE = 9;
  if (1) begin : g
    localparam int IN_UNIT = pk::K[2:1];
    localparam int IN_MODULE = pk::K[2:1];
    class sized #(int W = 2);
      holder #(logic [IN_UNIT + 1:0]) h0 = new;
      holder #(logic [IN_MODULE + 1:0]) h1 = new;
    endclass
    sized s = new;
    initial #1 $display("T|block %0d %0d", s.h0.keeps(5), s.h1.keeps(5));
  end
endmodule

module top;
  sub s ();
endmodule
