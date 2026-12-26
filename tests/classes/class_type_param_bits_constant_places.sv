// §7.4.1, §8.23, §8.25, §13.4.3, §20.6.2: bounds of a class argument with a constant of a
// class that has the size of a variable, calls a function of the class or uses a constant
// of a module that another one instantiates.
class holder #(type T = logic [2:0]);
  T v;
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

package sizes;
  logic [7:0] vector;
  localparam int NINE = 9;
endpackage

class base #(int N = 1);
  holder #(logic [N-1:0]) h = new;
endclass

class with_args #(int N = 1);
  localparam int G = N + 4;
endclass

class with_default #(int M = $bits(sizes::vector));
  holder #(logic [M-1:0]) h = new;
endclass

class constants;
  localparam int SIZE = $bits(sizes::vector);
  localparam int NEXT = SIZE + 1;
  localparam int CALL = f(20);
  localparam int OTHER = with_args#(2)::G;
  localparam int NUMBER = 9;
  localparam int SUM = sizes::NINE + 1;
  static function automatic int f(logic [7:0] x);
    return x;
  endfunction

  class nested;
    holder #(logic [SIZE-1:0]) h0 = new;
    holder #(logic [NEXT-1:0]) h1 = new;
    holder #(logic [CALL-1:0]) h2 = new;
    holder #(logic [OTHER-1:0]) h3 = new;
    holder #(logic [NUMBER-1:0]) s0 = new;
    holder #(logic [SUM-1:0]) s1 = new;
  endclass

  holder #(logic [SIZE-1:0]) h0 = new;
  holder #(logic [NEXT-1:0]) h1 = new;
  holder #(logic [CALL-1:0]) h2 = new;
  holder #(logic [OTHER-1:0]) h3 = new;
  holder #(logic [NUMBER-1:0]) s0 = new;
  holder #(logic [SUM-1:0]) s1 = new;
  nested n = new;

  function void show();
    holder #(logic [SIZE-1:0]) l0;
    holder #(logic [NEXT-1:0]) l1;
    holder #(logic [CALL-1:0]) l2;
    holder #(logic [OTHER-1:0]) l3;
    holder #(logic [NUMBER-1:0]) t0;
    holder #(logic [SUM-1:0]) t1;
    l0 = new;
    l1 = new;
    l2 = new;
    l3 = new;
    t0 = new;
    t1 = new;
    $display("T|property %0d %0d %0d %0d", h0.keeps(8), h1.keeps(9), h2.keeps(20), h3.keeps(6));
    $display("T|local %0d %0d %0d %0d", l0.keeps(8), l1.keeps(9), l2.keeps(20), l3.keeps(6));
    $display("T|nested %0d %0d %0d %0d", n.h0.keeps(8), n.h1.keeps(9), n.h2.keeps(20),
             n.h3.keeps(6));
    $display("T|sized %0d %0d %0d %0d %0d %0d", s0.keeps(64), s1.keeps(64), t0.keeps(64),
             t1.keeps(64), n.s0.keeps(64), n.s1.keeps(64));
  endfunction
endclass

class another;
  holder #(logic [constants::SIZE-1:0]) h0 = new;
  holder #(logic [constants::NEXT-1:0]) h1 = new;
  holder #(logic [constants::CALL-1:0]) h2 = new;
  holder #(logic [constants::OTHER-1:0]) h3 = new;
  holder #(logic [constants::NUMBER-1:0]) s0 = new;
  function void show();
    $display("T|another %0d %0d %0d %0d", h0.keeps(8), h1.keeps(9), h2.keeps(20), h3.keeps(6));
    $display("T|another sized %0d", s0.keeps(64));
  endfunction
endclass

module sub;
  localparam int TEN = 10;

  class own;
    localparam int NUMBER = 9;
    localparam int SUM = TEN + 1;
    typedef logic [4:0] five_t;
    static function automatic int f(logic [7:0] x);
      return x;
    endfunction
    holder #(logic [SUM-1:0]) h = new;
    function void show();
      holder #(logic [SUM-1:0]) l;
      l = new;
      $display("T|module constant in a class %0d %0d", h.keeps(11), l.keeps(11));
    endfunction
  endclass
  class own_args #(int N = 1);
    localparam int G = N + 4;
  endclass
  typedef with_args#(2) args_t;

  localparam int SIZE = constants::SIZE;
  localparam int CALL = constants::CALL;
  localparam int NUMBER = own::NUMBER;
  localparam int FUNCTION = own::f(20);
  localparam int ARGS = own_args#(2)::G;
  localparam int TYPEDEF = args_t::G;
  localparam int OF_TYPE = $bits(own::five_t);
  localparam int SIZED = constants::NUMBER;

  class from_base extends base #(own::NUMBER);
  endclass

  // The constants of an instantiated module.
  class of_module;
    holder #(logic [SIZE-1:0]) h0 = new;
    holder #(logic [CALL-1:0]) h1 = new;
    holder #(logic [NUMBER-1:0]) h2 = new;
    holder #(logic [FUNCTION-1:0]) h3 = new;
    holder #(logic [ARGS-1:0]) h4 = new;
    holder #(logic [TYPEDEF-1:0]) h5 = new;
    holder #(logic [OF_TYPE-1:0]) h6 = new;
    holder #(logic [SIZED-1:0]) s0 = new;
    holder #(logic [own::NUMBER-1:0]) s1 = new;
    function void show();
      $display("T|module %0d %0d %0d %0d %0d %0d %0d", h0.keeps(8), h1.keeps(20), h2.keeps(9),
               h3.keeps(20), h4.keeps(6), h5.keeps(6), h6.keeps(5));
      $display("T|module sized %0d %0d", s0.keeps(64), s1.keeps(64));
    endfunction
  endclass

  own o = new;
  from_base b = new;
  of_module m = new;
  initial begin
    #2 m.show();
    o.show();
    $display("T|base %0d", b.h.keeps(9));
  end
endmodule

module top;
  logic [5:0] six;
  typedef type(six) six_t;
  localparam int DEFAULT = with_default#()::M;

  // The default of a parameter that another scope reads, and the type of a variable.
  class of_top;
    holder #(logic [DEFAULT-1:0]) h0 = new;
    holder #(logic [$bits(six_t)-1:0]) h1 = new;
  endclass

  of_top t = new;
  with_default d = new;
  constants c = new;
  another a = new;
  sub s ();
  initial begin
    #1 c.show();
    a.show();
    $display("T|top %0d %0d", t.h0.keeps(8), t.h1.keeps(6));
    $display("T|top sized %0d", d.h.keeps(64));
  end
endmodule
