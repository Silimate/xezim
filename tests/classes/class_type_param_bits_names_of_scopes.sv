// §7.4.1, §23.9, §26.3: bounds of a class argument with a name that several scopes
// declare. Only one of them depends on bits of a constant that doesn't end at bit 0.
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

module other;
  localparam logic [4:1] K = 4'b1011;
  localparam int LEN = K[2:1];
  localparam int SEL = 1;
  typedef logic size_t;
  size_t s;
  typedef logic shared_t;
  shared_t t;
  initial if (LEN == 0) $display("T|no length");
endmodule

package pk;
  localparam logic [4:1] K = 4'b1011;
  localparam int N = K[2:1];
  localparam int WIDE = K[2:1];
  localparam logic [7:0] SEL = 8'h53;
  typedef logic [SEL[6:4]:0] select_t;
  localparam logic [4:1] OWN = 4'b1011;
  typedef logic [OWN[2:1]:0] shared_t;
  typedef logic [$bits(shared_t):0] longer_t;

  class in_package #(int N = 3);
    holder #(logic [$bits(shared_t) + N:0]) h0 = new;
    holder #(logic [$bits(longer_t) + N:0]) h1 = new;
    holder #(logic [$bits(shared_t):0]) h2 = new;
    function void show();
      $display("T|%0d in package %0d %0d %0d", N, h0.keeps(N + 5), h1.keeps(N + 6), h2.keeps(5));
    endfunction
  endclass
endpackage

module sub;
  localparam int LEN = 20;
  localparam int WIDE = 12;
  typedef logic [6:0] size_t;

  class own_name #(int N = 3);
    localparam int SIZE = $bits(size_t);
    holder #(logic [pk::N + N:0]) h0 = new;
    holder #(logic [$bits(pk::select_t) + N:0]) h1 = new;
    holder #(logic [SIZE + N:0]) h2 = new;
    function void show();
      $display("T|%0d scoped name %0d %0d %0d", N, h0.keeps(N + 4), h1.keeps(N + 7), h2.keeps(N + 8));
    endfunction
  endclass

  class unrelated #(int W = 3);
    holder #(logic [LEN + W - 1:0]) h0 = new;
    holder #(logic [WIDE + W - 1:0]) h1 = new;
    function void show();
      $display("T|%0d other module %0d %0d", W, $bits(h0.v), $bits(h1.v));
    endfunction
  endclass

  own_name n0 = new;
  own_name #(9) n1 = new;
  unrelated u0 = new;
  unrelated #(9) u1 = new;
  initial begin
    #1 n0.show();
    n1.show();
    u0.show();
    u1.show();
  end
endmodule

module top;
  import pk::*;
  other o0 ();
  sub s ();
  other o1 ();
  in_package p0 = new;
  in_package #(9) p1 = new;
  initial begin
    #2 p0.show();
    p1.show();
  end
endmodule
