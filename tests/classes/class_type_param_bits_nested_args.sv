// §8.25: the value of an argument inside a type argument, a call or a concatenation, is that of
// the code that writes it, wherever the type is handed on: `user`, too, has an own `W`.
package pk;
  function automatic int f(int x); return x + 1; endfunction
  class box #(int W = 6, string A = "q");
    logic [W-1:0] v;
    function string w(); v = '1; return $sformatf("%0d%s", $countones(v), A); endfunction
  endclass
  class holds #(type T = box #(6), int N = 1);
    T t = new;
    function string w(); return t.w(); endfunction
  endclass
  class user #(type T = box #(6), int W = 4);
    holds #(T, W + 1) x = new; holds #(T, f(W)) y;
    function new(); y = new; endfunction
    function string w(); holds #(T, f(W)) l = new; return {x.w(), " ", y.w(), " ", l.w()}; endfunction
  endclass
  class writer #(int W = 3, string P = "p");
    user #(box #(f(W)), W * 2) a = new;
    user #(box #({1'b1, 2'(W)}), W * 2) b;
    user #(box #(W, {P, "z"}), W * 2) c = new;
    user #(box #(.A({2{P}}), .W(f(f(W)))), W * 2) d = new;
    function new(); b = new; endfunction
    function string w(); user #(holds #(box #(f(W))), W * 2) l = new; return $sformatf("%s | %s | %s | %s | %s", a.w(), b.w(), c.w(), d.w(), l.w()); endfunction
  endclass
endpackage
module sub #(int W = 3);
  import pk::*;
  user #(box #(f(W)), W * 2) a; user #(box #({1'b1, 2'(W)}), W * 2) b; holds #(box #(f(W)), W) c;
  initial begin a = new; b = new; c = new; #W $display("T|module %0d: %s | %s | %s", W, a.w(), b.w(), c.w()); end
endmodule
module top;
  pk::writer #(3) x; pk::writer #(5, "r") y; sub #(4) s4(); sub #(9) s9();
  initial begin x = new; y = new; $display("T|class 3: %s", x.w()); $display("T|class 5: %s", y.w()); end
endmodule
