// §11.4.10, §11.8.1, §11.8.2, §8.25: in a packed range sized by `$bits` of a type
// of the class and in the bounds of a vector class argument, the number of bits to
// shift by is unsigned, and a signed constant beside an unsigned operand is
// extended with zeros, also where the operand has a name of the class.
package common;
  function automatic logic [2:0] fu(int x);
    return x;
  endfunction
endpackage

class holder #(type T = int);
  T v;
endclass

module sub;
  localparam logic signed [3:0] S = -3;
  localparam logic [2:0] Q = 2;
  localparam logic [3:0] P = 2;
  typedef logic [3:0] nib_t;
  typedef logic signed [3:0] sn_t;
  function automatic logic [2:0] fu(int x);
    return x;
  endfunction
  function automatic logic signed [2:0] fs(int x);
    return x;
  endfunction
  class box #(int W = 4, logic [2:0] U = 5, parameter D = 6, type T = logic [W-1:0]);
    typedef logic [W-1:0] w_t;
    localparam logic [2:0] L = 3;
    logic [$bits(w_t) + (1 << 1'sd1) - 1:0] p0;
    logic [$bits(w_t) + (64 >> 3'sd6) - 1:0] p1;
    logic [$bits(w_t) + (1 << S[1:0]) - 1:0] p2;
    logic [$bits(w_t) + (Q << 1'sd1) - 1:0] p3;
    logic [$bits(w_t) + (1 << (S + 5)) - 1:0] p4;
    logic [$bits(w_t) + 2 ** 2'sd1 - 1:0] p5;
    logic [$bits(w_t) + W ** 2'sd1 - 1:0] p6;
    logic [$bits(w_t) + (W > 2) + 4'sd13 - 1:0] p7;
    logic [$bits(w_t) + (W && 1) + S - 1:0] p8;
    logic [$bits(w_t) + (!W) + 4'sd13 - 1:0] p9;
    logic [$bits(w_t) + (|W) + 3'sd7 - 1:0] p10;
    logic [$bits(w_t) + (W inside {[1:20]}) + S - 1:0] p11;
    logic [$bits(w_t) + W[1:0] + 4'sd13 - 1:0] p12;
    logic [$bits(w_t) + W[0] + S - 1:0] p13;
    logic [$bits(w_t) + $unsigned(W) + 3'sd7 - 1:0] p14;
    logic [$bits(w_t) + 6'(W[1:0]) + 4'sd13 - 1:0] p15;
    logic [$bits(w_t) + $onehot(W) + 4'sd13 - 1:0] p16;
    logic [$bits(w_t) + U + 4'sd13 - 1:0] p17;
    logic [$bits(w_t) + L + S - 1:0] p18;
    logic [$bits(w_t) + ((U >> 1) + 4'sd13) - 1:0] p19;
    logic [$bits(w_t) + nib_t'(W) + 4'sd13 - 1:0] p20;
    logic [$bits(w_t) + T'(W) + 4'sd13 - 1:0] p21;
    logic [$bits(w_t) + fu(W) + S - 1:0] p22;
    logic [$bits(w_t) + common::fu(W) + 4'sd13 - 1:0] p23;
    logic [$bits(w_t) + $signed(W[1:0]) + 4'sd13 + 20 - 1:0] p24;
    logic [$bits(w_t) + $clog2(W) + S + 20 - 1:0] p25;
    logic [$bits(w_t) + $bits(w_t) + 4'sd13 + 20 - 1:0] p26;
    logic [$bits(w_t) + 6'(W) + 4'sd13 + 20 - 1:0] p27;
    logic [$bits(w_t) + sn_t'(W) + S + 20 - 1:0] p28;
    logic [$bits(w_t) + fs(W) + 4'sd13 + 20 - 1:0] p29;
    logic [$bits(w_t) + D + S + 20 - 1:0] p30;
    logic [$bits(w_t) + -(4'sd13 + (W > 2)) + 40 - 1:0] p31;
    logic [$bits(w_t) + (W > 1 ? W[1:0] + S : 9) - 1:0] p32;
    logic [$bits(w_t) + (W > 2 ? W[1:0] : W) + 4'sd13 - 1:0] p33;
    logic [$bits(w_t) + ((W > 2) + 4'sd13 > 5 ? 3 : 1) - 1:0] p34;
    logic [$bits(w_t) + (W > (1 << 1'sd1) ? 7 : 9) - 1:0] p35;
    logic [$bits(w_t) + -(1 << 1'sd1) + 9 - 1:0] p36;
    logic [$bits(w_t) + ((W > 1 ? 1 << 1'sd1 : W)) - 1:0] p37;
    holder #(logic [W + (1 << 1'sd1) : 0]) h0 = new;
    holder #(logic [(W > 2) + 4'sd13 + $bits(w_t) : 0]) h1 = new;
    holder #(logic [(|W) + S + W : 0]) h2 = new;
    holder #(logic [U + 4'sd13 + 20 : 0]) h3 = new;
    holder #(logic [1 << (W > 2 ? 1'sd1 : 0) : 0]) h4 = new;
    function void show();
      $display("T|shift %0d %0d %0d %0d %0d %0d %0d",
        $bits(p0) - W, $bits(p1) - W, $bits(p2) - W, $bits(p3) - W, $bits(p4) - W,
        $bits(p5) - W, $bits(p6) - W);
      $display("T|one bit %0d %0d %0d %0d %0d",
        $bits(p7) - W, $bits(p8) - W, $bits(p9) - W, $bits(p10) - W, $bits(p11) - W);
      $display("T|bits %0d %0d %0d %0d %0d",
        $bits(p12) - W, $bits(p13) - W, $bits(p14) - W, $bits(p15) - W, $bits(p16) - W);
      $display("T|names %0d %0d %0d %0d %0d %0d %0d",
        $bits(p17) - W, $bits(p18) - W, $bits(p19) - W, $bits(p20) - W, $bits(p21) - W,
        $bits(p22) - W, $bits(p23) - W);
      $display("T|signed %0d %0d %0d %0d %0d %0d %0d",
        $bits(p24) - W, $bits(p25) - W, $bits(p26) - W, $bits(p27) - W, $bits(p28) - W,
        $bits(p29) - W, $bits(p30) - W);
      $display("T|nested %0d %0d %0d %0d %0d %0d %0d",
        $bits(p31) - W, $bits(p32) - W, $bits(p33) - W, $bits(p34) - W, $bits(p35) - W,
        $bits(p36) - W, $bits(p37) - W);
      $display("T|argument %0d %0d %0d %0d %0d",
        $bits(h0.v), $bits(h1.v), $bits(h2.v), $bits(h3.v), $bits(h4.v));
    endfunction
  endclass
  box #(12) a;
  box #(5, 6) b;
  holder #(logic [1 << 1'sd1 : 0]) h0 = new;
  holder #(logic [(P > 1) + 4'sd13 + 16 : 0]) h1 = new;
  holder #(logic [P[1:0] + S + 16 : 0]) h2 = new;
  initial begin
    a = new;
    b = new;
    a.show();
    b.show();
    $display("T|module %0d %0d %0d", $bits(h0.v), $bits(h1.v), $bits(h2.v));
  end
endmodule

module top;
  localparam logic signed [3:0] S = -3;
  localparam logic [2:0] Q = 2;
  class wide #(int W = 4);
    holder #(logic [W + (-Q) % 13 : 0]) h0 = new;
    holder #(logic [W + (~Q) % 13 + S + 20 : 0]) h1 = new;
    holder #(logic [W + ((Q + S) >> 28) : 0]) h2 = new;
  endclass
  wide #(12) a = new;
  sub s ();
  initial begin
    #1;
    $display("T|top %0d %0d %0d",
      $bits(a.h0.v), $bits(a.h1.v), $bits(a.h2.v));
  end
endmodule
