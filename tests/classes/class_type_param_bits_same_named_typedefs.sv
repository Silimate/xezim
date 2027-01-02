// Two classes, and the module, declare a type of the same name.
module top;
  typedef logic [2:0] w_t;
  class A #(type T = byte);
    typedef logic [$bits(T)*2-1:0] w_t;
    typedef struct packed { w_t a; T b; } s_t;
    w_t p; logic [$bits(w_t):0] q;
    function int f(); logic [$bits(w_t)-1:0] x; w_t y; s_t z; return $bits(x) * 1000000 + $bits(y) * 1000 + $bits(z); endfunction
    static function int g(); logic [$bits(w_t)-1:0] x; w_t y; return $bits(x) * 1000 + $bits(y); endfunction
    function int h(); return $bits(w_t); endfunction
  endclass
  class B #(type T = byte);
    typedef logic [$bits(T):0] w_t;
    typedef struct packed { w_t a; T b; } s_t;
    w_t p; logic [$bits(w_t):0] q;
    function int f(); logic [$bits(w_t)-1:0] x; w_t y; s_t z; return $bits(x) * 1000000 + $bits(y) * 1000 + $bits(z); endfunction
    static function int g(); logic [$bits(w_t)-1:0] x; w_t y; return $bits(x) * 1000 + $bits(y); endfunction
    function int h(); return $bits(w_t); endfunction
  endclass
  class V #(int W = 3);
    typedef logic [W-1:0] w_t;
    w_t p;
    function int h(); return $bits(w_t); endfunction
  endclass
  class C #(type T = byte);
    logic [$bits(T)-1:0] p;
    function int k(); return $bits(T); endfunction
    static function int s(); logic [$bits(T)-1:0] x; return $bits(x); endfunction
  endclass
  A #(int) a; A #(logic [4:0]) a1; B #(int) b; B #(logic [4:0]) b1; V #(6) v;
  C #(A #(int)::w_t) c0; C #(B #(int)::w_t) c1; C #(V #(6)::w_t) c2; C #(w_t) c3;
  initial begin
    a = new; a1 = new; b = new; b1 = new; v = new; c0 = new; c1 = new; c2 = new; c3 = new;
    $display("T|%0d %0d %0d %0d %0d", $bits(a.p), $bits(a.q), a.f(), A #(int)::g(), a.h());
    $display("T|%0d %0d %0d %0d %0d", $bits(a1.p), $bits(a1.q), a1.f(), A #(logic [4:0])::g(), a1.h());
    $display("T|%0d %0d %0d %0d %0d", $bits(b.p), $bits(b.q), b.f(), B #(int)::g(), b.h());
    $display("T|%0d %0d %0d %0d %0d", $bits(b1.p), $bits(b1.q), b1.f(), B #(logic [4:0])::g(), b1.h());
    $display("T|%0d %0d", $bits(v.p), v.h());
    $display("T|%0d %0d %0d", $bits(c0.p), c0.k(), C #(A #(int)::w_t)::s());
    $display("T|%0d %0d %0d", $bits(c1.p), c1.k(), C #(B #(int)::w_t)::s());
    $display("T|%0d %0d %0d", $bits(c2.p), c2.k(), C #(V #(6)::w_t)::s());
    $display("T|%0d %0d %0d", $bits(c3.p), c3.k(), C #(w_t)::s());
  end
endmodule
