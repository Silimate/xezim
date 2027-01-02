// §11.6.1, §11.8.2, §6.20.2, §8.25: in a packed range sized by `$bits` of a type
// of the class, a constant has its declared width and sign: an operand that
// nothing else sizes is cut to its own width, and one in an expression has the
// width and the sign of that.
module sub;
  localparam logic [3:0] P = 2;
  localparam logic [2:0] Q = 7;
  localparam byte B = -1;
  localparam logic signed [3:0] N = -3;
  localparam logic [71:0] L = {8'h35, 64'd9};
  localparam longint LN = -3;
  localparam real R = 2.6;
  localparam logic [3:0] X = 4'b1x00;
  typedef logic [3:0] nib_t;
  typedef logic signed [3:0] sn_t;
  function automatic int f(int x);
    return x + 1;
  endfunction
  class box #(int W = 4, logic [2:0] V = 1);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + {P + P} - 1:0] p0;
    logic [$bits(w_t) + {P ** 4} + 9 - 1:0] p1;
    logic [$bits(w_t) + {Q + 3'd2} - 1:0] p2;
    logic [$bits(w_t) + {B} - 1:0] p3;
    logic [$bits(w_t) + ({Q + Q} >> 1) - 1:0] p4;
    logic [$bits(w_t) + {N + N} - 1:0] p5;
    logic [$bits(w_t) + {-N} - 1:0] p6;
    logic [$bits(w_t) + {2{P[1:0]}} - 1:0] p7;
    logic [$bits(w_t) + {P + P, 1'b1} - 1:0] p8;
    logic [$bits(w_t) + $clog2(Q + 3'd2) + 1 - 1:0] p9;
    logic [$bits(w_t) + $clog2(Q ** 2 + V) + 1 - 1:0] p10;
    logic [$bits(w_t) + $countones(N) - 1:0] p11;
    logic [$bits(w_t) + $countones(P - 4'd3) - 1:0] p12;
    logic [$bits(w_t) + 2 ** {P[1:0]} - 1:0] p13;
    logic [$bits(w_t) + W * {Q + 3'd2} - 1:0] p14;
    logic [$bits(w_t) + $unsigned(N) - 1:0] p15;
    logic [$bits(w_t) + int'(N) + 20 - 1:0] p16;
    logic [$bits(w_t) + 4'(N + 20) - 1:0] p17;
    logic [$bits(w_t) + nib_t'(N) - 1:0] p18;
    logic [$bits(w_t) + sn_t'(P + 11) + 20 - 1:0] p19;
    logic [$bits(w_t) + N + P - 1:0] p20;
    logic [$bits(w_t) + (N + W) + 1 - 1:0] p21;
    logic [$bits(w_t) + N + V - 1:0] p22;
    logic [$bits(w_t) + -N - 1:0] p23;
    logic [$bits(w_t) + P ** 4 - 1:0] p24;
    logic [$bits(w_t) + Q ** 2 - 1:0] p25;
    logic [$bits(w_t) + N ** 2 - 1:0] p26;
    logic [$bits(w_t) + P * 4'd8 - 1:0] p27;
    logic [$bits(w_t) + Q + 3'd2 - 1:0] p28;
    logic [$bits(w_t) + ((Q + Q) >> 1) - 1:0] p29;
    logic [$bits(w_t) + (P << 4) - 1:0] p30;
    logic [$bits(w_t) + (W > 5 ? P ** 5 : Q ** 2) - 1:0] p31;
    logic [$bits(w_t) + (N < 4'd5 ? 3 : 1) - 1:0] p32;
    logic [$bits(w_t) + (N < 4'sd5 ? 3 : 1) - 1:0] p33;
    logic [$bits(w_t) + (N > V ? 3 : 1) - 1:0] p34;
    logic [$bits(w_t) + (Q + 3'd2 == 3'd1 ? 3 : 1) - 1:0] p35;
    logic [$bits(w_t) + (Q + 3'd2 == 9 ? 3 : 1) - 1:0] p36;
    logic [$bits(w_t) + (W > Q + Q ? 3 : 1) - 1:0] p37;
    logic [$bits(w_t) + (W && Q + 3'd1 ? 3 : 1) - 1:0] p38;
    logic [$bits(w_t) + (W inside {[5:P * 7]} ? 3 : 1) - 1:0] p39;
    logic [$bits(w_t) + L[71:68] - 1:0] p40;
    logic [$bits(w_t) + $clog2(L) - 1:0] p41;
    logic [$bits(w_t) + {L[67:64], 1'b1} - 1:0] p42;
    logic [$bits(w_t) + LN + 5 - 1:0] p43;
    logic [$bits(w_t) + $rtoi(R) - 1:0] p44;
    logic [$bits(w_t) + int'(R) - 1:0] p45;
    logic [$bits(w_t) + (R > 2.2 ? 3 : 1) - 1:0] p46;
    logic [$bits(w_t) + X[3] + 1 - 1:0] p47;
    logic [$bits(w_t) + $bits(P[2:0]) - 1:0] p48;
    logic [$bits(w_t) + $bits({N, Q[1:0]}) - 1:0] p49;
    logic [$bits(w_t) + $bits(P + Q) - 1:0] p50;
    logic [$bits(w_t) + $bits(logic [P ** 4 - 1:0]) - 1:0] p51;
    logic [$bits(w_t) + f(Q ** 2) - 1:0] p52;
    logic [$bits(w_t) + f(N) + 5 - 1:0] p53;
    function void show();
      $display("T|concatenation %0d %0d %0d %0d %0d %0d %0d %0d %0d",
        $bits(p0) - W, $bits(p1) - W, $bits(p2) - W, $bits(p3) - W, $bits(p4) - W,
        $bits(p5) - W, $bits(p6) - W, $bits(p7) - W, $bits(p8) - W);
      $display("T|operand %0d %0d %0d %0d %0d %0d",
        $bits(p9) - W, $bits(p10) - W, $bits(p11) - W, $bits(p12) - W, $bits(p13) - W,
        $bits(p14) - W);
      $display("T|sign %0d %0d %0d %0d %0d %0d %0d %0d %0d",
        $bits(p15) - W, $bits(p16) - W, $bits(p17) - W, $bits(p18) - W, $bits(p19) - W,
        $bits(p20) - W, $bits(p21) - W, $bits(p22) - W, $bits(p23) - W);
      $display("T|context %0d %0d %0d %0d %0d %0d %0d %0d",
        $bits(p24) - W, $bits(p25) - W, $bits(p26) - W, $bits(p27) - W, $bits(p28) - W,
        $bits(p29) - W, $bits(p30) - W, $bits(p31) - W);
      $display("T|compare %0d %0d %0d %0d %0d %0d %0d %0d",
        $bits(p32) - W, $bits(p33) - W, $bits(p34) - W, $bits(p35) - W, $bits(p36) - W,
        $bits(p37) - W, $bits(p38) - W, $bits(p39) - W);
      $display("T|wide %0d %0d %0d %0d %0d %0d %0d %0d",
        $bits(p40) - W, $bits(p41) - W, $bits(p42) - W, $bits(p43) - W, $bits(p44) - W,
        $bits(p45) - W, $bits(p46) - W, $bits(p47) - W);
      $display("T|select %0d %0d %0d %0d %0d %0d",
        $bits(p48) - W, $bits(p49) - W, $bits(p50) - W, $bits(p51) - W, $bits(p52) - W,
        $bits(p53) - W);
    endfunction
  endclass
  box #(12) a;
  box b;
  initial begin
    a = new;
    b = new;
    a.show();
    b.show();
  end
endmodule

module top;
  sub s ();
endmodule
