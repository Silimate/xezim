// §8.9, §8.12, §8.13, §8.25, §18.4, §25.9: an object keeps the statics of its specialization when
// it is copied, handed to a base class, randomized, derived from it or has a virtual interface.
interface bus_if #(type T = logic [7:0]); T data; endinterface
package pk;
  function automatic int f(int x); return x + 1; endfunction
  virtual class any; pure virtual function int seen(); function int ask(); return seen(); endfunction endclass
  class c #(type T = logic [2:0], int N = 1, string S = "m") extends any;
    static int count = 0; rand logic [$bits(T)-1:0] p;
    function new(); count++; endfunction
    virtual function int seen(); return count; endfunction
    function void add(); count += 10; endfunction
    static function int made(); return count; endfunction
  endclass
  class d #(type T = logic, int W = 3) extends c #(T, f(W)); function int own(); return count; endfunction endclass
  class e #(int W = 3) extends c #(logic [W:0], {1'b1, 2'(W)}, {"a", "b"}); function int own(); return count; endfunction endclass
  class v #(type T = logic, int N = 1, string S = {"v", "i"}); static int count = 0; T vif; function new(); count++; endfunction function int seen(); return count; endfunction endclass
  function automatic int through(any a); return a.ask(); endfunction
  class user #(type B = logic [7:0], int W = 4);
    c #(logic [8:0], f(W)) x, copy; d #(logic [8:0], W) y; e #(W) z; any a; v #(virtual bus_if #(B), f(W)) i; v #(virtual bus_if #(logic [W:0]), f(W)) j;
    function new(); x = new; y = new; z = new; i = new; j = new; endfunction
    function string first(); return $sformatf("%0d %0d %0d %0d %0d", x.seen(), y.seen(), z.seen(), i.seen(), j.seen()); endfunction
    function string moved();
      c #(logic [8:0], f(W)) l = new; e #(W) k = new;
      copy = new x; copy.add(); a = copy; void'(l.randomize()); void'(y.randomize() with { p == 5; });
      return $sformatf("copy %0d %0d base %0d %0d %0d random %0d %0d derived %0d %0d", copy.seen(), x.seen(), a.ask(), through(y), through(k), l.seen(), y.seen(), y.own(), k.own());
    endfunction
  endclass
endpackage
module top;
  import pk::*;
  user #(logic [7:0], 4) u4, w4; user #(logic [7:0], 7) u7; user #(logic [15:0], 4) b4; d #(logic [8:0], 4) m; any q[$];
  initial begin
    u4 = new; u7 = new; w4 = new; b4 = new; m = new;
    $display("T|new %s | %s | %s", u4.first(), u7.first(), b4.first());
    $display("T|4: %s", u4.moved()); $display("T|7: %s", u7.moved());
    q.push_back(u4.copy); q.push_back(u7.z); q.push_back(m); q.push_back(w4.y);
    foreach (q[n]) $display("T|queue %0d %0d", q[n].seen(), through(q[n]));
    $display("T|static %0d %0d %0d", c #(logic [8:0], 5)::made(), c #(logic [8:0], 8)::made(), m.made());
  end
endmodule
