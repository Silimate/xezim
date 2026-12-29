// The arguments of a nested class whose outer class is a typedef: those of the typedef are
// written where it is, the others where the variable is.
class P #(int W = 4);
  class In #(int V = 2, type T = byte);
    logic [V-1:0] inner;
    logic [W-1:0] outer;
    T of_type;
    function string show();
      inner = '1; outer = '1;
      return $sformatf("%0d %0d %0d", $countones(inner), $countones(outer), $bits(T));
    endfunction
  endclass
  class Same #(int V = 2, int W = 3);
    logic [V-1:0] a;
    logic [W-1:0] b;
    function string show(); a = '1; b = '1; return $sformatf("%0d %0d", $countones(a), $countones(b)); endfunction
  endclass
endclass
package pk;
  localparam int N = 12;
  typedef P #(N) pk_outer_t;
endpackage
import pk::pk_outer_t;
module child #(int N = 5);
  typedef P #(N + 1) outer_t;
  outer_t::In #(N) c;
  if (1) begin : g
    localparam int N = 9;
    outer_t::In #(N, logic [N:0]) c;
    pk_outer_t::In #(N) d;
  end
  initial begin
    c = new; g.c = new; g.d = new;
    #N $display("T|child %s, %s, %s", c.show(), g.c.show(), g.d.show());
  end
endmodule
module top;
  localparam int N = 7;
  pk_outer_t::In #(N) a;
  pk_outer_t::In #(.T(logic [N-1:0]), .V(N + 1)) b;
  pk_outer_t::Same #(N, N + 2) s;
  child #(6) c6 ();
  child c5 ();
  initial begin
    a = new; b = new; s = new;
    $display("T|top %s, %s, %s", a.show(), b.show(), s.show());
  end
endmodule
