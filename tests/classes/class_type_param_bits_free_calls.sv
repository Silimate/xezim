// The actual of a module- or package-scope function has the width of its
// formal wherever the call is made: in a class method before and after it is
// compiled, in a process that waits, and in one that a delay repeats. The
// functions count their calls, so that none is folded into its caller.
package p;
  parameter int W = 9;
  typedef logic [11:0] w12_t; typedef w12_t alias_t; typedef logic [W-1:0] sized_t; typedef logic signed [11:0] s12_t;
  typedef struct packed { logic [3:0] h; logic [7:0] l; } pair_t;
  typedef logic [3:0] nib_t;
  int calls;
  function automatic int f_vec(w12_t x); calls++; return x; endfunction
  function automatic int f_alias(alias_t x); calls++; return x; endfunction
  function automatic int f_pair(pair_t x); calls++; return x; endfunction
  function automatic int f_sized(sized_t x); calls++; return x; endfunction
  function automatic int f_bound(input logic [W-1:0] x); calls++; return x; endfunction
  function automatic int f_nibs(nib_t [2:0] x); calls++; return x; endfunction
  function automatic int f_signed(s12_t x); calls++; return x; endfunction
  function automatic int f_text(string s, w12_t x); calls++; return x + s.len(); endfunction
  function automatic int f_two(w12_t x, y); calls++; return x * 1000 + y; endfunction
  function automatic int f_dflt(w12_t x, pair_t y = 12'd7, int z = 5); calls++; return x * 1000 + y + z; endfunction
  function automatic int f_real(real r); calls++; return $rtoi(r * 2.0); endfunction
  function automatic int f_flag(input w12_t x, input y); calls++; return x * 10 + y; endfunction
  function automatic int g_flag(input w12_t x, input y); return x * 10 + y; endfunction
  function automatic int g_real(real r); return $rtoi(r * 2.0); endfunction
endpackage
import p::*;
class Box #(int N = 4); typedef logic [N-1:0] vec_t; typedef struct packed { logic [N-1:0] a; logic [2:0] b; } rec_t; endclass
class Lim; localparam int L = 11; endclass
int calls2;
function automatic int f_boxv(Box#(12)::vec_t x); calls2++; return x; endfunction
function automatic int f_boxr(Box#(W)::rec_t x); calls2++; return x; endfunction
function automatic int g_boxv(Box#(12)::vec_t x); return x; endfunction
function automatic int g_boxr(Box#(W)::rec_t x); return x; endfunction
function automatic int f_lim(logic [Lim::L-1:0] x); calls2++; return x; endfunction
class M #(type T = logic [2:0]);
  // Formals sized by a parameter of the design, not of the class.
  function int m_bound(input logic [W-1:0] x); calls2++; return x; endfunction
  virtual function int m_boxr(Box#(9)::rec_t x); calls2++; return x; endfunction
  static function int m_stat(input logic [p::W-1:0] x); calls2++; return x; endfunction
  function int m_flag(input logic [8:0] x, input y); calls2++; return x * 10 + y; endfunction
  function int m_type(T x); calls2++; return x; endfunction
  task m_task(input logic [W-1:0] x, output int r); r = x; endtask
endclass
class C #(type T = int);
  M #(T) m = new; byte unsigned a, b; byte sa, sb; T t;
  function string one(); return $sformatf("%0d %0d %0d %0d", f_vec(a + b), f_alias(a + b), f_pair(a + b), f_sized(a + b)); endfunction
  function string two(); return $sformatf("%0d %0d %0d %0d", f_bound(a + b), f_nibs(a + b), f_signed(sa + sb), f_text("ab", a + b)); endfunction
  function string three(); return $sformatf("%0d %0d %0d %0d", f_two(a + b, b + a), f_dflt(a + b), f_dflt(.y(a + b), .x(b + a)), f_dflt(a + b, , a + b)); endfunction
  function string four(); return $sformatf("%0d %0d %0d %0d", f_vec(~a), f_pair(-a), f_sized(a[0] ? a + b : b - a), p::f_vec(a << 3)); endfunction
  function string five(); return $sformatf("%0d %0d %0d %0d", f_real(a + b), g_real(a + b), f_vec(f_vec(a + b) + f_alias(b + a)), f_vec(a + b > a)); endfunction
  function string six(); return $sformatf("%0d %0d %0d %0d %0d", f_boxv(a + b), g_boxv(a + b), f_boxr(a + b), g_boxr(a + b), f_lim(a + b)); endfunction
  function string seven(); return $sformatf("%0d %0d %0d %0d", m.m_bound(a + b), m.m_boxr(a + b), M #(T)::m_stat(a + b), m.m_type(a + b)); endfunction
  function string fill(); return $sformatf("%0d %0d %0d %0d %0d %0d", f_vec('1), f_pair('1), f_bound('1), m.m_bound('1), m.m_type('1), f_flag('1, '1)); endfunction
  function string flag(); return $sformatf("%0d %0d %0d %0d", f_flag(a + b, b + a), g_flag(a + b, b + a), m.m_flag(a + b, b + a), m.m_flag(a, a)); endfunction
  task eight(output string s); int r; m.m_task(a + b, r); s = $sformatf("%0d", r); endtask
endclass
class D extends M #(logic [9:0]);
  byte unsigned a, b;
  function string bare(); return $sformatf("%0d %0d %0d %0d", m_bound(a + b), this.m_bound(a + b), super.m_boxr(a + b), m_type(a + b)); endfunction
endclass
module top;
  string line, tail; int n, k; logic clk = 0; int half = 2; byte unsigned a, b; int prior;
  int w1, w2, w3, w4, w5, w6, w7, d1, d2, d3, d4, e1, e2, e3;
  C #(int) ci = new; C #(logic [8:0]) c9 = new; D d = new;
  `define SHOW(x) line = x; if (n < 2 || n == 39) $display("T|%s", line);
  `define ALL(o) `SHOW(o.one()) `SHOW(o.two()) `SHOW(o.three()) `SHOW(o.four()) `SHOW(o.five()) `SHOW(o.six()) `SHOW(o.seven()) `SHOW(o.fill()) `SHOW(o.flag()) o.eight(tail); `SHOW(tail)
  // A process that waits, one that a delay repeats, and one an edge starts.
  always begin @(posedge clk); w1 = f_vec(a + b); w2 = f_pair(a + b); w3 = f_bound(a + b); w4 = f_dflt(a + b); w5 = f_text("ab", a + b); w6 = f_real(a + b); w7 = g_flag(a + b, a + b); @(negedge clk); end
  always #(half) d1 = f_alias(a + b);
  always #(half) d2 = f_pair(a + b);
  always #(half) d3 = f_bound(a + b);
  always #(half) d4 = g_real(a + b);
  always @(posedge clk) begin e1 <= f_sized(a + b); e2 <= g_real(a + b); e3 <= g_boxr(a + b); end
  initial begin
    for (n = 0; n < 40; n++) begin
      ci.a = 250 - n; ci.b = 10 + 3 * n; ci.sa = 100 + n; ci.sb = 60 - 5 * n;
      c9.a = ci.a; c9.b = ci.b; c9.sa = ci.sa; c9.sb = ci.sb; d.a = ci.a; d.b = ci.b;
      prior = p::calls;
      `ALL(ci) `ALL(c9) `SHOW(d.bare())
      `SHOW($sformatf("%0d", p::calls - prior))
    end
    for (k = 0; k < 4; k++) begin
      a = 250 - k; b = 10 + 3 * k; #5 clk = 1; #5 clk = 0; #1;
      $display("T|%0d %0d %0d %0d %0d %0d %0d", w1, w2, w3, w4, w5, w6, w7);
      $display("T|%0d %0d %0d %0d %0d %0d %0d", d1, d2, d3, d4, e1, e2, e3);
    end
    $finish;
  end
endmodule
