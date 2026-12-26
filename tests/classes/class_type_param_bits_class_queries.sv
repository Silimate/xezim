// §6.23, §8.23, §8.25: a class argument with $bits of a class typedef whose range has
// $bits of a type of another class with arguments keeps a value that fits.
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

class sizes #(int W = 2);
  typedef logic [W+3:0] t;
endclass

module top;
  class queries #(int W = 3);
    typedef logic [$bits(sizes #(W)::t):0] value_t;
    typedef logic [$bits(holder #(logic [W:0])::T):0] type_t;
    typedef struct packed {value_t a; logic b;} s_t;
    holder #(logic [$bits(value_t) + 2:0]) h0 = new;
    holder #(logic [$bits(type_t) + 2:0]) h1 = new;
    holder #(logic [$bits(s_t) + 2:0]) h2 = new;
    function void show();
      $display("T|%0d %0d %0d %0d", W, h0.keeps(W + 8), h1.keeps(W + 5), h2.keeps(W + 9));
    endfunction
  endclass
  queries x = new;
  queries #(6) y = new;
  initial begin
    x.show();
    y.show();
  end
endmodule
