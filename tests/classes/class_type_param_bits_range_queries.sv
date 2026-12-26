// §20.6.2, §20.7, §23.9: packed ranges sized by `$bits` of a type of the class
// and by a type query of a constant or a property. The query reads the type of
// the name, a cast (`M'(9)`) its value.
package common;
  typedef struct packed {
    byte a;
    logic [2:0] b;
  } pair_t;
  localparam logic [7:0] K = 5;
  localparam logic [0:4] UP = 3;
  localparam logic [1:0][3:0] ROWS = 8'h21;
  localparam logic signed [5:0] NEG = -3;
  localparam pair_t PAIR = '{a: 8'd3, b: 3'd6};
endpackage

module sub #(parameter logic [6:0] M = 5, parameter N = 3);
  import common::*;
  localparam int LIST [2] = '{4, 5};
  localparam logic [7:0] DOWN [3:1] = '{4, 5, 6};
  localparam int GRID [2][3:0] = '{'{1, 2, 3, 4}, '{5, 6, 7, 8}};
  localparam logic [99:0] BIG = 7;
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t)+$bits(M)-1:0] own;
    logic [$bits(w_t)+$bits(N)-1:0] unsized;
    logic [$bits(w_t)+$bits(K)-1:0] imported;
    logic [$bits(w_t)+$bits(common::K)-1:0] scoped;
    logic [$bits(w_t)+$bits(NEG)-1:0] negative;
    logic [$bits(w_t)+$bits(PAIR)-1:0] structure;
    logic [$bits(w_t)+$bits(PAIR.b)-1:0] field;
    logic [$bits(w_t)+$bits(LIST)-1:0] list;
    logic [$bits(w_t)+$bits(LIST[1])-1:0] element;
    logic [$bits(w_t)+$bits(BIG)-1:0] wide;
    logic [$bits(w_t)+$bits(type(M))-1:0] of_type;
    logic [$bits(w_t)+$bits({K, M})-1:0] joined;
    logic [$bits(w_t)+$bits(M+K)-1:0] sum;
    logic [$bits(w_t)+$bits({N{M}})-1:0] copies;
    logic [$bits(w_t)+$bits(M'(1))-1:0] size_cast;
    logic [$bits(w_t)+M'(35)-1:0] cast_value;
    logic [$bits(w_t)+$size(M)-1:0] size;
    logic [$bits(w_t)+$left(K)-1:0] left;
    logic [$bits(w_t)+$high(N)-1:0] high;
    logic [$bits(w_t)+$right(UP)-1:0] right;
    logic [$bits(w_t)+$increment(UP)-1:0] increment;
    logic [$bits(w_t)+$size(ROWS, 2)-1:0] rows;
    logic [$bits(w_t)+$dimensions(ROWS)-1:0] dimensions;
    logic [$bits(w_t)+$size(LIST)-1:0] array_size;
    logic [$bits(w_t)+$left(DOWN)-1:0] array_left;
    logic [$bits(w_t)+$size(GRID, 2)-1:0] array_row;
  endclass
  box #(12) a;
  initial begin
    a = new;
    #M $display("T|bits %0d %0d %0d %0d", $bits(a.own), $bits(a.unsized), $bits(a.imported),
                $bits(a.scoped));
    $display("T|parts %0d %0d %0d %0d", $bits(a.structure), $bits(a.field), $bits(a.list),
             $bits(a.element));
    $display("T|values %0d %0d %0d", $bits(a.negative), $bits(a.wide), $bits(a.of_type));
    $display("T|expressions %0d %0d %0d", $bits(a.joined), $bits(a.sum), $bits(a.copies));
    $display("T|casts %0d %0d", $bits(a.size_cast), $bits(a.cast_value));
    $display("T|queries %0d %0d %0d %0d %0d %0d %0d", $bits(a.size), $bits(a.left),
             $bits(a.high), $bits(a.right), $bits(a.increment), $bits(a.rows),
             $bits(a.dimensions));
    $display("T|arrays %0d %0d %0d", $bits(a.array_size), $bits(a.array_left),
             $bits(a.array_row));
    a.own = '1;
    a.structure = '1;
    a.size = '1;
    $display("T|ones %0d %0d %0d", $countones(a.own), $countones(a.structure),
             $countones(a.size));
  end
endmodule

module top;
  localparam int data = 5;
  localparam int whole = 5;
  localparam int shared = 5;
  localparam int from_base = 5;
  localparam int constant = 5;
  sub s ();
  sub #(.M(7'd9)) t ();
  class base #(int V = 2);
    logic [V-1:0] from_base;
    logic [6:0] constant;
  endclass
  class holder #(int W = 4) extends base #(9);
    typedef logic [W-1:0] w_t;
    localparam logic [5:0] constant = 2;
    logic [2:0] data;
    w_t whole;
    static logic [3:0] shared;
    logic [$bits(w_t)+$bits(data)-1:0] p;
    logic [$bits(w_t)+$bits(whole)-1:0] q;
    logic [$bits(w_t)+$bits(shared)-1:0] r;
    logic [$bits(w_t)+$bits(from_base)-1:0] s;
    logic [$bits(w_t)+$bits(constant)-1:0] t;
    logic [$bits(w_t)+$left(data)-1:0] u;
  endclass
  holder #(12) a;
  initial begin
    a = new;
    a.p = '1;
    a.q = '1;
    a.r = '1;
    a.s = '1;
    a.t = '1;
    a.u = '1;
    $display("T|properties %0d %0d %0d", $countones(a.p), $countones(a.q), $countones(a.r));
    $display("T|inherited %0d %0d", $countones(a.s), $countones(a.t));
    $display("T|left %0d", $countones(a.u));
  end
endmodule
