// §8.25, §26.3: arguments sized by the names of a package that a module or another package
// imports, where an unrelated module has constants and types with these names that select
// bits of a vector which doesn't end at 0. A value is cut to the width of the package's.
class holder #(type T = logic [2:0]);
  T v;
  function int kept();
    logic [63:0] all;
    all = 64'hffffffffffffffff;
    v = all;
    all = v;
    return $countones(all);
  endfunction
endclass

package pk;
  localparam int LAST = 9;
  typedef logic [6:0] seven_t;
endpackage

package again;
  import pk::*;
  class sized #(int W = 2);
    holder #(logic [LAST + 1:0]) h0 = new;
    holder #(logic [$bits(seven_t):0]) h1 = new;
  endclass
endpackage

module other;
  localparam logic [4:1] K = 4'b1011;
  localparam int LAST = K[2:1];
  typedef logic [K[2:1]:0] seven_t;
  seven_t s;
endmodule

module each;
  import pk::*;
  class sized #(int W = 2);
    localparam int NEXT = LAST + 1;
    holder #(logic [LAST:0]) h0 = new;
    holder #(logic [NEXT:0]) h1 = new;
    holder #(logic [$bits(seven_t):0]) h2 = new;
    holder #(logic [pk::LAST + 2:0]) h3 = new;
  endclass
  sized s = new;
  initial #1 $display("T|each %0d %0d %0d %0d", s.h0.kept(), s.h1.kept(), s.h2.kept(),
                      s.h3.kept());
endmodule

module named;
  import pk::LAST;
  import pk::seven_t;
  class sized #(int W = 2);
    holder #(logic [LAST:0]) h0 = new;
    holder #(logic [$bits(seven_t):0]) h1 = new;
  endclass
  sized s = new;
  again::sized a = new;
  initial begin
    #2 $display("T|named %0d %0d", s.h0.kept(), s.h1.kept());
    $display("T|package %0d %0d", a.h0.kept(), a.h1.kept());
  end
endmodule

module top;
  other o ();
  each e ();
  named n ();
endmodule
