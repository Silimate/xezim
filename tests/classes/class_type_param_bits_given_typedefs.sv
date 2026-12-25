// §6.18, §8.13, §8.25, §20.6.2: a class that is given a typedef which elaboration has with
// another width, and the classes that it hands the type on to.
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
  holder #(logic [$bits(T) - 1:0]) h0 = new;
  holder #(T) h1 = new;
endclass

class around #(type T = byte);
  sizes #(T) s = new;
endclass

class builds #(type T = byte);
  holder #(T) h;
  function new();
    h = new;
  endfunction
endclass

class extends_it #(type T = byte) extends builds #(T);
endclass

package pk;
  localparam logic [4:1] K = 4'b1011;
  typedef logic [K[2:1] + 2:0] select_t;
endpackage

// Two modules have a type with this name.
module other #(parameter int W = 2);
  typedef logic [W - 1:0] data_t;
  data_t d;
endmodule

module sub #(parameter int W = 6);
  typedef logic [W - 1:0] data_t;
  sizes #(data_t) s = new;
  around #(data_t) a = new;
  // §20.6.2: the parameter is only in the type of the $bits.
  holder #(logic [$bits(logic [W - 1:0]) - 1:0]) h = new;
  extends_it #(pk::select_t) e;

  class own_type #(int N = 6);
    typedef logic [N - 1:0] own_t;
    sizes #(own_t) s = new;
    function void show();
      sizes #(own_t) l;
      l = new;
      $display("T|%0d class %0d %0d %0d %0d", N, s.h0.keeps(N), s.h1.keeps(N),
               l.h0.keeps(N), l.h1.keeps(N));
    endfunction
  endclass

  localparam int LAST = pk::K[2:1] + 2;
  class with_default #(type T = logic [LAST:0]);
    holder #(T) h = new;
  endclass

  own_type o0 = new;
  own_type #(9) o1 = new;
  with_default w = new;
  initial begin
    e = new;
    #1 $display("T|module %0d %0d %0d %0d %0d", s.h0.keeps(6), s.h1.keeps(6), a.s.h0.keeps(6),
                a.s.h1.keeps(6), h.keeps(6));
    $display("T|base %0d default %0d", e.h.keeps(6), w.h.keeps(6));
    o0.show();
    o1.show();
  end
endmodule

module top;
  other o0 ();
  sub s ();
  other #(3) o1 ();
endmodule
