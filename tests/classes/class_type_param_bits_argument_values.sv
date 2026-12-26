// §6.20.3, §8.25, §11.6.1, §11.8.2: the constants in the bounds of a vector that
// is a class argument, or the default of a type parameter, have their declared
// width and sign, and take the width and the sign of the expression they are in.
class holder #(type T = logic [3:0]);
  T v;
endclass

module sub;
  localparam logic [3:0] P = 2;
  localparam logic [2:0] Q = 7;
  localparam logic signed [3:0] N = -3;
  holder #(logic [P ** 4 - 1:0]) h0 = new;
  holder #(logic [N ** 2 + 3:0]) h1 = new;
  holder #(logic [N + P:0]) h2 = new;
  holder #(logic [P + N + 1:0]) h3 = new;
  holder #(logic [Q + 3'd2 + 4:0]) h4 = new;
  holder #(logic [$clog2(Q + 3'd2) + 11:0]) h5 = new;
  class d0 #(type T = logic [P ** 4 - 1:0]);
    T v;
  endclass
  d0 #() e0 = new;
  class d1 #(type T = logic [N ** 2 + 3:0]);
    T v;
  endclass
  d1 #() e1 = new;
  class d2 #(type T = logic [N + P:0]);
    T v;
  endclass
  d2 #() e2 = new;
  class d3 #(type T = logic [P + N + 1:0]);
    T v;
  endclass
  d3 #() e3 = new;
  class d4 #(type T = logic [Q + 3'd2 + 4:0]);
    T v;
  endclass
  d4 #() e4 = new;
  class outer #(int W = 1);
    holder #(logic [W + P ** 4 - 1:0]) h0 = new;
    holder #(logic [W + N ** 2 + 3:0]) h1 = new;
    holder #(logic [W + N + P:0]) h2 = new;
    holder #(logic [W + P + N + 1:0]) h3 = new;
    holder #(logic [W + Q + 3'd2 + 4:0]) h4 = new;
    holder #(logic [W + $clog2(Q + 3'd2) + 11:0]) h5 = new;
  endclass
  outer #(3) a = new;
  initial begin
    h0.v = 64'h123456789abcdeff;
    h1.v = 64'h123456789abcdeff;
    h2.v = 64'h123456789abcdeff;
    h3.v = 64'h123456789abcdeff;
    h4.v = 64'h123456789abcdeff;
    h5.v = 64'h123456789abcdeff;
    $display("T|argument %h %h %h %h %h %h",
        h0.v, h1.v, h2.v, h3.v, h4.v, h5.v);
    $display("T|argument bits %0d %0d %0d %0d %0d %0d",
        $bits(h0.v), $bits(h1.v), $bits(h2.v), $bits(h3.v), $bits(h4.v), $bits(h5.v));
    e0.v = 64'h123456789abcdeff;
    e1.v = 64'h123456789abcdeff;
    e2.v = 64'h123456789abcdeff;
    e3.v = 64'h123456789abcdeff;
    e4.v = 64'h123456789abcdeff;
    $display("T|default %h %h %h %h %h",
        e0.v, e1.v, e2.v, e3.v, e4.v);
    $display("T|default bits %0d %0d %0d %0d %0d",
        $bits(e0.v), $bits(e1.v), $bits(e2.v), $bits(e3.v), $bits(e4.v));
    a.h0.v = 64'h123456789abcdeff;
    a.h1.v = 64'h123456789abcdeff;
    a.h2.v = 64'h123456789abcdeff;
    a.h3.v = 64'h123456789abcdeff;
    a.h4.v = 64'h123456789abcdeff;
    a.h5.v = 64'h123456789abcdeff;
    $display("T|inside %h %h %h %h %h %h",
        a.h0.v, a.h1.v, a.h2.v, a.h3.v, a.h4.v, a.h5.v);
    $display("T|inside bits %0d %0d %0d %0d %0d %0d",
        $bits(a.h0.v), $bits(a.h1.v), $bits(a.h2.v), $bits(a.h3.v), $bits(a.h4.v), $bits(a.h5.v));
  end
endmodule

module top;
  sub s ();
endmodule
