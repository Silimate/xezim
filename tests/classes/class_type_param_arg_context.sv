// §10.8, §11.6.1: an argument with a call is evaluated in the type of its parameter, in class
// code too: `n4(W) + 4'd12` is 16 for an `int`. A range by another parameter cuts at that. An
// assignment pattern within a type argument keeps its type (§10.9).
package pk;
  function automatic logic [3:0] n4(int x); return x; endfunction
  class c_int #(type T = logic, int N = 1); static int count = 0; logic [$bits(T)-1:0] p; function new(); count++; endfunction function string w(); return $sformatf("%0d,%0d,%0d", $bits(p), N, count); endfunction endclass
  class c_long #(type T = logic, longint N = 1); static int count = 0; logic [$bits(T)-1:0] p; function new(); count++; endfunction function string w(); return $sformatf("%0d,%0d,%0d", $bits(p), N, count); endfunction endclass
  class c_bits #(type T = logic, bit [2:0] N = 1); static int count = 0; logic [$bits(T)-1:0] p; function new(); count++; endfunction function string w(); return $sformatf("%0d,%0d,%0d", $bits(p), N, count); endfunction endclass
  class c_range #(type T = logic, int M = 4, logic [M-1:0] N = 1); logic [$bits(T)-1:0] p; function string w(); return $sformatf("%0d,%0d,%0d", $bits(p), N, $bits(N)); endfunction endclass
  typedef struct packed { logic [3:0] a; logic [3:0] b; } pair_t;
  class c_pair #(type T = logic, parameter pair_t P = '{a: 1, b: 2}); function string w(); return $sformatf("%0d.%0d", P.a, P.b); endfunction endclass
  class holds #(type T = c_pair #(logic)); T t = new; endclass
  class user #(int W = 4);
    holds #(c_pair #(logic, '{a: 5, b: 6})) h = new;
    c_int #(logic [6:0], n4(W) + 4'd12) a; c_long #(logic [6:0], n4(W) << 2) b; c_bits #(logic [6:0], n4(W) + 4'd12) c; c_range #(logic [6:0], W, {W{1'b1}}) d;
    function new(); a = new; b = new; c = new; d = new; endfunction
    function string local_ones();
      c_int #(logic [6:0], n4(W) + 4'd12) a = new; c_long #(logic [6:0], n4(W) << 2) b = new; c_bits #(logic [6:0], n4(W) + 4'd12) c = new; c_range #(logic [6:0], W, {W{1'b1}}) d = new;
      return {a.w(), " ", b.w(), " ", c.w(), " ", d.w()};
    endfunction
    function string w(); return {a.w(), " ", b.w(), " ", c.w(), " ", d.w()}; endfunction
  endclass
endpackage
module top;
  import pk::*;
  localparam int K = 6;
  user #(4) u4; user #(13) u13; c_int #(logic [6:0], n4(K) + 4'd12) m; c_bits #(logic [6:0], n4(K) + 4'd12) n;
  initial begin
    u4 = new; u13 = new; m = new; n = new;
    $display("T|4: local %s", u4.local_ones()); $display("T|4: %s", u4.w());
    $display("T|13: local %s", u13.local_ones()); $display("T|13: %s", u13.w());
    $display("T|module: %s %s pattern %s", m.w(), n.w(), u4.h.t.w());
  end
endmodule
