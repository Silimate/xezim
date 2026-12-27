// §6.20.4, §8.25: a constant that a class and its base both declare, read first in a loop of a class that extends
// `C #(16)`, by name or through its type parameter, and then in one of C: both see the value of `C #(16)`
package pkg;
  class A #(int W = 4);
    localparam int J = W + 64;
    localparam string S = "a";
  endclass
  class C #(int W = 7, string N = "c") extends A #(10);
    localparam int J = W * 3 + 70;
    localparam string S = {N, "_s"};
    localparam logic [W-1:0] ONES = '1;
    localparam int K = 5;
    function int sum(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction
    static function int fixed(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  class none; endclass
  class own; localparam int J = 7; endclass
endpackage

module top;
  import pkg::*;
`define MINE \
    function int mine(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction \
    function string others(); string r; for (int i = 0; i < 2; i++) r = $sformatf("%s %0d %0d", S, $bits(ONES), K); return r; endfunction
  class G #(type T = none) extends T; `MINE endclass
  class D #(type T = own) extends T;
    function int mine(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  class O extends C #(18, "o"); `MINE endclass
  class M extends C #(19, "m"); endclass
  class P extends M; `MINE endclass
  class Q extends C #(); `MINE endclass
  class R #(int V = 1) extends C #(V + 20, "r"); `MINE endclass

  G #(C #(16)) g = new; D #(C #(17)) d = new; O o = new; P p = new; Q q = new; R #(3) r = new;
  initial begin
    $display("T|type %0d %0d %0d %s", g.mine(200), g.sum(200), g.fixed(200), g.others());
    $display("T|default with a constant %0d %0d %0d", d.mine(200), d.sum(200), d.fixed(200));
    $display("T|plain %0d %0d %0d %s", o.mine(200), o.sum(200), o.fixed(200), o.others());
    $display("T|two below %0d %0d %0d %s", p.mine(200), p.sum(200), p.fixed(200), p.others());
    $display("T|defaults %0d %0d %0d %s", q.mine(200), q.sum(200), q.fixed(200), q.others());
    $display("T|argument %0d %0d %0d %s", r.mine(200), r.sum(200), r.fixed(200), r.others());
    $display("T|again %0d %0d %0d %0d %0d %0d", g.mine(1), d.mine(1), o.mine(1), p.mine(1), q.mine(1), r.mine(1));
  end
endmodule
