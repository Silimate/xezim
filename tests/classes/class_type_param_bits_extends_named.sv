// `extends` with named arguments that have no text (a call, a concatenation):
// each keeps its name, through a typedef as in a direct clause.
class item #(type T = logic [2:0]);
  function int cut(int x); T l; l = x; return l; endfunction
endclass
package pk;
  function automatic int twice(int x); return 2 * x; endfunction
endpackage
class outer #(int W = 6);
  class inner #(int K = 3, int J = 4, string S = "none");
    item #(logic [K-1:0]) k;
    item #(logic [J-1:0]) j;
    function string show();
      k = new; j = new;
      return $sformatf("%0d %0d W=%0d K=%0d J=%0d S=%s", k.cut(200), j.cut(200), W, K, J, S);
    endfunction
  endclass
  typedef inner #(.K(pk::twice(4))) only_t;
  typedef inner #(.K(pk::twice(W)), .J(9), .S("z")) first_t;
  typedef inner #(.J(9), .K($clog2(W * 32))) last_t;
  class only extends only_t; endclass
  class first extends first_t; endclass
  class last extends last_t; endclass
  class direct extends inner #(.K(pk::twice(W)), .J(9), .S("z")); endclass
endclass
module top;
  outer #(8)::only a;
  outer #(8)::first b;
  outer #(8)::last c;
  outer #(8)::direct d;
  initial begin
    a = new; b = new; c = new; d = new;
    $display("T|only %s", a.show());
    $display("T|first %s", b.show());
    $display("T|last %s", c.show());
    $display("T|direct %s", d.show());
  end
endmodule
