// `extends` through a typedef of a class nested in the same one.
class item #(type T = logic [2:0]);
  function int cut(T x); return x; endfunction
endclass
class outer #(int W = 6);
  class inner #(int K = 3);
    item #(logic [W-1:0]) w;
    item #(logic [K-1:0]) k;
    function string s(int x);
      w = new; k = new;
      return $sformatf("%0d %0d W=%0d K=%0d", w.cut(x), k.cut(x), W, K);
    endfunction
  endclass
  typedef inner #(4) ordered_t;
  typedef inner #(.K(4)) named_t;
  class by_order extends ordered_t; endclass
  class by_name extends named_t; endclass
endclass
module top;
  outer #(8)::by_order o;
  outer #(8)::by_name n;
  initial begin
    o = new; n = new;
    $display("T|by order %s", o.s(100));
    $display("T|by name %s", n.s(100));
  end
endmodule
