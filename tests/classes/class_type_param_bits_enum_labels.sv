// §6.19, §6.19.2, §7.4.1: bounds of a class argument with labels of enums whose values
// depend on bits of a constant that doesn't end at bit 0.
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

localparam logic [4:1] UK = 4'b1011;
typedef enum int {UA = UK[2:1], UB} unit_t;

package pk;
  localparam logic [4:1] K = 4'b1011;
  typedef enum int {PA = K[2:1], PB} in_package_t;
  typedef logic [PB:0] sized_t;
endpackage

module sub;
  localparam logic [4:1] K = 4'b1011;
  typedef enum int {A0 = K[2:1], A1, A2 = 20, A3} in_typedef_t;
  typedef enum int {FIRST = K[2:1], B[3]} in_range_t;
  typedef struct packed {enum logic [7:0] {C0 = K[2:1], C1} of_member;} in_struct_t;
  enum int {D0 = K[2:1], D1} of_variable;
  localparam int AFTER = A1 + 1;

  class labels #(int W = 3);
    typedef enum int {E0 = K[2:1], E1} in_class_t;
    holder #(logic [A0 + W:0]) h0 = new;
    holder #(logic [A1 + W:0]) h1 = new;
    holder #(logic [A3 + W:0]) h2 = new;
    holder #(logic [B1 + W:0]) h3 = new;
    holder #(logic [C1 + W:0]) h4 = new;
    holder #(logic [D1 + W:0]) h5 = new;
    holder #(logic [E1 + W:0]) h6 = new;
    holder #(logic [UB + W:0]) h7 = new;
    holder #(logic [pk::PB + W:0]) h8 = new;
    holder #(logic [$bits(pk::sized_t) + W:0]) h9 = new;
    holder #(logic [AFTER + W:0]) h10 = new;
    function void show();
      $display("T|%0d in typedefs %0d %0d %0d %0d %0d", W, h0.keeps(W + 4), h1.keeps(W + 5),
               h2.keeps(W + 22), h3.keeps(W + 6), h4.keeps(W + 5));
      $display("T|%0d elsewhere %0d %0d %0d %0d %0d %0d", W, h5.keeps(W + 5), h6.keeps(W + 5),
               h7.keeps(W + 5), h8.keeps(W + 5), h9.keeps(W + 6), h10.keeps(W + 6));
    endfunction
  endclass

  labels l0 = new;
  labels #(9) l1 = new;
  initial begin
    #1 l0.show();
    l1.show();
  end
endmodule

module top;
  sub s ();
endmodule
