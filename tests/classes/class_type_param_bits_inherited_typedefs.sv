class C #(type T = byte, int W = 3);
  typedef logic [$bits(T)*2-1:0] w_t;
  typedef struct packed { T a; logic [$bits(T):0] b; } s_t;
  typedef logic [$bits(w_t)+W-1:0] x_t;
  virtual function logic [$bits(w_t)-1:0] v(logic [$bits(w_t)-1:0] a); return ~a; endfunction
  function int k(); return $bits(w_t); endfunction
endclass
class D #(type X = byte) extends C #(X);
  logic [$bits(w_t)-1:0] p;
  static logic [$bits(x_t)-1:0] st;
  virtual function logic [$bits(w_t)-1:0] v(logic [$bits(w_t)-1:0] a); return a; endfunction
  function logic [$bits(s_t)-1:0] s(logic [$bits(s_t)-1:0] a); return a; endfunction
  function logic [$bits(x_t):1] x(logic [$bits(x_t):1] a); return a; endfunction
  function int l(); logic [$bits(w_t)-1:0] q; return $bits(q); endfunction
  function int l2(); w_t q; return $bits(q); endfunction
  static function logic [$bits(x_t)-1:0] g(longint a); st = a; return st; endfunction
endclass
// The same class under a name that sorts before its base's.
class A #(type X = byte) extends C #(X, 5);
  logic [$bits(w_t)-1:0] p;
  virtual function logic [$bits(w_t)-1:0] v(logic [$bits(w_t)-1:0] a); return super.v(a); endfunction
  function int l(); logic [$bits(x_t)-1:0] q; return $bits(q); endfunction
endclass
class E extends C #(shortint);
  logic [$bits(w_t)-1:0] p;
  virtual function logic [$bits(w_t)-1:0] v(logic [$bits(w_t)-1:0] a); return a; endfunction
  function int l(); logic [$bits(w_t)-1:0] q; return $bits(q); endfunction
endclass
class G extends D #(logic [6:0]);
  function int l3(); logic [$bits(w_t)*2:0] q; return $bits(q); endfunction
endclass
class F #(type T = byte) extends C #(T);
  virtual function logic [$bits(w_t)-1:0] v(logic [$bits(w_t)-1:0] a); return super.v(a); endfunction
  function int l(); logic [$bits(w_t)-1:0] q; return $bits(q); endfunction
endclass
module top;
  localparam longint N = 64'h123456789abcdef0;
  D #(shortint) d; D #(logic [4:0]) d5; A #(shortint) a; A a0; E e; F #(logic [4:0]) f; G g;
  initial begin
    d = new; d5 = new; a = new; a0 = new; e = new; f = new; g = new;
    d.p = N; d5.p = N; a.p = N; a0.p = N; e.p = N;
    $display("T|%h %h %h %h %h", d.p, d5.p, a.p, a0.p, e.p);
    repeat (2) begin
      $display("T|%h %h %h %0d %0d %0d", d.v(N), d.s(N), d.x(N), d.l(), d.l2(), d.k());
      $display("T|%h %h %h %0d %0d %0d", d5.v(N), d5.s(N), d5.x(N), d5.l(), d5.l2(), d5.k());
      $display("T|%h %0d %h %0d", a.v(N), a.l(), a0.v(N), a0.l());
      $display("T|%h %0d %h %0d", e.v(N), e.l(), f.v(N), f.l());
      $display("T|%h %0d %0d", g.v(N), g.l(), g.l3());
      $display("T|%h %h", D #(shortint)::g(N), D #(logic [4:0])::g(N));
    end
  end
endmodule
