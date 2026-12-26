// `extends` between two classes nested in one with a parameter: the argument
// is for the base's own parameter, and the outer one keeps its value.
class item #(type T = logic [5:0]);
  function int cut(T x); return x; endfunction
endclass
class outer #(int W = 6);
  class inner #(int K = 3);
    item #(logic [W-1:0]) by_w;
    item #(logic [K-1:0]) by_k;
    function string s(int x);
      by_w = new; by_k = new;
      return $sformatf("%0d %0d W=%0d K=%0d", by_w.cut(x), by_k.cut(x), W, K);
    endfunction
  endclass
  class no_args extends inner; endclass
  class literal extends inner #(5); endclass
  class passed #(int J = 5) extends inner #(J); endclass
  class two_up #(int J = 4) extends passed #(J+3); endclass
  class by_name #(int J = 4) extends inner #(.K(J)); endclass
endclass
class user;
  outer #(8)::inner #(4) a;
  outer #(8)::no_args b;
  outer #(8)::literal c;
  outer #(8)::passed #(4) d;
  outer #(8)::two_up #(4) e;
  outer #(8)::by_name #(5) f;
  function void s(int x);
    a = new; b = new; c = new; d = new; e = new; f = new;
    $display("T|inner %s", a.s(x));
    $display("T|no args %s", b.s(x));
    $display("T|literal %s", c.s(x));
    $display("T|passed %s", d.s(x));
    $display("T|two up %s", e.s(x));
    $display("T|by name %s", f.s(x));
  endfunction
endclass
module top;
  user u;
  initial begin u = new; u.s(200); u.s(1000); end
endmodule
