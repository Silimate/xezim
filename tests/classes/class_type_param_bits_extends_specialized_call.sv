// The arguments of `extends` call static methods of specialized classes. Each
// name in them is the one that the class sees, not a caller's (§23.9).
class word #(type T = logic [2:0]);
  function int keep(int i); T v; v = i; return int'(v); endfunction
endclass
class base #(int N = 1);
  word #(logic [N-1:0]) w;
  function new(); w = new; endfunction
  function string show(); return $sformatf("%0d %0d", N, w.keep(2147483647)); endfunction
endclass
class math #(int A = 2, int B = 1);
  static function int sum(); return A * 2 + B - 1; endfunction
  static function int times(int k); return A * k; endfunction
endclass
class size #(type T = bit);
  static function int bits(); return $bits(T); endfunction
endclass
localparam int W = 7;
typedef logic [8:0] nine_t;
function automatic int more(int x); return x + 2; endfunction
class literal extends base #(math #(4)::sum()); endclass
class with_term extends base #(math #(4)::times(3) + 1); endclass
class defaults extends base #(math #()::sum()); endclass
class by_name extends base #(math #(.B(3), .A(5))::sum()); endclass
class constant extends base #(math #(W + 1)::sum()); endclass
class of_vector extends base #(size #(logic [W-1:0])::bits()); endclass
class of_typedef extends base #(size #(nine_t)::bits()); endclass
class of_function extends base #(math #(more(3))::sum()); endclass
class own #(int Q = 3) extends base #(math #(Q)::sum()); endclass
class own_named #(int A = 3) extends base #(.N(math #(.A(A))::times(A))); endclass
module child #(parameter int W = 4);
  class constant extends base #(math #(W)::sum()); endclass
  function automatic void show();
    constant c = new;
    $display("T|child %s", c.show());
  endfunction
endmodule
module top;
  child #(3) c3 ();
  child #(6) c6 ();
  literal a;
  with_term b;
  defaults c;
  by_name d;
  constant e;
  of_vector f;
  of_typedef g;
  of_function h;
  own i;
  own #(7) j;
  own_named #(4) k;
  function automatic void build();
    a = new; b = new; c = new; d = new; e = new; f = new;
    g = new; h = new; i = new; j = new; k = new;
  endfunction
  function automatic void hides();
    int W = 2, A = 9, B = 9, Q = 9, N = 9;
    a = new; b = new; c = new; d = new; e = new; f = new;
    g = new; h = new; i = new; j = new; k = new;
    if (W + A + B + Q + N != 38) $display("T|locals changed");
  endfunction
  function automatic void show();
    $display("T|%s, %s, %s, %s", a.show(), b.show(), c.show(), d.show());
    $display("T|%s, %s, %s, %s", e.show(), f.show(), g.show(), h.show());
    $display("T|%s, %s, %s", i.show(), j.show(), k.show());
  endfunction
  initial begin
    build();
    show();
    hides();
    show();
    c3.show();
    c6.show();
  end
endmodule
