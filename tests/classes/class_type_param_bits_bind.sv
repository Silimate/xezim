// §8.25, §11.5.1, §23.11: a `bind` gives a parameter a select from a vector that doesn't end
// at 0, read in the scope of its target, and a class of the bound module sizes an argument
// by the parameter. An object keeps every bit.
class holder #(type T = logic [2:0]);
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

module in_unit #(parameter int N = 5);
  class sized #(int W = 3);
    holder #(logic [N + W:0]) h = new;
  endclass
  sized s = new;
  initial #1 $display("T|unit %0d", s.h.keeps(7));
endmodule

module in_module #(parameter int N = 5);
  class sized #(int W = 3);
    holder #(logic [N + W:0]) h = new;
  endclass
  sized s = new;
  initial #2 $display("T|module %0d", s.h.keeps(7));
endmodule

module in_block #(parameter int N = 5);
  class sized #(int W = 3);
    holder #(logic [N + W:0]) h = new;
  endclass
  sized s = new;
  initial #3 $display("T|block %0d", s.h.keeps(7));
endmodule

// The directive's constant has the value of the target, not of the module around it.
module leaf;
  localparam int BITS = pk::K[2:1];
endmodule

module sub;
  localparam logic [4:1] K = 4'b1011;
  leaf l ();
  bind leaf in_module #(.N(BITS)) b1 ();
  if (1) begin : g
    bind leaf in_block #(BITS) b2 ();
  end
endmodule

bind sub in_unit #(.N(K[2:1])) b0 ();

module top;
  localparam int BITS = 9;
  sub s ();
endmodule
