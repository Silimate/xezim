// The bounds of a vector argument of a class variable in a module instance: constants of
// the instance, of a generate block, a package and an instance above, with their widths and signs.
package pk; localparam logic [2:0] Q = 5; localparam int M = -2; endpackage
class C #(type T = byte);
  T x;
  function int bits(); return $bits(T); endfunction
  function string show(); x = '1; return $sformatf("%0d %0d", bits(), $countones(x)); endfunction
endclass
module child #(parameter logic [3:0] P = 9);
  import pk::*;
  localparam logic [3:0] TWO = 2;
  C #(logic [P + 4'd9:0]) carry;
  C #(logic [TWO ** 4 + 3:0]) power;
  C #(logic [Q + 3'd4:0]) imported;
  C #(logic [3:M]) negative;
  C #(.T(bit [~P + 5'd0:0])) inverted;
  C #(logic [P:0][Q - 3'd6 + 1:0]) two;
  for (genvar i = 1; i < 3; i++) begin : g
    localparam logic [1:0] L = i + 1;
    C #(logic [i:0]) of_genvar;
    C #(logic [L + 2'd2 + 5:0]) of_block;
    C #(logic [L + 2'd3:0]) wraps;
  end
  initial begin
    carry = new; power = new; imported = new; negative = new; inverted = new; two = new;
    g[1].of_genvar = new; g[1].of_block = new; g[1].wraps = new;
    g[2].of_genvar = new; g[2].of_block = new; g[2].wraps = new;
    #P $display("T|%0d: %s, %s, %s, %s, %s, %s", P, carry.show(), power.show(), imported.show(),
                negative.show(), inverted.show(), two.show());
    $display("T|%s, %s, %s", g[1].of_genvar.show(), g[1].of_block.show(), g[1].wraps.show());
    $display("T|%s, %s, %s", g[2].of_genvar.show(), g[2].of_block.show(), g[2].wraps.show());
  end
endmodule
module top;
  child c9 ();
  child #(12) c12 ();
endmodule
