// Bounds of unsigned constants that go below zero.
package q; parameter bit [2:0] K = 0; localparam int unsigned U = 0; endpackage
class C #(type T = logic [7:0]);
  T v;
  function int bits(); return $bits(T); endfunction
  function int ones(); v = '1; return $countones(v); endfunction
  function string show(); return $sformatf("%0d %0d", bits(), ones()); endfunction
endclass
class by_base extends C #(logic [q::K-1:0]); endclass
class by_param #(int unsigned Z = 0) extends C #(logic [Z-1:0]); endclass
class by_default #(type T = logic [q::K-2:0]);
  T v;
  function string show(); v = '1; return $sformatf("%0d %0d", $bits(T), $countones(v)); endfunction
endclass
class holder;
  C #(logic [q::K-1:0]) a = new; C #(logic [q::U-3:0]) b = new; C #(logic [7:q::K-1]) c = new;
  function string show(); return {a.show(), ", ", b.show(), ", ", c.show()}; endfunction
endclass
module sub #(parameter int unsigned W = 0, parameter bit [3:0] M = 0);
  typedef C #(logic [W-1:0]) t;
  C #(logic [W-1:0]) a = new; C #(logic [M-2:0]) b = new; t c = new; C #(logic [W-1:0]) d [2];
  class inner extends C #(logic [M-1:0]); endclass
  inner e = new;
  for (genvar i = 0; i < 2; i++) begin : g
    C #(logic [i-1:0]) x = new;
    initial #(W + i + 2) $display("T|loop %0d %s", W, x.show());
  end
  initial begin
    d[1] = new;
    #(W + 1) $display("T|sub %0d: %s, %s, %s, %s, %s", W, a.show(), b.show(), c.show(), d[1].show(), e.show());
  end
endmodule
module top;
  sub u0 (); sub #(10, 5) u1 ();
  C #(logic [q::K-1:0]) a = new; C #(logic [q::K-2:0]) b = new; by_base c = new; by_param d = new; by_param #(5) e = new; by_default f = new; holder h = new;
  initial begin
    $display("T|top %s, %s, %s, %s, %s, %s", a.show(), b.show(), c.show(), d.show(), e.show(), f.show());
    $display("T|property %s", h.show());
  end
endmodule
