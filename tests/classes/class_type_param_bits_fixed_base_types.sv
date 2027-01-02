// What a method body takes from the specialization that its class extends:
// argument, result and local types, structs, sizes, defaults and class types.
class item; int v = 5; virtual function int get(); return v; endfunction endclass
class item2 extends item; virtual function int get(); return v * 3; endfunction endclass
class Outer #(type T = int); class Inner; T x; function longint f(T y); return longint'(y); endfunction function longint in(logic [7:0] a, b); return f(a + b); endfunction endclass Inner n = new; endclass
class B #(type T = int, type U = T); T t; U u; typedef struct packed { logic [$bits(T)-1:0] a; logic [$bits(U):0] b; } s_t; s_t s;
  function longint f(T x, U y); return longint'(x) * 1000 + longint'(y); endfunction
  function longint st(longint x); s_t l; l = x; s = l; l.b = x + 1; return longint'(l.b) * 100000 + longint'(s.a) + $bits(l); endfunction
  function longint nest(logic [7:0] a, b); longint r; r = 0; for (int i = 0; i < 3; i++) r = r * 7 + f(a + b, a * b + i); return r; endfunction
  function longint dflt(T x = 8'd200 + 8'd100, U y = '1); return longint'(x) * 1000 + longint'(y); endfunction
  function void o(input int x, output T a, inout U b); a = x; b = b + x; endfunction
  function U cast(int x); return U'(x); endfunction
  function int tern(T x); return x > 100 ? 1 : x < 0 ? 2 : 3; endfunction
endclass
class F extends B #(logic [7:0], logic [8:0]); function longint own(T x); T l; l = x; return longint'(l); endfunction endclass
class G extends B #(.U(logic signed [5:0]), .T(shortint)); function longint own(T x); T l; l = x; return longint'(l); endfunction endclass
class H extends B; function longint own(T x); T l; l = x; return longint'(l); endfunction endclass
class K extends G; function longint own(T x); return super.own(x) + 1; endfunction endclass
class BO #(type T = item); T q[$]; function void add(T x); q.push_back(x); endfunction function int sum(); int s; s = 0; foreach (q[i]) s += q[i].get(); return s; endfunction function T mk(); T x; x = new; return x; endfunction endclass
class BO1 extends BO #(item); endclass
class BO2 extends BO #(item2); endclass
`define SHOW(x) line = x; if (i < 2 || i == 39) $display("T|%s", line);
module top; logic [7:0] a, b; F f = new; G g = new; H h = new; K k = new; BO1 b1 = new; BO2 b2 = new;
  Outer #(int) o1 = new; Outer #(logic [7:0]) o2 = new;
  int x; string line; logic [7:0] fa; logic [8:0] fb; shortint ga; logic signed [5:0] gb; int ha, hb;
  initial begin fb = 3; gb = 4; hb = 5; for (int i = 0; i < 40; i++) begin
    a = 200 + i * 41; b = 90 + i * 77; x = a * 5 - 300;
    f.o(x, fa, fb); g.o(x, ga, gb); h.o(x, ha, hb); if (i < 6) begin b1.add(b1.mk()); b2.add(b2.mk()); end
    `SHOW($sformatf("1 %0d %0d %0d %0d", f.f(a + b, a * b), g.f(a + b, a * b), h.f(a + b, a * b), k.f(a + b, a * b)))
    `SHOW($sformatf("2 %0d %0d %0d %0d", f.nest(a, b), g.nest(a, b), h.nest(a, b), k.nest(a, b)))
    `SHOW($sformatf("3 %0d %0d %0d %0d", f.st(x), g.st(x), h.st(x), k.st(x)))
    `SHOW($sformatf("4 %0d %0d %0d", fa, ga, ha))
    `SHOW($sformatf("5 %0d %0d %0d", fb, gb, hb))
    `SHOW($sformatf("6 %0d %0d %0d %0d", f.cast(x), g.cast(x), h.cast(x), k.cast(x)))
    `SHOW($sformatf("7 %0d %0d %0d %0d", f.tern(x), g.tern(x), h.tern(x), k.tern(x)))
    `SHOW($sformatf("8 %0d %0d %0d %0d", f.own(a + b), g.own(a + b), h.own(a + b), k.own(a + b)))
    `SHOW($sformatf("9 %0d %0d", b1.sum(), b2.sum()))
    `SHOW($sformatf("10 %0d %0d %0d", f.dflt(), g.dflt(), h.dflt()))
    `SHOW($sformatf("11 %0d %0d", o1.n.in(a, b), o2.n.in(a, b)))
  end $finish; end endmodule
