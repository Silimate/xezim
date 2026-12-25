// §26.3, §26.6: packed ranges sized by `$bits` of a type of the class and by a
// constant, in packages that import each other or themselves. A constant that
// an imported package only imports is not visible.
localparam int U = 6;
localparam int V = 7;

package ring_b;
  import ring_a::*;
  localparam int B = 2;
endpackage

package ring_a;
  import ring_b::*;
  class cfg #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+U-1:0] p;
    logic [$bits(w_t)+B-1:0] q;
  endclass
endpackage

package three_b;
  import three_c::*;
  export *::*;
endpackage

package three_c;
  import three_a::*;
  export *::*;
  localparam int V = 9;
endpackage

package three_a;
  import three_b::*;
  export *::*;
  class cfg #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+U-1:0] p;
    logic [$bits(w_t)+V-1:0] q;
  endclass
endpackage

package alone;
  import alone::*;
  export alone::*;
  class cfg #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+U-1:0] p;
    logic [$bits(w_t)+V-1:0] q;
  endclass
endpackage

package inner;
  localparam int U = 10;
  localparam int V = 11;
endpackage

package outer;
  import inner::*;
  export inner::V;
  localparam int L = V;
endpackage

package user;
  import outer::*;
  class cfg #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+U-1:0] p;
    logic [$bits(w_t)+V-1:0] q;
  endclass
endpackage

module top;
  ring_a::cfg #(12) a;
  three_a::cfg #(12) b;
  alone::cfg #(12) c;
  user::cfg #(12) d;
  initial begin
    a = new;
    b = new;
    c = new;
    d = new;
    a.p = '1;
    a.q = '1;
    b.p = '1;
    b.q = '1;
    c.p = '1;
    c.q = '1;
    d.p = '1;
    d.q = '1;
    $display("T|two %0d %0d", $countones(a.p), $countones(a.q));
    $display("T|three %0d %0d", $countones(b.p), $countones(b.q));
    $display("T|itself %0d %0d", $countones(c.p), $countones(c.q));
    $display("T|exported %0d %0d", $countones(d.p), $countones(d.q));
  end
endmodule
