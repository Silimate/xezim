// §6.18, §8.25, §20.6.2: a typedef of a class with the `$bits` of a type in its argument.
// The range of `odd_t` depends on bits of a constant that doesn't end at bit 0.
class holder #(type T = logic [31:0], int W = 1);
  T v;
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

package pk;
  localparam logic [4:1] K = 4'b1011;
  localparam int N = 3;
  typedef logic [K[2:1]:0] odd_t;
  typedef odd_t alias_t;
  typedef logic [N:0] even_t;
  typedef holder #(logic [$bits(odd_t):0]) of_package_t;

  class user #(int X = 0);
    typedef holder #(logic [$bits(odd_t):0]) plain_t;
    typedef holder #(.T(logic [$bits(alias_t) + X:0]), .W(2)) named_t;
    typedef holder #(logic [$bits(even_t) + X:0]) even_holder_t;
    typedef plain_t chain_t;
    plain_t h0 = new;
    named_t h1 = new;
    chain_t h2 = new;
    of_package_t h3 = new;
    even_holder_t h4 = new;
    function void show(string place);
      $display("T|%s %0d keeps %0d %0d %0d %0d size %0d", place, X, h0.keeps(5), h1.keeps(X + 5),
               h2.keeps(5), h3.keeps(5), $bits(h4.v));
    endfunction
  endclass
endpackage

module sub;
  localparam logic [4:1] K = 4'b1011;
  typedef logic [K[2:1]:0] odd_t;
  class user;
    typedef holder #(logic [$bits(odd_t):0]) plain_t;
    plain_t h0;
    function new();
      h0 = new;
    endfunction
  endclass
  user u = new;
  initial #1 $display("T|module keeps %0d", u.h0.keeps(5));
endmodule

module top;
  pk::user #(0) u0 = new;
  pk::user #(6) u1 = new;
  sub s ();
  initial begin
    #2 u0.show("package");
    u1.show("package");
  end
endmodule
