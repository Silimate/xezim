// §3.12.1, §7.4.1, §13.4.3: bounds of a class argument with functions, typedefs, labels
// and variables of the compilation unit.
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

typedef struct packed {logic [3:0] x; logic [3:0] y;} pair_t;
localparam pair_t PAIR = 8'h94;
localparam int LIST [3] = '{4, 5, 6};
localparam real RATIO = 4.6;
function automatic int unit_sum(int k);
  return PAIR.y + k;
endfunction
function automatic int unit_element(int k);
  return LIST[k];
endfunction
typedef logic [unit_sum(1):0] sum_t;
typedef logic [PAIR.y:0] member_t;
typedef logic [int'(RATIO):0] rounded_t;
typedef enum int {FIRST = LIST[2], SECOND} label_t;
logic [unit_element(1):0] unit_v;

class unit_size #(type T = byte);
  localparam int N = $bits(T);
  holder #(logic [N + 1:0]) h = new;
endclass

module sub;
  class units #(int W = 3);
    holder #(logic [$bits(sum_t) + W:0]) h0 = new;
    holder #(logic [$bits(member_t) + W:0]) h1 = new;
    holder #(logic [$bits(rounded_t) + W:0]) h2 = new;
    holder #(logic [SECOND + W:0]) h3 = new;
    holder #(logic [$bits(unit_v) + W:0]) h4 = new;
    unit_size #(logic [unit_sum(1):0]) s = new;
    function void show();
      $display("T|%0d unit %0d %0d %0d %0d %0d %0d", W, h0.keeps(W + 7), h1.keeps(W + 6),
               h2.keeps(W + 7), h3.keeps(W + 8), h4.keeps(W + 7), s.h.keeps(8));
    endfunction
  endclass

  units u0 = new;
  units #(9) u1 = new;
  initial begin
    #1 u0.show();
    u1.show();
  end
endmodule

module top;
  sub s ();
endmodule
