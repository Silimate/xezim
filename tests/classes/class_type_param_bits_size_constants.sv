// §6.20.3, §7.4.1, §8.25, §20.6.2: bounds of a class argument with the size of a type that
// the class is given, in the bound or in a constant, and a class that hands the type on.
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

class sizes #(type T = byte);
  localparam int N = $bits(T);
  holder #(logic [$bits(T) + 1:0]) h0 = new;
  holder #(logic [N + 1:0]) h1 = new;
  holder #(T) h2 = new;
endclass

class around #(type T = byte);
  sizes #(T) s = new;
endclass

module sub;
  localparam logic [4:1] K = 4'b1011;
  localparam int N = 3;
  typedef logic [K[2:1]:0] select_t;
  localparam type select_p = logic [K[2:1]:0];
  localparam type number_p = logic [N:0];

  class given #(type D = logic [K[2:1]:0]);
    sizes #(select_t) s0 = new;
    sizes #(select_p) s1 = new;
    sizes #(number_p) s2 = new;
    sizes #(D) s3 = new;
    sizes #(logic [K[2:1]:0]) s4 = new;
    around #(select_t) a = new;
    function void show();
      $display("T|class bound %0d %0d %0d %0d %0d %0d", s0.h0.keeps(6), s1.h0.keeps(6),
               s2.h0.keeps(6), s3.h0.keeps(6), s4.h0.keeps(6), a.s.h0.keeps(6));
      $display("T|class constant %0d %0d %0d %0d %0d %0d", s0.h1.keeps(6), s1.h1.keeps(6),
               s2.h1.keeps(6), s3.h1.keeps(6), s4.h1.keeps(6), a.s.h1.keeps(6));
      $display("T|class type %0d %0d %0d %0d", s0.h2.keeps(4), s1.h2.keeps(4),
               s2.h2.keeps(4), a.s.h2.keeps(4));
    endfunction
  endclass

  sizes #(select_t) s0 = new;
  sizes #(select_p) s1 = new;
  around #(select_t) a = new;
  given g = new;
  initial begin
    #1 $display("T|module %0d %0d %0d %0d %0d %0d", s0.h0.keeps(6), s0.h1.keeps(6),
                s1.h0.keeps(6), s1.h1.keeps(6), a.s.h0.keeps(6), a.s.h2.keeps(4));
    g.show();
  end
endmodule

module top;
  sub s ();
endmodule
