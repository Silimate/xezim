// §8.25, §20.6.2: `$bits(T)` in an object that class code builds with an expression as another
// argument: a property, a constructor, a local, a static method, a base class, a type handed on.
package pk;
  localparam string S = "abc";
  localparam logic [7:0] V = 8'h35;
  function automatic int f(int x); return x + 1; endfunction
  class box #(type T = logic [2:0], int N = 1, string A = "q");
    logic [$bits(T)-1:0] p;
    function string w(); return $sformatf("%0d,%0d,%s", $bits(p), N, A); endfunction
  endclass
  class pair #(type B = box #(logic), int N = 1);
    B b = new;
    function string w(); return {b.w(), $sformatf("+%0d", N)}; endfunction
  endclass
  class user #(int W = 4, string P = "p");
    box #(logic [W:0], {1'b1, 2'(W)}, {W{"z"}}) a = new;
    box #(logic [W:0], f(W), {P, "d"}) b;
    box #(logic [W:0], V[5:2], {S, P}) c;
    pair #(box #(logic [W:0], W + 2), f(W)) d = new;
    function new(); b = new; endfunction
    function string set();
      box #(logic [W:0], $countones(W), {2{P}}) l = new;
      c = new;
      return {l.w(), " ", c.w()};
    endfunction
    static function string made(); box #(logic [W+1:0], f(f(W)), {P, S}) l = new; return l.w(); endfunction
  endclass
  class child #(int W = 2, string P = "c") extends box #(logic [W+2:0], f(W), {P, "e"});
    function string own(); return w(); endfunction
  endclass
  class hands #(type U = logic, int W = 3);
    box #(U, f(W), {"h", "i"}) x = new;
    pair #(box #(U, W), {2'd1, 1'(W)}) y;
    function string w(); y = new; return {x.w(), " ", y.w()}; endfunction
  endclass
  class outer #(int W = 3, string P = "o");
    user #(W + 1, {P, "w"}) x = new;
    child #(W * 2, {2{P}}) y = new;
    hands #(logic [W+3:0], f(W)) z = new;
  endclass
endpackage
module top;
  import pk::*;
  class inside_m #(int W = 4, string P = "m");
    box #(logic [W:0], {1'b1, 2'(W)}, {W{"z"}}) a = new;
    box #(logic [W:0], f(W), {P, "d"}) b;
    pair #(box #(logic [W:0], W + 2), f(W)) d = new;
    function new(); b = new; endfunction
    function string all(); box #(logic [W:0], V[5:2], {2{P}}) l = new; return {a.w(), " ", b.w(), " ", d.w(), " ", l.w()}; endfunction
  endclass
  user #(4) u4; user #(9, "r") u9; outer #(3) o3; outer #(5, "k") o5; inside_m #(4) m4; inside_m #(12, "n") m12;
  initial begin
    u4 = new; u9 = new; o3 = new; o5 = new; m4 = new; m12 = new;
    $display("T|user 4: %s %s %s %s", u4.a.w(), u4.b.w(), u4.d.w(), u4.set());
    $display("T|user 9: %s %s %s %s", u9.a.w(), u9.b.w(), u9.d.w(), u9.set());
    $display("T|static: %s %s", user #(4)::made(), user #(9, "r")::made());
    $display("T|outer 3: %s %s %s", o3.x.a.w(), o3.x.b.w(), o3.x.set());
    $display("T|outer 3: base %s handed %s", o3.y.own(), o3.z.w());
    $display("T|outer 5: %s %s %s", o5.x.a.w(), o5.x.b.w(), o5.x.set());
    $display("T|outer 5: base %s handed %s", o5.y.own(), o5.z.w());
    $display("T|module 4: %s", m4.all());
    $display("T|module 12: %s", m12.all());
  end
endmodule
