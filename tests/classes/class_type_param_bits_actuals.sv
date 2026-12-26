interface ifc; logic [7:0] d; endinterface
class item; int v; function new(int v); this.v = v; endfunction endclass
class box #(type T = int);
  typedef T alias_t;
  typedef logic [$bits(T)-1:0] bits_t;
  T k; bits_t n;
  function new(T x); k = x; endfunction
  function longint f(T x); return longint'(x); endfunction
  function longint g(alias_t x, bits_t y, T z = 8'd250 + 8'd10); return longint'(x) * 1000000 + longint'(y) * 1000 + longint'(z); endfunction
  function longint m(logic [1:0][$bits(T)-1:0] x = 8'd250 + 8'd10); return longint'(x); endfunction
  static function longint s(T x); return longint'(x); endfunction
  virtual function longint v(T x); return longint'(x); endfunction
  function void set(alias_t x); k = x; endfunction
  function void setn(bits_t x); n = x; endfunction
  task now(T x, output longint o); o = longint'(x); endtask
  task later(alias_t x, output longint o); #1 o = longint'(x); endtask
  function void add(inout T io, input T d); io = io + d; endfunction
  // From inside the class: a bare call, through this, and a static one.
  function longint own(logic [7:0] a, logic [7:0] b); return (f(a + b) * 1000 + this.v(a + b)) * 1000 + s(a + b); endfunction
  static function longint sown(logic [7:0] a, logic [7:0] b); return s(a * b); endfunction
endclass
class wide #(type T = int) extends box #(T);
  function new(logic [7:0] a, logic [7:0] b); super.new(a + b); endfunction
  virtual function longint v(T x); return super.v(x + x); endfunction
endclass
// The receiver has another specialization than the running method.
class user #(type U = int);
  box #(U) p; box #(byte) q; wide #(U) w; box #(U) h;
  function longint run(logic [7:0] a, logic [7:0] b);
    p = new(a + b); q = new(a + b); w = new(a, b); h = w;
    p.setn(a << 1); q.set(a * b);
    return ((p.f(a + b) * 1000 + box #(U)::s(a + b)) * 1000 + h.v(a + b)) * 1000 + p.k + w.k + p.n + q.k;
  endfunction
endclass
// A type without a width leaves the actual self-determined.
class any_t #(type T = string);
  T k;
  function T id(T x); k = x; return x; endfunction
endclass

module top;
  // Every round calls the methods, so that they get compiled; two print.
  string line;
  `define SHOW(x) line = x; if (n == 0 || n == 39) $display("T|%s", line);
  ifc i0(), i1();
  logic [7:0] a = 250, b = 10; logic signed [7:0] sa = -100, sb = 20; bit c = 1;
  longint o; int io; shortint hio; logic [8:0] nio; logic [7:0] fifo [$];
  box #(int) bi = new(a + b); box #(shortint) bs = new(a * b); box #(logic [8:0]) b9 = new(a + b); box #(longint) bl = new(b - a);
  wide #(int) wi = new(a, b); user #(int) ui = new; user #(logic [8:0]) u9 = new;
  any_t #(string) ts = new; any_t #(real) tr = new; any_t #(item) ti = new; any_t #(virtual ifc) tv = new;
  string str = "a long one"; real r = 1.25; item i1o = new(1), i2o = new(2), got; virtual ifc v0, v1, vg;
  initial begin
    $display("T|new %0d %0d %0d %0d %0d", bi.k, bs.k, b9.k, bl.k, wi.k);
    for (int n = 0; n < 40; n++) begin
      b = 10 + n;
      `SHOW($sformatf("f %0d %0d %0d %0d", bi.f(a + b), bs.f(a * b), b9.f(a * b), bl.f(b - a)))
      `SHOW($sformatf("op %0d %0d %0d %0d %0d", bi.f(a << 4), bi.f((a + b) >> 1), bs.f(~a), bl.f(-a), bi.f(c ? a + b : a)))
      `SHOW($sformatf("op %0d %0d %0d %0d", bi.f(sa - sb * 2), bi.f(sa + a), bi.f({a + b}), bi.f(a < b + a)))
      `SHOW($sformatf("g %0d %0d", bi.g(a + b, a + b), b9.g(.y(a * b), .x(a + b), .z(a - b))))
      `SHOW($sformatf("m %0d %0d %0d %0d", bi.m(), b9.m(), bi.m(a + b), b9.m(a * b)))
      `SHOW($sformatf("s %0d %0d %0d", box #(int)::s(a + b), box #(shortint)::sown(a, b), b9.s(a * b)))
      `SHOW($sformatf("own %0d %0d %0d", bi.own(a, b), b9.own(a, b), wi.own(a, b)))
      `SHOW($sformatf("v %0d %0d", wi.v(a + b), b9.v(a + b)))
      bi.now(a + b, o); `SHOW($sformatf("now %0d", o))
      b9.later(a * b, o); `SHOW($sformatf("later %0d", o))
      bi.set(a + b); b9.set(a * b); bi.setn(~a); `SHOW($sformatf("set %0d %0d %0d", bi.k, b9.k, bi.n))
      io = 5; bi.add(io, a + b); hio = -1; bs.add(hio, a * b); nio = 3; b9.add(nio, a + b); `SHOW($sformatf("io %0d %0d %0d", io, hio, nio))
      fifo = '{a, b}; o = bi.f(fifo.pop_front() + b); `SHOW($sformatf("queue %0d %0d", o, fifo.size()))
      `SHOW($sformatf("user %0d", ui.run(a, b)))
      `SHOW($sformatf("user %0d", u9.run(a, b)))
      `SHOW($sformatf("str %s %s", ts.id(c ? str : "b"), ts.id({str, "!"})))
      `SHOW($sformatf("real %0.2f %0.2f %0.2f", tr.id(r * 2), tr.id(a + b), tr.id(c ? r : 0.0)))
      got = ti.id(c ? i1o : i2o); `SHOW($sformatf("obj %0d", got.v))
      v0 = i0; v1 = i1; i0.d = 3; i1.d = 4; vg = tv.id(c ? v1 : v0); `SHOW($sformatf("vif %0d", vg.d))
    end
    $finish;
  end
endmodule
