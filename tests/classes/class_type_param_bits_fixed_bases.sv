// Classes without parameters that inherit from different specializations of
// one base: every method below is declared once, in the base.
package pa; typedef shortint name_t; endpackage
package pb; typedef logic [2:0] name_t; endpackage
class item; int v; function new(int v = 0); this.v = v; endfunction function int get(); return v; endfunction endclass
class B #(type T = logic [7:0], int W = 4);
  typedef T t_t; typedef logic [W-1:0] w_t;
  T last; w_t w; T q[$]; T aa[int]; static int made; static T shared;
  function new(T x); last = x; made++; endfunction
  function longint f(T x); return longint'(x); endfunction
  virtual function longint vf(t_t x); return longint'(x) + 1; endfunction
  function T ret(int x); return x; endfunction
  function int bits(); T l; bit [$bits(T):0] m; l = '1; m = '1; return $bits(T) * 1000000 + $bits(l) * 10000 + $countones(m) * 100 + W; endfunction
  function longint loc(int x); T l; logic [$bits(T)-1:0] u; l = x; u = x; l = l + 1; return longint'(l) * 1000 + longint'(u); endfunction
  function longint val(logic [15:0] x); w_t n; n = x; w = x + 1; return n * 1000 + w + W; endfunction
  function longint sel(T x); return longint'(x >> 1) * 10 + (x < 0); endfunction
  function longint coll(T x); q.push_back(x); aa[1] = x; aa[1] = aa[1] + 1; return longint'(q[q.size() - 1]) * 1000 + longint'(aa[1]); endfunction
  function longint inner(logic [7:0] a, logic [7:0] b); return f(a + b) + 1000 * this.f(a * b) + 100000000 * vf(a + b); endfunction
  function void set(T x); last = x; endfunction
  function T get(); return last; endfunction
  static function longint sf(T x); return longint'(x); endfunction
  function longint cs(logic [7:0] a, logic [7:0] b); shared = a + b; return sf(a + b) * 1000 + longint'(shared); endfunction
  task now(T x, output longint r); r = longint'(x); endtask
  task later(T x, output longint r); #1 r = longint'(x); endtask
endclass
class E extends B #(int, 12); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class F extends B #(logic [7:0], 3); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class G extends B #(logic signed [8:0], 9); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction
  virtual function longint vf(t_t x); return super.vf(x + 1) + super.f(x + x); endfunction endclass
class H extends G; function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a, b); endfunction endclass
class I extends B #(); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class J extends B #(bit [9:0], 12); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class K extends B #(pa::name_t, 5); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class L extends B #(pb::name_t, 5); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
// A parameterized class in the middle.
class M #(type U = byte) extends B #(U, $bits(U) + 1); function new(U x); super.new(x); endfunction function longint mf(U x); return f(x) * 10 + $bits(U); endfunction endclass
class N extends M #(int); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
class O extends M #(logic [8:0]); function new(logic [7:0] a = 0, logic [7:0] b = 0); super.new(a + b); endfunction endclass
// Only a value parameter, and types without a width.
class V #(int W = 8); logic [W-1:0] p; function int size(); logic [W-1:0] l; l = '1; return $countones(l) * 100 + W; endfunction function int put(logic [W-1:0] x); p = x; return p; endfunction endclass
class V1 extends V #(12); endclass
class V2 extends V #(.W(5)); endclass
class V3 extends V; endclass
class A #(type T = string); T k; function T id(T x); T l; l = x; k = l; return k; endfunction function void put(T x); k = x; endfunction function T get(); return k; endfunction endclass
class A1 extends A #(string); endclass
class A2 extends A #(real); endclass
class A3 extends A #(item); endclass
class A4 extends A #(shortint); endclass
// Built by one parameterized class.
class make #(type T = int); static function E e(); e = new; endfunction static function F f(); f = new; endfunction endclass

module top;
  string line; logic [7:0] a, b; longint r, s;
  E e = new; F f = new; G g = new; H h = new; I i = new; J j = new; K k = new; L l = new; N n = new; O o = new;
  V1 v1 = new; V2 v2 = new; V3 v3 = new; A1 a1 = new; A2 a2 = new; A3 a3 = new; A4 a4 = new; E me; F mf;
  B #(logic signed [8:0], 9) base; B #(int, 12) be;
  item it = new(7);
  `define SHOW(x) line = x; if (c < 2 || c == 39) $display("T|%s", line);
  `define ALL(name, x) \
    `SHOW($sformatf("%s f %0d %0d %0d %0d", name, x.f(a + b), x.vf(a + b), x.sel(a + b), x.inner(a, b))) \
    `SHOW($sformatf("%s v %0d %0d %0d %0d", name, x.ret(a * b), x.bits(), x.loc(a * b), x.val(a * b))) \
    `SHOW($sformatf("%s c %0d %0d", name, x.coll(a + b), x.cs(a, b))) \
    x.now(a + b, r); if (c < 3 || c == 39) x.later(a * b, s); x.set(a + b); `SHOW($sformatf("%s t %0d %0d %0d %0d", name, r, s, x.last, x.get()))
  initial begin
    for (int c = 0; c < 40; c++) begin
      a = 130 + c * 41; b = 140 + c * 77; base = c[0] ? g : h; be = e; me = make #(int)::e(); mf = make #(int)::f();
      `ALL("e", e) `ALL("f", f) `ALL("g", g) `ALL("h", h) `ALL("i", i) `ALL("j", j) `ALL("k", k) `ALL("l", l) `ALL("n", n) `ALL("o", o) `ALL("me", me) `ALL("mf", mf)
      `SHOW($sformatf("base %0d %0d %0d", base.vf(a + b), base.f(a + b), be.f(a + b)))
      `SHOW($sformatf("mid %0d %0d", n.mf(a + b), o.mf(a + b)))
      `SHOW($sformatf("static %0d %0d %0d %0d", e.sf(a + b), f.sf(a + b), g.sf(a + b), o.sf(a + b)))
      `SHOW($sformatf("value %0d %0d %0d %0d %0d %0d", v1.size(), v2.size(), v3.size(), v1.put(a * b), v2.put(a * b), v3.put(a * b)))
      a1.put("a text longer than eight"); a2.put(1.25); a3.put(it); a4.put(a * b);
      `SHOW($sformatf("any %s %0.2f %0d %0d", a1.get(), a2.get(), a3.get().get(), a4.get()))
      `SHOW($sformatf("id %s %0.2f %0d %0d", a1.id("another text"), a2.id(a + 0.5), a3.id(it).get(), a4.id(a * b)))
      e = new(a, b); f = new(a, b); g = new(a, b); h = new(a, b); n = new(a, b); o = new(a, b);
      `SHOW($sformatf("new %0d %0d %0d %0d %0d %0d", e.last, f.last, g.last, h.last, n.last, o.last))
    end
    $finish;
  end
endmodule
