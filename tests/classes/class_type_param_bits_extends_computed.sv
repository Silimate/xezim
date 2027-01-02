// `extends` through a typedef of a nested class with a computed argument.
class item #(type T = logic [2:0]);
  function int cut(T x); return x; endfunction
endclass
class outer #(int W = 6);
  class inner #(int K = 3, string S = "none");
    item #(logic [K-1:0]) k;
    function string s(int x);
      k = new;
      return $sformatf("%0d W=%0d K=%0d %s", k.cut(x), W, K, S);
    endfunction
  endclass
  typedef inner #(.K(W-4), .S("q")) by_name;
  typedef inner #(W-4, "q") by_order;
  typedef inner #(.S("a,b")) text_only;
  class a extends by_name; endclass
  class b extends by_order; endclass
  class c extends text_only; endclass
  class d extends inner #(.K(W-4), .S("q")); endclass
endclass
module top;
  outer #(9)::a a;
  outer #(9)::b b;
  outer #(9)::c c;
  outer #(9)::d d;
  initial begin
    a = new; b = new; c = new; d = new;
    $display("T|by name %s", a.s(100));
    $display("T|by order %s", b.s(100));
    $display("T|text only %s", c.s(100));
    $display("T|direct %s", d.s(100));
  end
endmodule
