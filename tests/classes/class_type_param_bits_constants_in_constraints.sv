package pk; typedef enum logic [4:0] {P0, P1, P2} pen_t; endpackage
module top;
  typedef enum logic [4:0] {A0, A1, A2} en_t;
  class C #(type T = byte, int W = 3);
    localparam int LW = $bits(T);
    localparam int LV = W * 2;
    rand bit [LW-1:0] pr;
    rand bit [15:0] a, b;
    constraint c1 { pr[LW-1] == 1; a == LW + W; b == LV; }
    function int l(); return LW; endfunction
  endclass
  class K #(type T = byte);
    rand bit [$bits(T)-1:0] pr;
    constraint c1 { pr[$bits(T)-1:$bits(T)-2] == 2; }
  endclass
  // The constant is inherited by a class without parameters.
  class E extends C #(shortint, 7);
    function int lw(); return LW; endfunction
    function int lv(); $display("T|lv %0d", LV); return LV; endfunction
  endclass
  class M #(type T = byte, int W = 3);
    localparam int LW = $bits(T);
    localparam int LV = W * 2;
    rand bit [15:0] a, b;
    constraint c1 { a == LW + W; b == LV; }
  endclass
  class F extends M #(shortint, 7);
    rand M #(logic [2:0], 9) h;
    constraint c2 { h.a == LW + LV - 18; }
    function new(); h = new; endfunction
  endclass
  C #(en_t) c3; C #(pk::pen_t, 5) c5; C #(int, 11) c32; C c0; K #(en_t) k3; K #(longint) k64; E e; F f;
  int r;
  initial begin
    c3 = new; c5 = new; c32 = new; c0 = new; k3 = new; k64 = new; e = new; f = new;
    repeat (2) begin
      r = c3.randomize(); $display("T|%0d %0d %0d %0d %0d", r, c3.pr >= 16, c3.a, c3.b, c3.l());
      r = c5.randomize(); $display("T|%0d %0d %0d %0d %0d", r, c5.pr >= 16, c5.a, c5.b, c5.l());
      r = c32.randomize(); $display("T|%0d %0d %0d %0d %0d", r, c32.pr[31], c32.a, c32.b, c32.l());
      r = c0.randomize(); $display("T|%0d %0d %0d %0d %0d", r, c0.pr >= 128, c0.a, c0.b, c0.l());
      r = k3.randomize(); $display("T|%0d %0d", r, k3.pr[4:3]);
      r = k64.randomize(); $display("T|%0d %0d", r, k64.pr[63:62]);
      r = e.randomize(); $display("T|%0d %0d %0d %0d %0d %0d", r, e.pr[15], e.a, e.b, e.lw(), e.lv());
      r = f.randomize(); $display("T|%0d %0d %0d %0d %0d", r, f.a, f.b, f.h.a, f.h.b);
      $display("T|%0d %0d %0d %0d", c3.LW, c32.LV, e.LW, e.LV);
    end
  end
endmodule
