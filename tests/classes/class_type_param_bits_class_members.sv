// §8.23, §8.25: bounds of a class argument with constants of a class that has arguments.
class holder #(type T = logic [3:0]);
  T v;
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

class sizes #(int A = 1);
  localparam int N = A * 2;
  typedef logic [A-1:0] t;
  typedef enum int {FIRST = 8, SECOND} label_t;
endclass

module sub;
  localparam logic [4:1] K = 4'b1011;
  localparam int P = 8;
  localparam int LITERAL = sizes #(8)::N;
  localparam int NAMED = sizes #(P)::N;
  localparam int BITS = $bits(sizes #(8)::t);
  localparam int OFFSET = sizes #(K[2:1])::N;
  localparam int LABEL = sizes #(P)::SECOND;

  class members #(int W = 3);
    holder #(logic [LITERAL + W - 1:0]) h0 = new;
    holder #(logic [NAMED + W - 1:0]) h1 = new;
    holder #(logic [BITS + W - 1:0]) h2 = new;
    holder #(logic [LABEL + W:0]) h3 = new;
    function void show();
      $display("T|%0d %0d %0d %0d %0d", W, $bits(h0.v), $bits(h1.v), $bits(h2.v),
               h3.keeps(W + 10));
    endfunction
  endclass

  class offsets #(int W = 3);
    holder #(logic [OFFSET + W:0]) h0 = new;
    function void show();
      $display("T|%0d offset %0d", W, h0.keeps(W + 7));
    endfunction
  endclass

  members m0 = new;
  members #(9) m1 = new;
  offsets o0 = new;
  offsets #(9) o1 = new;
  initial begin
    #1 m0.show();
    m1.show();
    o0.show();
    o1.show();
  end
endmodule

module top;
  sub s ();
endmodule
