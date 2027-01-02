// The elements of an associative array and the members of a static packed
// struct with the type a parameter is bound to.
class item #(type T = logic [5:0]);
  T by_int [int];
  static struct packed { T a; logic [3:0] b; } ss;
  function string s(int x);
    by_int[1] = x; ss.a = x;
    return $sformatf("%0d %0d %0d", by_int[1], ss.a, $bits(ss));
  endfunction
endclass
class outer #(int W = 6);
  class inner;
    item #(logic [W-1:0]) a;
    item #(logic signed [W-1:0]) b;
    function string s(int x); a = new; b = new; return $sformatf("%s | %s", a.s(x), b.s(x)); endfunction
  endclass
endclass
module top;
  outer #(10)::inner k;
  item #(logic [9:0]) i;
  item d;
  initial begin
    k = new; i = new; d = new;
    $display("T|nested %s", k.s(1000));
    $display("T|plain %s", i.s(1000));
    $display("T|default %s", d.s(1000));
  end
endmodule
