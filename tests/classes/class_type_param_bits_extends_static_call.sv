// The arguments of `extends` are a call of a static method and a
// concatenation of strings.
class math;
  static function int twice(int x); return x + x; endfunction
endclass
class item #(type T = logic [2:0]);
  function int cut(int x); T l; l = x; return l; endfunction
endclass
class base #(int K = 3, string S = "none");
  item #(logic [K-1:0]) one;
  logic [K-1:0] own;
  function string show();
    one = new;
    own = 200;
    return $sformatf("%0d %0d K=%0d S=%s", one.cut(200), own, K, S);
  endfunction
endclass
class plain extends base #(math::twice(4), {"a", "b"}); endclass
class outer #(int W = 6);
  class inner #(int K = 3, string S = "none");
    static int made;
    item #(logic [K-1:0]) one;
    function new(); made++; endfunction
    function string show();
      one = new;
      return $sformatf("%0d W=%0d K=%0d S=%s made %0d", one.cut(200), W, K, S, made);
    endfunction
  endclass
  typedef inner #(.S({"a", "b"}), .K(math::twice(4))) named_t;
  class direct extends inner #(math::twice(W)); endclass
  class named extends named_t; endclass
  class default_k extends inner; endclass
endclass
module top;
  plain a;
  outer #(8)::direct b;
  outer #(8)::named c;
  outer #(8)::default_k d;
  initial begin
    a = new; d = new; b = new; c = new;
    $display("T|plain %s", a.show());
    $display("T|direct %s", b.show());
    $display("T|named %s", c.show());
    $display("T|default %s", d.show());
  end
endmodule
