// §8.25: a local collection of a method hides the class property of its name.
package pk; class C #(type T = shortint, int N = 0); T v; function int w(); return $bits(T); endfunction function int k(); return N; endfunction function int f(T x); return x; endfunction endclass endpackage
import pk::C;
typedef C #(int, 7) ct;
class D; C #(int, 3) q [$]; endclass
class H;
  C #(int, 1) q [$]; C #(int, 1) a [string]; C #(int, 1) f [2]; C #(int, 1) d []; C #(int, 1) m [2][2];
  function void other(); C #(bit [2:0], 9) q [$]; q.push_back(null); q[0] = new; endfunction
  function void ca(); C #(byte, 2) q [$]; q.push_back(null); other(); q[0] = new; $display("T|ca %0d %0d", q[0].w(), q[0].k()); endfunction
  function void mm(); C #(byte, 2) m [2][2]; m[1][0] = new; $display("T|mm %0d %0d", m[1][0].w(), m[1][0].k()); endfunction
  function automatic void ff(ref C #(byte, 2) q [$]); q[0] = new; $display("T|ff %0d %0d", q[0].w(), q[0].k()); endfunction
  function automatic void fa(ref C #(byte, 2) f [2]); f[0] = new; $display("T|fa %0d %0d", f[0].w(), f[0].k()); endfunction
  function automatic void fi(C #(byte, 2) q [$]); q[0] = new; $display("T|fi %0d %0d", q[0].w(), q[0].k()); endfunction
  function automatic void fs(output C #(byte, 2) a [string]); a["z"] = new; $display("T|fs %0d %0d", a["z"].w(), a["z"].k()); endfunction
  function void st(); static C #(byte, 2) q [$]; q.push_back(null); q[0] = new; $display("T|st %0d %0d", q[0].w(), q[0].k()); endfunction
  function void bl(); begin C #(byte, 2) q [$]; q.push_back(null); q[0] = new; $display("T|bl %0d %0d", q[0].w(), q[0].k()); end endfunction
  function void th(); C #(byte, 2) q [$]; q.push_back(null); this.q.push_back(null); this.q[0] = new; q[0] = new; $display("T|th %0d %0d %0d %0d", this.q[0].w(), this.q[0].k(), q[0].w(), q[0].k()); endfunction
  function void ob(D q); D e = new; e.q.push_back(null); e.q[0] = new; $display("T|ob %0d %0d", e.q[0].w(), e.q[0].k()); endfunction
  function void ml(); C q [$]; q.push_back(null); q[0] = new; $display("T|ml %0d %0d", q[0].w(), q[0].k()); endfunction
endclass
class G #(int W = 5);
  C #(int, 1) q [$];
  function void go(int x); C #(logic [W-1:0], W) q [$]; C #(logic [W:0], W) f [2]; q.push_back(null); q[0] = new; f[1] = new; $display("T|go %0d %0d %0d %0d %0d %0d", q[0].w(), q[0].k(), q[0].f(x), f[1].w(), f[1].k(), f[1].f(x)); endfunction
endclass
module sub #(int W = 12) (); C #(logic [W-1:0], W) q [$]; C #(logic [W-1:0], W) f [2]; H h;
  function automatic void lf(); C #(byte, 2) q [$]; q.push_back(null); q[0] = new; $display("T|slf %0d %0d", q[0].w(), q[0].k()); endfunction
  initial begin #1 h = new; q.push_back(null); q[0] = new; f[1] = new; $display("T|sub %0d %0d %0d %0d", q[0].w(), q[0].k(), f[1].w(), f[1].k()); lf(); begin C #(byte, 2) q [$]; q.push_back(null); q[0] = new; $display("T|sb %0d %0d", q[0].w(), q[0].k()); end end endmodule
module top; C #(bit [8:0], 4) q [$]; C #(bit [8:0], 4) m [2][2]; H h; G #(10) g; C #(byte, 2) aq [$]; C #(byte, 2) af [2]; C #(byte, 2) aa [string]; sub #(11) u ();
  function void mf(); q.push_back(null); q[0] = new; $display("T|mf %0d %0d", q[0].w(), q[0].k()); endfunction
  initial begin h = new; g = new; aq.push_back(null); h.ca(); h.mm(); h.ff(aq); h.fa(af); h.fi(aq); h.fs(aa); h.st(); h.bl(); h.th(); h.ob(null); h.ml(); g.go(65535); mf(); h.ca(); m[1][1] = new; $display("T|tm %0d %0d", m[1][1].w(), m[1][1].k()); #5 $finish; end endmodule
