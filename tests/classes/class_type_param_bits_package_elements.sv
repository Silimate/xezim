// §6.19, §7.4.2, §8.10, §26.3: bounds of a class argument with an element of a package's
// constant that has an array type, and a label with a function of a class.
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

class counts;
  static function int plus(int k);
    return k + 2;
  endfunction
endclass

package pk;
  typedef logic [3:0] list_t [3];
  localparam list_t LIST = '{1, 2, 7};
  localparam logic [3:0] PLAIN [3] = '{1, 2, 7};
  localparam int LAST = LIST[2];
endpackage

module sub;
  import pk::*;
  typedef enum int {LABEL = counts::plus(5)} label_t;

  class elements #(int W = 3);
    holder #(logic [LIST[2] + W:0]) h0 = new;
    holder #(logic [pk::LIST[2] + W:0]) h1 = new;
    holder #(logic [PLAIN[2] + W:0]) h2 = new;
    holder #(logic [LAST + W:0]) h3 = new;
    holder #(logic [LABEL + W:0]) h4 = new;
    function void show();
      $display("T|%0d %0d %0d %0d %0d %0d", W, h0.keeps(W + 8), h1.keeps(W + 8),
               h2.keeps(W + 8), h3.keeps(W + 8), h4.keeps(W + 8));
    endfunction
  endclass

  elements e0 = new;
  elements #(9) e1 = new;
  initial begin
    #1 e0.show();
    e1.show();
  end
endmodule

module top;
  sub s ();
endmodule
