typedef int word_t;
typedef word_t again_t;
typedef struct packed { logic [3:0] h; logic [7:0] l; } pair_t;
package pk; typedef logic [9:0] ten_t; typedef struct packed { logic h; ten_t l; } wide_t; endpackage
class one; typedef logic [9:0] v_t; function longint f(v_t x); return x; endfunction endclass
class two; typedef logic [3:0] v_t; function longint f(v_t x); return x; endfunction endclass
class m;
  typedef longint long_t; typedef struct packed { logic [2:0] h; logic [7:0] l; } own_t;
  int k;
  function longint fw(again_t x); return x; endfunction
  function longint fp(pair_t x); return x.h * 1000 + x.l; endfunction
  function longint fk(pk::ten_t x, pk::wide_t y); return x * 1000 + y.l; endfunction
  function longint fl(long_t x); return x; endfunction
  function longint fo(own_t x); return x.h * 1000 + x.l; endfunction
  function longint fb(byte x, longint y); return x * 1000 + y; endfunction
  function longint fd(word_t x = 8'd200 + 8'd100); return x; endfunction
  static function longint s(pk::ten_t x); return x; endfunction
  virtual function longint v(long_t x); return x; endfunction
  function void set(int x); k = x; endfunction
  task t(word_t x, pair_t y, output longint o); o = x * 1000 + y.l; endtask
  task d(long_t x, pk::ten_t y, output longint o); #1 o = x * 1000 + y; endtask
endclass
class n extends m;
  virtual function longint v(long_t x); return super.v(x + x); endfunction
  function longint up(logic [7:0] a, logic [7:0] b); return super.v(a + b) * 1000 + this.fw(a + b); endfunction
endclass
class c1; int k; function new(int x); k = x; endfunction endclass
class use_it;
  m p = new; c1 c;
  function longint run(logic [7:0] a, logic [7:0] b);
    c = new(a + b); p.set(a * b);
    return ((p.fb(a + b, a + b) * 1000 + m::s(a + b)) * 1000 + p.fo(a + b)) * 1000 + c.k + p.k;
  endfunction
endclass

module top;
  // Every round calls the methods, so that they get compiled; two print.
  string line;
  `define SHOW(x) line = x; if (i == 0 || i == 39) $display("T|%s", line);
  function automatic longint free(word_t x, pair_t y); return x * 1000 + y.l; endfunction
  task automatic tfree(word_t x, output longint o); o = x; endtask
  m o = new; n q = new; one a1 = new; two a2 = new; use_it u = new; c1 c;
  logic [7:0] a = 250, b = 10; longint r;
  initial begin
    for (int i = 0; i < 40; i++) begin
      b = 10 + i;
      `SHOW($sformatf("m %0d %0d %0d %0d %0d", o.fw(a + b), o.fp(a + b), o.fk(a + b, a * b), o.fl(b - a), o.fo(a + b)))
      `SHOW($sformatf("b %0d %0d %0d %0d", o.fb(a + b, a * b), o.fd(), o.fd(a + b), m::s(a + b)))
      `SHOW($sformatf("v %0d %0d %0d", o.v(a + b), q.v(a + b), q.up(a, b)))
      `SHOW($sformatf("same %0d %0d", a1.f(a + b), a2.f(a + b)))
      o.t(a + b, a + b, r); `SHOW($sformatf("t %0d", r))
      o.d(b - a, a + b, r); `SHOW($sformatf("d %0d", r))
      o.set(a + b); c = new(a * b); `SHOW($sformatf("set %0d %0d", o.k, c.k))
      `SHOW($sformatf("use %0d", u.run(a, b)))
      tfree(a + b, r); `SHOW($sformatf("free %0d %0d", free(a + b, a * b), r))
      `SHOW($sformatf("part %0d", o.fw((8'd200 < (i[7:0] - a)) << 4)))
    end
    $finish;
  end
endmodule
