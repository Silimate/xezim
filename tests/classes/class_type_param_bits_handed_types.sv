// §6.18, §8.25: a class hands the type that it is given on to another one. A value is cut
// to the width of the typedef that the first argument names, also where other modules have
// a type with that name.
class holder #(type T = logic [2:0]);
  T v;
  // The bits that stay of a value that is wider than each type here.
  function int kept();
    logic [63:0] all;
    all = 64'hffffffffffffffff;
    v = all;
    all = v;
    return $countones(all);
  endfunction
endclass

class one #(type T = logic [2:0]);
  holder #(T) h = new;
endclass

class late #(type T = logic [2:0]);
  holder #(T) h;
  function new();
    h = new;
  endfunction
endclass

class two #(type T = logic [2:0]);
  one #(T) o = new;
  late #(T) l;
  function new();
    l = new;
  endfunction
endclass

package pk;
  localparam int LAST = 9;
  typedef logic [LAST:0] sized_t;
endpackage

module other #(parameter int W = 32);
  localparam logic [4:1] K = 4'b1011;
  typedef logic [W - 1:0] data_t;
  typedef bit [31:0] word_t;
  typedef logic [K[2:1]:0] odd_t;
  typedef logic [1:0] sized_t;
  data_t d;
  word_t w;
  odd_t o;
  sized_t s;
endmodule

module top;
  localparam int FIVE = 5;
  typedef logic [7:0] data_t;
  typedef bit [15:0] word_t;
  typedef logic [FIVE:0] odd_t;
  other o0 ();

  one #(data_t) d1 = new;
  late #(data_t) d2 = new;
  two #(data_t) d3 = new;
  one #(word_t) w1 = new;
  late #(word_t) w2 = new;
  two #(word_t) w3 = new;
  one #(odd_t) o1 = new;
  late #(odd_t) o2 = new;
  two #(odd_t) o3 = new;
  one #(pk::sized_t) s1 = new;
  late #(pk::sized_t) s2 = new;
  two #(pk::sized_t) s3 = new;

  class user;
    one #(data_t) d = new;
    late #(word_t) w = new;
    two #(odd_t) o;
    function new();
      o = new;
    endfunction
    function void show();
      $display("T|class %0d %0d %0d %0d", d.h.kept(), w.h.kept(), o.o.h.kept(), o.l.h.kept());
    endfunction
  endclass
  user u = new;

  initial begin
    #1 $display("T|data_t %0d %0d %0d %0d", d1.h.kept(), d2.h.kept(), d3.o.h.kept(),
                d3.l.h.kept());
    $display("T|word_t %0d %0d %0d %0d", w1.h.kept(), w2.h.kept(), w3.o.h.kept(),
             w3.l.h.kept());
    $display("T|odd_t %0d %0d %0d %0d", o1.h.kept(), o2.h.kept(), o3.o.h.kept(),
             o3.l.h.kept());
    $display("T|sized_t %0d %0d %0d %0d", s1.h.kept(), s2.h.kept(), s3.o.h.kept(),
             s3.l.h.kept());
    u.show();
  end
  other #(12) o4 ();
endmodule
