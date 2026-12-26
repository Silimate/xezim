// §8.25, §23.9, §26.3: packed ranges sized by `$bits` of a type of the class
// and by a constant or a function around it. `M`, `K` and `mx` are constants
// of other instances and blocks too.
package common;
  localparam int K = 3;
  localparam int J = 9;
  typedef enum int {RED = 2, BLUE = 7} color_t;
  function automatic int plus1(int x);
    return x + 1;
  endfunction
endpackage

package two;
  localparam int K = 8;
endpackage

package deep;
  import common::*;
  class cfg #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+BLUE-1:0] p;
  endclass
endpackage

import common::K;
localparam int J = 2;

class unit_c #(int W = 4);
  typedef logic [W-1:0] w_t;
  logic [$bits(w_t)+K-1:0] p;
  logic [$bits(w_t)+J-1:0] q;
endclass

module leaf #(int M = 2, int K = 12, int J = 11, int mx = 6) ();
endmodule

module sub #(int M = 3);
  import common::*;
  typedef struct packed {byte a; byte b;} pair_t;
  localparam pair_t PAIR = '{a: 8'd3, b: 8'd6};
  localparam int LIST [2] = '{4, 5};
  leaf #(9) u ();
  if (1) begin : other
    localparam int M = 10;
  end
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+M-1:0] own;
    logic [$bits(w_t)+K-1:0] imported;
    logic [$bits(w_t)+RED-1:0] member;
    logic [$bits(w_t)+PAIR.b-1:0] field;
    logic [$bits(w_t)+LIST[1]-1:0] element;
    logic [$bits(w_t)+PAIR[1]-1:0] one_bit;
  endclass
  if (1) begin : blk
    localparam int N = M + 1;
    leaf #(9) v ();
    class inner #(int W = 4);
      typedef logic [W-1:0] w_t;
      logic [$bits(w_t)+N-1:0] p;
    endclass
    inner #(12) c;
  end
  box #(12) a;
  box b;
  initial begin
    a = new;
    b = new;
    blk.c = new;
    #M $display("T|instance %0d %0d", $bits(a.own), $bits(b.own));
    $display("T|import %0d %0d", $bits(a.imported), $bits(b.imported));
    $display("T|enum %0d %0d", $bits(a.member), $bits(b.member));
    $display("T|field %0d %0d", $bits(a.field), $bits(b.field));
    $display("T|element %0d %0d", $bits(a.element), $bits(b.element));
    $display("T|bit %0d %0d", $bits(a.one_bit), $bits(b.one_bit));
    a.own = '1;
    blk.c.p = '1;
    $display("T|ones %0d", $countones(a.own));
    $display("T|block %0d", $countones(blk.c.p));
  end
endmodule

module wild;
  import two::*;
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+K-1:0] p;
    logic [$bits(w_t)+J-1:0] q;
  endclass
  box #(12) a;
  initial begin
    a = new;
    a.p = '1;
    a.q = '1;
    #20 $display("T|wildcard %0d %0d", $countones(a.p), $countones(a.q));
  end
endmodule

module top;
  import common::*;
  localparam int M = 5;
  function automatic int mx(int a, int b);
    return a > b ? a : b;
  endfunction
  leaf #(9) u ();
  sub #(6) s ();
  sub t ();
  wild w ();
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    typedef logic [2:0] v_t;
    logic [plus1($bits(w_t))-1:0] p;
    logic [mx($bits(w_t), $bits(v_t))-1:0] q;
    logic [$bits(w_t)+M-1:0] r;
  endclass
  box #(12) a;
  unit_c #(12) c;
  deep::cfg #(12) d;
  initial begin
    a = new;
    c = new;
    d = new;
    a.p = '1;
    a.q = '1;
    a.r = '1;
    c.p = '1;
    c.q = '1;
    d.p = '1;
    $display("T|function %0d %0d", $countones(a.p), $countones(a.q));
    $display("T|top %0d", $countones(a.r));
    $display("T|unit %0d %0d", $countones(c.p), $countones(c.q));
    $display("T|package %0d", $countones(d.p));
  end
endmodule
