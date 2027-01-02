package pk;
  typedef enum logic [4:0] {P0, P1, P2} pen_t; typedef logic [12:0] pv_t; typedef struct packed { logic [2:0] a; pv_t b; } ps_t;
  class Q #(type T = byte); typedef logic [$bits(T)*2-1:0] w_t; logic [$bits(T)-1:0] p; function int f(); logic [$bits(T)*2-1:0] q; return $bits(q); endfunction endclass
endpackage
module top;
  class C #(type T = byte);
    localparam int LW = $bits(T);
    logic [$bits(T)-1:0] p;
    function int l(); return LW; endfunction
    function int d(); logic [$bits(T)*2-1:0] q; return $bits(q); endfunction
    static function int s(); logic [$bits(T)*2-1:0] q; return $bits(q); endfunction
  endclass
  class D #(type T = byte) extends C #(T); function int e(); return $bits(p) * 100 + LW; endfunction endclass
  class H #(type T = byte); C #(T) h0; C #(pk::pen_t) h1; C #(.T(pk::ps_t)) h2; function new(); h0 = new; h1 = new; h2 = new; endfunction endclass
  class X extends C #(pk::pv_t); endclass
  class N; typedef logic [8:0] nt; endclass
  C #(pk::pen_t) a; C #(pk::pv_t) b; C #(pk::ps_t) c; D #(pk::pv_t) d; pk::Q #(pk::ps_t) q; C #(N::nt) n; pk::Q #(pk::pen_t) q1;
  C #(pk::Q #(int)::w_t) w; H #(pk::pv_t) h; X x;
  initial begin
    a = new; b = new; c = new; d = new; q = new; n = new; q1 = new; w = new; h = new; x = new;
    $display("T|%0d %0d %0d %0d", $bits(a.p), a.l(), a.d(), C #(pk::pen_t)::s());
    $display("T|%0d %0d %0d %0d", $bits(b.p), b.l(), b.d(), C #(pk::pv_t)::s());
    $display("T|%0d %0d %0d %0d", $bits(c.p), c.l(), c.d(), C #(pk::ps_t)::s());
    $display("T|%0d %0d %0d %0d", $bits(d.p), d.l(), d.d(), d.e());
    $display("T|%0d %0d %0d %0d", $bits(q.p), q.f(), $bits(q1.p), q1.f());
    $display("T|%0d %0d %0d %0d", $bits(n.p), n.l(), n.d(), C #(N::nt)::s());
    $display("T|%0d %0d %0d %0d", $bits(w.p), w.l(), w.d(), C #(pk::Q #(int)::w_t)::s());
    $display("T|%0d %0d %0d %0d %0d %0d", $bits(h.h0.p), h.h0.l(), $bits(h.h1.p), h.h1.d(), $bits(h.h2.p), h.h2.l());
    $display("T|%0d %0d %0d", $bits(x.p), x.l(), x.d());
  end
endmodule
