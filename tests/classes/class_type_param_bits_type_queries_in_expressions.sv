package pk; class Q #(type T = byte); typedef logic [$bits(T)*2-1:0] w_t; typedef T [1:0] v_t; endclass endpackage
class Q #(type T = byte); typedef logic [$bits(T)*2-1:0] w_t; typedef T t_t; endclass
class V #(int W = 3); typedef logic [W-1:0] w_t; endclass
class C #(type T = byte);
  typedef struct packed { T a; logic [2:0] b; } s_t;
  typedef logic [$bits(T)*2-1:0] w_t;
  rand int a, b, c, d;
  constraint cc { a == $bits(T); b == $bits(s_t); c == $bits(w_t); d == $bits(logic [$bits(T)+1:0]); }
  function void show(string s); int r; r = randomize(); $display("T|%s %0d %0d %0d %0d %0d", s, r, a, b, c, d); endfunction
  function int k(); return $bits(T); endfunction
  function string e(); return $sformatf("%0d %0d %0d", $bits(w_t), $bits(s_t), $bits(logic [$bits(w_t):0])); endfunction
  static function int st(); return $bits(T); endfunction
endclass
class E extends C #(shortint); function int d(); return $bits(w_t) * 100 + $bits(s_t); endfunction endclass
module top;
  C #(int) x; C #(logic [4:0]) y; E e; C #() z;
  C #(pk::Q #(int)::w_t) q0; C #(Q #(int)::w_t) q1; C #(V #(7)::w_t) q3;
  initial begin
    x = new; y = new; e = new; z = new; q0 = new; q1 = new; q3 = new;
    x.show("x"); y.show("y"); e.show("e"); z.show("z");
    $display("T|%s, %s, %s, %s, %0d", x.e(), y.e(), e.e(), z.e(), e.d());
    $display("T|q0 %0d %0d", q0.k(), C #(pk::Q #(int)::w_t)::st());
    $display("T|q1 %0d %0d", q1.k(), C #(Q #(int)::w_t)::st());
    $display("T|q3 %0d %0d", q3.k(), C #(V #(7)::w_t)::st());
  end
endmodule
