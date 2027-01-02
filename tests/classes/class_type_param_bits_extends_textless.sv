// `extends` through a typedef with an argument that has no text: the class
// still passes the parameters of the outer class on.
class item #(type T = logic [2:0]);
  function int cut(T x); return x; endfunction
endclass
package pk;
  function automatic int twice(int x); return 2 * x; endfunction
endpackage
class outer #(int W = 4);
  class inner #(int K = 3, string S = "none");
    item #(logic [W-1:0]) one;
    function int cut(int x); one = new; return one.cut(x); endfunction
  endclass
  typedef inner #($clog2(W)) by_system_call;
  typedef inner #(pk::twice(W)) by_call;
  typedef inner #(.S({"a", "b"})) by_name;
  typedef inner #(5, {"a", "b"}) by_order;
  class c1 extends by_system_call; endclass
  class c2 extends by_call; endclass
  class c3 extends by_name; endclass
  class c4 extends by_order; endclass
endclass
module top;
  outer #(8)::c1 a;
  outer #(8)::c2 b;
  outer #(8)::c3 c;
  outer #(8)::c4 d;
  initial begin
    a = new; b = new; c = new; d = new;
    $display("T|system call %0d", a.cut(1000));
    $display("T|call %0d", b.cut(1000));
    $display("T|by name %0d", c.cut(1000));
    $display("T|by order %0d K=%0d", d.cut(1000), d.K);
  end
endmodule
