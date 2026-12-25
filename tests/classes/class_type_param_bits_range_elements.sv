// §5.7.1, §7.4.2, §8.25: packed ranges sized by `$bits` of a type of the class
// and by an element of a constant array, whose index is a based literal, a
// negative number or a constant expression.
package common;
  localparam int EVEN [4] = '{2, 4, 6, 8};
endpackage

module sub;
  localparam int LIST [12] = '{12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1};
  localparam byte K [4] = '{4, 5, 6, 7};
  localparam int LOW [-1:2] = '{5, 6, 7, 8};
  localparam logic [3:0] P = 2;
  localparam logic [2:0] Q = 7;
  localparam int J = 2;
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + LIST[4'b10] - 1:0] p0;
    logic [$bits(w_t) + LIST['o10] - 1:0] p1;
    logic [$bits(w_t) + LIST['ha] - 1:0] p2;
    logic [$bits(w_t) + K[2'b11] - 1:0] p3;
    logic [$bits(w_t) + LIST[4'sd3] - 1:0] p4;
    logic [$bits(w_t) + LIST[P] - 1:0] p5;
    logic [$bits(w_t) + LIST[J + 1] - 1:0] p6;
    logic [$bits(w_t) + LIST[Q - 3'd6] - 1:0] p7;
    logic [$bits(w_t) + LIST[P[1:0]] - 1:0] p8;
    logic [$bits(w_t) + K[K[0] - 4] - 1:0] p9;
    logic [$bits(w_t) + LOW[-1] - 1:0] p10;
    logic [$bits(w_t) + LOW[0] - 1:0] p11;
    logic [$bits(w_t) + LOW[1 - P[1]] - 1:0] p12;
    logic [$bits(w_t) + common::EVEN[2'b10] - 1:0] p13;
    logic [$bits(w_t) + $bits(K[2'b11]) - 1:0] p14;
    logic [$bits(w_t) + $bits(LIST[4'b10]) - 1:0] p15;
    logic [$bits(w_t) + $bits(P[1:0]) - 1:0] p16;
    logic [$bits(w_t) + $bits(P[2]) - 1:0] p17;
    function void show();
      $display("T|based %0d %0d %0d %0d %0d",
        $bits(p0) - W, $bits(p1) - W, $bits(p2) - W, $bits(p3) - W, $bits(p4) - W);
      $display("T|named %0d %0d %0d %0d %0d",
        $bits(p5) - W, $bits(p6) - W, $bits(p7) - W, $bits(p8) - W, $bits(p9) - W);
      $display("T|bounds %0d %0d %0d %0d",
        $bits(p10) - W, $bits(p11) - W, $bits(p12) - W, $bits(p13) - W);
      $display("T|bits %0d %0d %0d %0d",
        $bits(p14) - W, $bits(p15) - W, $bits(p16) - W, $bits(p17) - W);
    endfunction
  endclass
  box #(12) a;
  box b;
  initial begin
    a = new;
    b = new;
    a.show();
    b.show();
    a.p0 = '1;
    a.p1 = '1;
    $display("T|ones %0d %0d", $countones(a.p0), $countones(a.p1));
  end
endmodule

module top;
  sub s ();
endmodule
