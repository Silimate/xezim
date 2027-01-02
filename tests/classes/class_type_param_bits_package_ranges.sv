// §6.18, §7.4.1, §11.4.10, §26.3: bounds of a class argument and of formals with typedefs
// of a package and of the compilation unit, whose ranges have shifts, comparisons of
// integers and names.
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
localparam int UN = UK[2:1];
typedef logic [UN:0] unit_t;

package pk;
  localparam logic [4:1] K = 4'b1011;
  localparam int AW = 4;
  localparam int LIST [3] = '{4, 5, 6};
  localparam int N = K[2:1];
  typedef logic [(1 << AW)-1:0] line_t;
  typedef logic [(AW > 2 ? 8 : 4)-1:0] choice_t;
  typedef logic [LIST[1]:0] element_t;
  typedef logic [N:0] sized_t;
endpackage

module sub;
  class types #(int W = 3, type T = byte);
    holder #(logic [$bits(pk::line_t) + W - 1:0]) h0 = new;
    holder #(logic [$bits(pk::choice_t) + W - 1:0]) h1 = new;
    holder #(logic [$bits(pk::element_t) + W - 1:0]) h2 = new;
    holder #(logic [$bits(pk::sized_t) + W:0]) h3 = new;
    holder #(logic [$bits(unit_t) + W:0]) h4 = new;
    function logic [31:0] cut(logic [$bits(T) + $bits(pk::choice_t) - 1:0] x);
      return x;
    endfunction
    function void show();
      $display("T|%0d sizes %0d %0d %0d", W, $bits(h0.v), $bits(h1.v), $bits(h2.v));
      $display("T|%0d names %0d %0d", W, h3.keeps(W + 5), h4.keeps(W + 5));
    endfunction
  endclass

  types t0 = new;
  types #(9) t1 = new;
  initial begin
    #1 t0.show();
    t1.show();
    $display("T|formal %h", t0.cut('1));
  end
endmodule

module top;
  sub s ();
endmodule
