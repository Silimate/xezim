// A class member or a local named like a module variable of another
// specialization, and a class with a virtual interface property of type T.
interface bus_if #(int W = 32); logic [W-1:0] data; endinterface

class box #(type T = int);
  function longint f(T x); return longint'(x); endfunction
endclass

class user #(type U = int);
  box #(byte) q; box d; box #(byte) list [$]; box #(U) u;
  static box #(shortint) st;
  function longint member(logic [7:0] a, logic [7:0] b); q = new; return q.f(a * b); endfunction
  function longint plain(logic [7:0] a, logic [7:0] b); d = new; return d.f(a * b); endfunction
  function longint bound(logic [7:0] a, logic [7:0] b); u = new; return u.f(a * b); endfunction
  function longint local_q(logic [7:0] a, logic [7:0] b); box #(shortint) q; q = new; return q.f(a * b); endfunction
  function longint local_d(logic [7:0] a, logic [7:0] b); box d; d = new; return d.f(a * b); endfunction
  static function longint stat(logic [7:0] a, logic [7:0] b); st = new; return st.f(a * b); endfunction
  function longint elem(logic [7:0] a, logic [7:0] b); list.push_back(null); list[0] = new; return list[0].f(a * b); endfunction
  function longint outer(logic [7:0] a, logic [7:0] b); return top.make(a, b); endfunction
endclass

class derived extends user #(logic [8:0]);
  function longint inherited(logic [7:0] a, logic [7:0] b); q = new; return q.f(a * b); endfunction
endclass

class res #(type T = int);
  static int calls; T val;
  static function int next(); calls++; return calls; endfunction
  function int through_object(); return next(); endfunction
  function int through_class(); return res #(T)::next(); endfunction
endclass

class db #(type T = int);
  static function void go(string name);
    res #(T) r; int a, b, c;
    r = new; a = r.through_object(); b = r.through_class(); c = res #(T)::next();
    $display("T|%s %0d %0d %0d %0d", name, a, b, c, r.calls);
  endfunction
endclass

module top;
  bus_if #(32) bus ();
  box #(int) q = new; box #(byte) d = new; box #(int) list [$]; box #(int) st = new; box #(byte) u = new;
  user #(logic [8:0]) o = new; derived e = new;
  function automatic longint make(logic [7:0] a, logic [7:0] b); q = new; return q.f(a * b); endfunction
  res #(virtual bus_if #(32)) r; int n;
  initial begin
    for (int i = 0; i < 2; i++) begin
      automatic logic [7:0] a = 250 + i;
      automatic logic [7:0] b = 10;
      $display("T|members %0d %0d %0d %0d", o.member(a, b), o.plain(a, b), o.bound(a, b), o.elem(a, b));
      $display("T|locals %0d %0d static %0d", o.local_q(a, b), o.local_d(a, b), user #(int)::stat(a, b));
      $display("T|inherited %0d module %0d %0d", e.inherited(a, b), make(a, b), o.outer(a, b));
    end
    db #(virtual bus_if #(32))::go("interface");
    db #(logic [7:0])::go("vector");
    db #(virtual bus_if #(32))::go("interface");
    r = new; n = r.through_object(); $display("T|direct %0d %0d", n, r.calls);
    r.calls = 20; n = r.through_class(); $display("T|direct %0d %0d", n, res #(virtual bus_if #(32))::calls);
    $finish;
  end
endmodule
