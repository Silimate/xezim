module top;
  class A #(type T = byte, int W = 3);
    typedef logic [$bits(T)*2-1:0] w_t;
    typedef logic [W-1:0] v_t;
    typedef struct packed { w_t a; T b; } s_t;
    typedef struct packed { v_t a; logic b; } u_t;
    typedef struct packed { T a; logic [$bits(T):0] b; } r_t;
    s_t ps; u_t pu; r_t pr;
    function void f(); s_t z; u_t y; r_t x; z = '1; y = '1; x = '1; $display("T|%0d %0d %0d %0d %0d %0d", $bits(z), $countones(z), $bits(y), $countones(y), $bits(x), $countones(x)); endfunction
    function int g(); s_t z; u_t y; r_t x; z = '1; y = '1; x = '1; return $countones(z) * 10000 + $countones(y) * 100 + $countones(x); endfunction
    function int h(); s_t z; z = '0; z.a = '1; return $countones(z); endfunction
    static function int s(); s_t z; u_t y; r_t x; z = '1; y = '1; x = '1; return $countones(z) * 10000 + $countones(y) * 100 + $countones(x); endfunction
  endclass
  A #(int, 5) a; A #(logic [4:0], 7) b;
  initial begin
    a = new; b = new; a.f(); b.f(); $display("T|%0d %0d", a.g(), b.g());  $display("T|%0d %0d", a.h(), b.h());
    $display("T|%0d %0d", A #(int, 5)::s(), A #(logic [4:0], 7)::s());
    a.ps = '1; a.pu = '1; a.pr = '1; $display("T|%0d %0d %0d", $bits(a.ps), $bits(a.pu), $bits(a.pr)); $display("T|%0d %0d %0d", $countones(a.ps), $countones(a.pu), $countones(a.pr));
  end
endmodule
