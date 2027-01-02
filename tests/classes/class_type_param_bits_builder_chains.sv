class In #(type T = byte, int N = 8, string S = "d");
  logic [$bits(T)-1:0] p = '1;
  logic [N-1:0] q = '1;
  logic [$bits(T)-1:0] arr [2] = '{default: '1};
  logic [$bits(T)-1:0] que [$];
  static logic [$bits(T)-1:0] st = '1;
  T t;
  function new(); t = '1; que.push_back('1); endfunction
  function int ones(); logic [$bits(T)-1:0] l = '1; return $countones(l); endfunction
  static function int bits(); return $bits(T) * 100 + N; endfunction
  static function void inc(inout T io); io = io + 1; endfunction
  function string s();
    return $sformatf("%h %h %h %h %h %h %s %0d", p, q, arr[1], que[0], st, t, S, ones());
  endfunction
endclass
// Each object is built by an initializer or by the constructor.
class A1 #(type U = int, int K = 5);
  In #(U, K, "a,b") a = new;
  In #(U) b;
  In #(logic [$bits(U)*2-1:0]) c = new;
  In #(.T(logic [K-1:0]), .N(K + 1)) d;
  In #(U) e [2];
  function new(); b = new; d = new; foreach (e[i]) e[i] = new; endfunction
  function string s(); return {a.s(), "|", b.s(), "|", c.s(), "|", d.s(), "|", e[1].s()}; endfunction
endclass
class A2 #(type V = shortint, int J = 3);
  A1 #(V, J) x = new;
  A1 #(V) y;
  In #(logic [J:0], $bits(V) + J) z;
  In #(logic [$bits(V)*2-1:0], $bits(V)) w = new;
  function new();
    In #(logic [J:0], $bits(V) + J) l;
    y = new;
    l = new;
    z = l;
  endfunction
endclass
class A3 #(type X = byte, int I = 6);
  A2 #(X, I) m = new;
  A2 #(logic [$bits(X)*2-1:0], I + 1) n = new;
  A2 #(logic [I-1:0]) o;
  function new(); o = new; endfunction
endclass
class D1 #(type B = longint) extends A1 #(B, 7); endclass
class D2 #(type C = byte);
  D1 #(C) d = new;
  D1 #(C) dn;
  function new(); dn = new; endfunction
endclass
class Val #(int N = 1, logic [79:0] X = 5, type T = byte);
  int n = N;
  logic [79:0] x = X;
  logic [$bits(T)-1:0] p = '1;
endclass
class Vb #(int K = 3, type T = int);
  Val #(-K, 80'h1234_5678_9abc_def0_1122, T) a = new;
  Val #(K - 10, X0, logic [K-1:0]) b = new;
  localparam logic [79:0] X0 = 80'hf000_0000_0000_0000_0001;
endclass
class Vc #(int K = 4);
  Vb #(K, logic [K*3-1:0]) a = new;
  Vb #(10 - K) b = new;
endclass

module top;
  A3 g = new;
  A3 #(logic [2:0], 9) t;
  D2 #(logic [4:0]) hd;
  Vc #(5) v;
  logic [15:0] x;
  `define OBJ(name, o) \
    x = '1; o.z.inc(x); \
    $display("T|%s %s | %s | %0d %0d %h", name, o.w.s(), o.z.s(), o.w.bits(), o.z.bits(), x);
  `define VAL(e) $display("T|val %0d %h %h", e.n, e.x, e.p);
  initial begin
    t = new; hd = new; v = new;
    $display("T|1 %s", g.m.x.s()); $display("T|2 %s", g.m.y.s());
    $display("T|3 %s", g.n.x.s()); $display("T|4 %s", g.n.y.s());
    $display("T|5 %s", g.o.x.s()); $display("T|6 %s", g.o.y.s());
    $display("T|7 %s", t.m.x.s()); $display("T|8 %s", t.m.y.s());
    $display("T|9 %s", t.n.x.s()); $display("T|10 %s", t.n.y.s());
    $display("T|11 %s", t.o.x.s()); $display("T|12 %s", t.o.y.s());
    $display("T|13 %s", hd.d.s()); $display("T|14 %s", hd.dn.s());
    `OBJ("15", g.m) `OBJ("16", g.n) `OBJ("17", g.o) `OBJ("18", t.m) `OBJ("19", t.n)
    `VAL(v.a.a) `VAL(v.a.b) `VAL(v.b.a) `VAL(v.b.b)
    $finish;
  end
endmodule
