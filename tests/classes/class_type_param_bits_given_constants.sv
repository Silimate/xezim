// §7.4.1, §8.25, §23.10: bounds of a class argument with parameters of the class or the
// module that get bits of a constant that doesn't end at bit 0, or a constant with them.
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

module sub #(parameter int N = 5, parameter int M = 5);
  typedef logic [N:0] sized_t;

  class overridden #(int W = 3);
    holder #(logic [N + W:0]) h0 = new;
    holder #(logic [$bits(sized_t) + W:0]) h1 = new;
    holder #(logic [M + W - 1:0]) h2 = new;
    function void show();
      $display("T|%0d module %0d %0d %0d", W, h0.keeps(W + 4), h1.keeps(W + 5), $bits(h2.v));
    endfunction
  endclass

  overridden o0 = new;
  overridden #(9) o1 = new;
  initial begin
    #1 o0.show();
    o1.show();
  end
endmodule

module top;
  localparam logic [4:1] K = 4'b1011;
  localparam int BITS = K[2:1];

  class sized #(int W = 1);
    holder #(logic [W + 4:0]) h0 = new;
    static function int get();
      holder #(logic [W + 4:0]) h = new;
      return h.keeps(8);
    endfunction
  endclass
  class around #(int W = 1);
    sized #(W) s0 = new;
  endclass
  class derived extends sized #(K[2:1]);
  endclass
  typedef sized #(BITS) of_typedef_t;

  sub #(.N(K[2:1])) s ();
  sized #(K[2:1]) s0 = new;
  sized #(.W(BITS)) s1 = new;
  around #(K[2:1]) a0 = new;
  derived d0 = new;
  of_typedef_t t0 = new;
  initial begin
    #2 $display("T|class %0d %0d %0d %0d %0d %0d", s0.h0.keeps(8), s1.h0.keeps(8),
                a0.s0.h0.keeps(8), d0.h0.keeps(8), t0.h0.keeps(8), sized #(K[2:1])::get());
  end
endmodule
