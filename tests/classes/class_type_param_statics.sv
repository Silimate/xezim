// §8.9, §8.25: objects with equal arguments share the statics of their class, those with other
// arguments don't: with a default or a written string, a default `int` and other defaults.
package pk;
  function automatic int f(int x); return x + 1; endfunction
  function automatic string g(int x); return x > 5 ? "big" : "small"; endfunction
  class c_text #(type T = logic [2:0], int N = 1, string S = "m");
    static int count = 0; logic [$bits(T)-1:0] p;
    function new(); count++; endfunction
    function int seen(); return count; endfunction
    static function int made(); return count; endfunction
  endclass
  class c_int #(type T = logic [2:0], int N = 1, int S = 7);
    static int count = 0; logic [$bits(T)-1:0] p;
    function new(); count++; endfunction
    function int seen(); return count; endfunction
    static function int made(); return count; endfunction
  endclass
  class c_joined #(type T = logic [2:0], int N = 1, string S = {"a", "b"});
    static int count = 0; T p;
    function new(); count++; endfunction
    function int seen(); return count; endfunction
    static function int made(); return count; endfunction
  endclass
  class c_wide #(type T = logic [2:0], int N = 1, logic [99:0] S = 100'hF_0000_0000_1234_5678_9ABC_DEF0);
    static int count = 0; T p;
    function new(); count++; endfunction
    function int seen(); return count; endfunction
    static function int made(); return count; endfunction
  endclass
  class texts #(int W = 4);
    c_text #(logic [8:0], W + 2) a; c_text #(logic [8:0], f(W)) b; c_text #(logic [W:0], {1'b1, 2'(W)}) c;
    c_text #(logic [8:0], W + 2, "k") d; c_text #(logic [8:0], f(W), g(W)) e;
    function new(); a = new; b = new; c = new; d = new; e = new; endfunction
    function void show(string at);
      c_text #(logic [8:0], f(W)) l; l = new;
      $display("T|text %s: %0d %0d %0d %0d %0d local %0d static %0d %0d", at, a.seen(), b.seen(), c.seen(), d.seen(), e.seen(), l.seen(), a.made(), c_text #(logic [8:0], W + 2)::count);
    endfunction
  endclass
  class ints #(int W = 4);
    c_int #(logic [8:0], W + 2) a; c_int #(logic [8:0], f(W)) b; c_int #(logic [W:0], {1'b1, 2'(W)}) c;
    c_int #(logic [8:0], W + 2, 8) d; c_int #(logic [8:0], f(W), f(W)) e;
    function new(); a = new; b = new; c = new; d = new; e = new; endfunction
    function void show(string at);
      c_int #(logic [8:0], f(W)) l; l = new;
      $display("T|int %s: %0d %0d %0d %0d %0d local %0d static %0d %0d", at, a.seen(), b.seen(), c.seen(), d.seen(), e.seen(), l.seen(), a.made(), c_int #(logic [8:0], W + 2)::count);
    endfunction
  endclass
  class others #(int W = 4);
    c_joined #(logic [8:0], W + 2) a; c_joined #(logic [8:0], f(W)) b; c_joined #(logic [W:0], {1'b1, 2'(W)}) c;
    c_wide #(logic [8:0], W + 2) d; c_wide #(logic [8:0], f(W)) e; c_wide #(logic [W:0], {1'b1, 2'(W)}) g;
    function new(); a = new; b = new; c = new; d = new; e = new; g = new; endfunction
    function void show(string at);
      c_joined #(logic [8:0], f(W)) l; c_wide #(logic [8:0], f(W)) m; l = new; m = new;
      $display("T|joined %s: %0d %0d %0d local %0d static %0d %0d", at, a.seen(), b.seen(), c.seen(), l.seen(), a.made(), c_joined #(logic [8:0], W + 2)::count);
      $display("T|wide %s: %0d %0d %0d local %0d static %0d %0d", at, d.seen(), e.seen(), g.seen(), m.seen(), d.made(), c_wide #(logic [8:0], W + 2)::count);
    endfunction
  endclass
endpackage
module top;
  import pk::*;
  localparam int K = 20;
  texts #(4) t4, t4b; texts #(9) t9; ints #(4) i4, i4b; ints #(9) i9; others #(4) o4, o4b; others #(9) o9;
  c_text #(logic [8:0], K + 1) x0; c_text #(logic [8:0], f(K)) x1; c_text #(logic [8:0], 21, "m") x2; c_text #(logic [8:0], K + 1, {"m", "n"}) x3;
  c_int #(logic [8:0], K + 1) y0; c_int #(logic [8:0], f(K)) y1; c_int #(logic [8:0], 21, 7) y2; c_int #(logic [8:0], K + 1, 8) y3;
  initial begin
    t4 = new; t9 = new; t4b = new; t4.show("4"); t9.show("9"); t4b.show("4");
    i4 = new; i9 = new; i4b = new; i4.show("4"); i9.show("9"); i4b.show("4");
    o4 = new; o9 = new; o4b = new; o4.show("4"); o9.show("9"); o4b.show("4");
    x0 = new; x1 = new; x2 = new; x3 = new; y0 = new; y1 = new; y2 = new; y3 = new;
    $display("T|module text: %0d %0d %0d %0d static %0d", x0.seen(), x1.seen(), x2.seen(), x3.seen(), c_text #(logic [8:0], 21)::made());
    $display("T|module int: %0d %0d %0d %0d static %0d", y0.seen(), y1.seen(), y2.seen(), y3.seen(), c_int #(logic [8:0], 21)::made());
  end
endmodule
