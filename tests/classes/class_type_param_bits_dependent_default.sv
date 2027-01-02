class A #(int W = 8, type T = logic [W-1:0], type U = T);
  T p, i [3], q [$];
  U u;
  logic [$bits(U)*2-1:0] w;
  function void f(int b);
    T l;
    p = b; u = b; i[1] = b; q.push_back(b); w = b; l = b;
    $display("T|%0d %0d %0d %0d %0d %0d | %0d %0d %0d", p, u, i[1], q[0], w, l, $bits(T), $bits(U), $bits(i[1]));
  endfunction
  function T g(int x); return x + 1; endfunction
  function U h(int x); return x + 2; endfunction
endclass
class D #(int V = 5) extends A #(V + 1); endclass
class H #(int V = 5); A #(V) a; function new(); a = new; endfunction endclass
module top;
  A #() a; A #(6) a6; A #(8, int) ai; A #(5, logic signed [3:0]) a4; D d; H #(3) h;
  initial begin
    a = new; a6 = new; ai = new; a4 = new; d = new; h = new;
    a.f(300); a6.f(300); ai.f(300); a4.f(300); d.f(300); h.a.f(300);
    $display("T|%0d %0d %0d %0d %0d %0d", a.g(300), a6.g(300), ai.g(300), a4.g(300), d.g(300), h.a.g(300));
    $display("T|%0d %0d %0d %0d %0d %0d", a.h(300), a6.h(300), ai.h(300), a4.h(300), d.h(300), h.a.h(300));
  end
endmodule
