// §7.4.1, §8.25, §20.6.2, §26.3: bounds of a class argument with the size of a variable or
// a constant of a package, in a constant of the package or of a module that another one
// instantiates.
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
  typedef logic [6:0] seven_t;
  typedef struct packed {
    logic [4:0] a;
    logic [3:0] b;
  } pair_t;
  logic [7:0] vector;
  int whole;
  seven_t seven;
  pair_t pair;
  localparam logic [4:0] K = 5'd3;

  localparam int VECTOR = $bits(vector);
  localparam int WHOLE = $bits(whole);
  localparam int SEVEN = $bits(seven);
  localparam int PAIR = $bits(pair);
  localparam int NEXT = VECTOR + 1;
  localparam int OF_TYPE = $bits(seven_t);
  localparam int OF_K = $bits(K);
  typedef enum int {LABEL = $bits(vector)} label_t;
endpackage

// The top module doesn't import it.
package others;
  localparam logic [5:0] J = 6'd3;
endpackage

// The constants of a package.
class of_package;
  holder #(logic [sizes::VECTOR-1:0]) h0 = new;
  holder #(logic [sizes::WHOLE-1:0]) h1 = new;
  holder #(logic [sizes::SEVEN-1:0]) h2 = new;
  holder #(logic [sizes::PAIR-1:0]) h3 = new;
  holder #(logic [sizes::NEXT-1:0]) h4 = new;
  holder #(logic [sizes::LABEL-1:0]) h5 = new;
  holder #(logic [sizes::OF_TYPE-1:0]) s0 = new;
  holder #(logic [sizes::OF_K-1:0]) s1 = new;
  function void show();
    $display("T|package %0d %0d %0d %0d %0d %0d", h0.keeps(8), h1.keeps(32), h2.keeps(7),
             h3.keeps(9), h4.keeps(9), h5.keeps(8));
    $display("T|package sized %0d %0d", s0.keeps(64), s1.keeps(64));
  endfunction
endclass

module sub #(parameter int HEADER = $bits(sizes::vector));
  import sizes::*;
  import others::*;
  logic [5:0] own;
  localparam int VECTOR_M = $bits(vector);
  localparam int WHOLE_M = $bits(whole);
  localparam int SEVEN_M = $bits(seven);
  localparam int PAIR_M = $bits(sizes::pair);
  localparam int NEXT_M = VECTOR_M + 1;
  typedef logic [$bits(vector):0] range_t;
  localparam int SCOPED_K_M = $bits(sizes::K);
  localparam int OF_J_M = $bits(J);
  localparam int OF_TYPE_M = $bits(seven_t);
  localparam int OF_K_M = $bits(K);
  localparam int OWN_M = $bits(own);

  // Those of an instantiated module.
  class of_module;
    holder #(logic [VECTOR_M-1:0]) h0 = new;
    holder #(logic [WHOLE_M-1:0]) h1 = new;
    holder #(logic [SEVEN_M-1:0]) h2 = new;
    holder #(logic [PAIR_M-1:0]) h3 = new;
    holder #(logic [NEXT_M-1:0]) h4 = new;
    holder #(logic [HEADER-1:0]) h5 = new;
    holder #(logic [$bits(range_t)-1:0]) h6 = new;
    holder #(logic [SCOPED_K_M-1:0]) h7 = new;
    holder #(logic [OF_J_M-1:0]) h8 = new;
    holder #(logic [OF_TYPE_M-1:0]) s0 = new;
    holder #(logic [OF_K_M-1:0]) s1 = new;
    holder #(logic [OWN_M-1:0]) s2 = new;
    function void show();
      $display("T|module %0d %0d %0d %0d %0d %0d %0d %0d %0d", h0.keeps(8), h1.keeps(32),
               h2.keeps(7), h3.keeps(9), h4.keeps(9), h5.keeps(8), h6.keeps(9), h7.keeps(5),
               h8.keeps(6));
      $display("T|module sized %0d %0d %0d", s0.keeps(64), s1.keeps(64), s2.keeps(64));
    endfunction
  endclass

  of_module m = new;
  initial #2 m.show();
endmodule

module top;
  import sizes::*;
  localparam int VECTOR_T = $bits(vector);
  localparam int SCOPED_T = $bits(sizes::vector);

  // Elaboration has the imported variables for a constant of a top module.
  class of_top;
    holder #(logic [SCOPED_T-1:0]) h0 = new;
    holder #(logic [VECTOR_T-1:0]) s0 = new;
    holder #(logic [$bits(vector)-1:0]) s1 = new;
    function void show();
      $display("T|top %0d", h0.keeps(8));
      $display("T|top sized %0d %0d", s0.keeps(64), s1.keeps(64));
    endfunction
  endclass

  of_package p = new;
  of_top t = new;
  sub s ();
  initial begin
    #1 p.show();
    #2 t.show();
  end
endmodule
