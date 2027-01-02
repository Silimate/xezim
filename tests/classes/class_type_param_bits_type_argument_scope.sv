// A vector type given to a class's type parameter, as its default or as an
// argument, whose bound names a constant that several scopes declare: the
// name is the one in scope where the type is written, so a default belongs to
// the class and an argument to the code using the class (IEEE 1800-2023
// §6.20.3, §8.25, §23.9). Verilator 5.046 stops with an internal error on two
// instances of `par`, so the values are worked out from the standard: with a
// width of w bits, 3000 is 3000 for 12, 952 for 10, 440 for 9, 56 for 6, 24
// for 5 and 8 for 4.
package p;
  parameter int W = 5;
  class C #(type T = logic [W-1:0]);
    T m;
    function int f(T x); return x; endfunction
    function int g(T x); m = x; return m; endfunction
    function int b(); return $bits(T); endfunction
  endclass
  C v = new;
endpackage
module par #(parameter int W = 12);
  localparam int V = W - 1;
  class P #(type T = logic [W-1:0]);
    T m;
    T q[$];
    function int f(T x); return x; endfunction
    function int g(T x); m = x; return m; endfunction
    function int h(T x); T l; l = x; q.push_back(x); return l + q[$]; endfunction
    task t(input T x, output int o); o = x; endtask
    static function int s(T x); return x; endfunction
    function int b(); return $bits(T); endfunction
  endclass
  class D extends P; function int d(T x); return this.f(x); endfunction endclass
  class E extends P #(logic [V-1:0]); endclass
  class F extends p::C #(.T(logic [W-1:0])); endclass
  class R #(type T = logic [W-1:0], int K = 1); function int f(T x); return x * K; endfunction endclass
  class S #(int K = 1, type T = logic [W+K-1:0]); function int f(T x); return x; endfunction endclass
  class N #(int K = W, type T = logic [K+1:0]); function int f(T x); return x; endfunction endclass
  class H;
    P #(logic [W-1:0]) a; p::C c;
    function new(); a = new; c = new; endfunction
  endclass
  typedef P #(logic [W-1:0]) pt;
  P pd; P #(logic [W-1:0]) pe; P #(logic [W:0]) pg; P #(logic [p::W-1:0]) pp; pt ph;
  D d; E e; F f; R r; R #(.K(2)) r2; S #(2) s2; N n; H h; p::C c; p::C #(logic [W-1:0]) ce;
  int o1, o2;
  logic [15:0] z = 16'd3000;
  logic [7:0] x = 200, y = 100;
  if (1) begin : g
    localparam int W = 6;
    p::C #(logic [W-1:0]) gc;
    initial gc = new;
  end
  initial begin
    pd = new; pe = new; pg = new; pp = new; ph = new; d = new; e = new; f = new; r = new; r2 = new; s2 = new; n = new;
    h = new; c = new; ce = new;
    #(W);
    repeat (2) begin
      pd.t(z, o1); pe.t(z, o2);
      $display("T|%0d default %0d %0d %0d %0d %0d %0d %0d", W, pd.f(z), pd.g(z), pd.h(z), o1, P#()::s(z), pd.b(), pd.f(x + y));
      $display("T|%0d argument %0d %0d %0d %0d %0d %0d %0d", W, pe.f(z), pe.g(z), pe.h(z), o2, P#(logic [W-1:0])::s(z), pe.b(), pe.f(x + y));
      $display("T|%0d others %0d %0d %0d | %0d %0d %0d | %0d %0d %0d", W, pg.f(16'hffff), pg.g(16'hffff), pg.b(), pp.f(z), pp.g(z), pp.b(), ph.f(z), ph.g(z), ph.b());
      $display("T|%0d derived %0d %0d %0d | %0d %0d %0d | %0d %0d %0d", W, d.d(z), d.g(z), d.b(), e.f(z), e.g(z), e.b(), f.f(z), f.g(z), f.b());
      $display("T|%0d second %0d %0d %0d %0d", W, r.f(z), r2.f(z), s2.f(16'hffff), n.f(16'hffff));
      $display("T|%0d package %0d %0d %0d | %0d %0d %0d | %0d %0d %0d", W, c.f(z), c.g(z), c.b(), ce.f(z), ce.g(z), ce.b(), g.gc.f(z), g.gc.g(z), g.gc.b());
      $display("T|%0d members %0d %0d %0d | %0d %0d %0d", W, h.a.f(z), h.a.g(z), h.a.b(), h.c.f(z), h.c.g(z), h.c.b());
    end
  end
endmodule
module top;
  parameter int W = 4;
  par p1();
  par #(10) p2();
  p::C c;
  p::C #(logic [W-1:0]) ce;
  logic [15:0] z = 16'd3000;
  initial begin
    c = new; ce = new;
    #20;
    repeat (2) $display("T|top %0d %0d %0d | %0d %0d %0d | %0d %0d %0d", c.f(z), c.g(z), c.b(), ce.f(z), ce.g(z), ce.b(), p::v.f(z), p::v.g(z), p::v.b());
  end
endmodule
