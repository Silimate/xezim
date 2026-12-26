// §8.23, §8.25: a class nested in a parameterized class has the parameters of
// the specialization it is named through.
package pk;
  class C #(type T = int);
    T v;
    function longint f(T x); return longint'(x); endfunction
    function int b(); return $bits(v); endfunction
  endclass
  // Another class with an `N` and an `M`.
  class PP #(int W = 6);
    class N; C #(logic [W-1:0]) n; endclass
    class M #(int K = 1); C #(logic [W-1:0]) n; endclass
  endclass
endpackage
import pk::C;

class P #(int W = 6, type T = byte);
  class N;
    C #(logic [W-1:0]) n; C #(logic [W:0]) q [$]; T t;
    function longint go(int x); n = new; return n.f(x); endfunction
    function longint gq(int x); q.push_back(null); q[0] = new; return q[0].f(x); endfunction
    function int wd(); return W * 100 + $bits(t); endfunction
  endclass
  class M #(int K = 2, type U = T);
    C #(logic [W+K-1:0]) n; U u;
    function longint go(int x); n = new; return n.f(x); endfunction
    function int wd(); return W * 1000 + K * 100 + $bits(u); endfunction
  endclass
  N n; M #(3) m; M m0; M #(4, bit [1:0]) mu;
  function void go(string s);
    n = new; m = new; m0 = new; mu = new;
    $display("T|%s %0d %0d %0d %0d", s, n.go(1048575), m.go(1048575), m0.go(1048575), mu.go(1048575));
    $display("T|%s %0d %0d %0d %0d", s, n.wd(), m.wd(), m0.wd(), mu.wd());
  endfunction
  static function N make(); make = new; endfunction
endclass

// A class of its own around the names, and a typedef.
class Q #(int K = 4);
  typedef P #(K + 2)::N nt;
  P #(9)::N a; P #(K)::N b; nt t; P #(K + 1)::N c [$];
  function void go();
    a = new; b = new; t = new; c.push_back(null); c[0] = new;
    $display("T|Q %0d %0d %0d %0d", a.go(1048575), b.go(1048575), t.go(1048575), c[0].go(1048575));
  endfunction
endclass

// A derived class with a parameter of the same name and another value.
class R #(int W = 5) extends P #(W + 1);
  function void rgo(); go("R"); endfunction
endclass
class B #(int W = 4);
  C #(logic [W-1:0]) c;
  function int b(); C #(logic [W:0]) l; c = new; l = new; return c.b() * 100 + l.b(); endfunction
endclass
class D #(int W = 7) extends B #(W + 1);
  function int d(); C #(logic [W-1:0]) l; l = new; return l.b(); endfunction
endclass

module sub #(int W = 12) ();
  localparam int L = W + 3;
  typedef P #(W + 2)::N ty;
  P #(W)::N hn; P #(L)::N hl; P #(.W(W + 1))::N hk; ty ht; P #(W)::N hi = new; P #(W)::N hq [$];
  initial begin
    #1 hn = new; hl = new; hk = new; ht = new; hq.push_back(null); hq[0] = new;
    $display("T|sub %0d %0d %0d %0d %0d %0d", hn.go(1048575), hl.go(1048575), hk.go(1048575), ht.go(1048575), hi.go(1048575), hq[0].go(1048575));
  end
endmodule

module top;
  P #(10)::N n; P #(9, int)::N o; P #()::N d; P #(7, bit [2:0])::N e; P #(10)::N f [2]; P #(10)::N a [string];
  P #(8) p; Q #(5) q; R #(7) r; D #(3) x; sub #(5) u ();
  initial begin
    n = new; o = new; d = new; e = new; f[1] = new; a["s"] = new;
    $display("T|top %0d %0d %0d", n.go(65535), n.gq(65535), n.wd());
    $display("T|top %0d %0d %0d %0d %0d %0d", o.go(65535), o.wd(), d.go(65535), d.wd(), e.go(65535), e.wd());
    $display("T|top %0d %0d", f[1].go(65535), a["s"].go(65535));
    p = new; p.go("P"); q = new; q.go(); r = new; r.rgo();
    x = new; $display("T|D %0d %0d", x.b(), x.d());
    n = P #(10)::make(); $display("T|make %0d", n.go(65535));
    #9 $finish;
  end
endmodule
