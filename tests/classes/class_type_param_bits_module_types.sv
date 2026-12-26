module sub;
  typedef logic [7:0] s8_t;
  typedef logic [15:0] s16_t;
  typedef struct packed { logic [3:0] a; logic [7:0] b; } st_t;
  class C #(type TD = s8_t, type T2 = s16_t, type T3 = st_t);
    function int b1(); return $bits(TD) * 10000 + $bits(T2) * 100 + $bits(T3); endfunction
    static function int b2(); return $bits(TD) * 10000 + $bits(T2) * 100 + $bits(T3); endfunction
    function TD h(TD a, T2 b);
      logic signed [$bits(TD)*2-1:0] w;
      TD l;
      l = '1;
      $display("T|%0d %0d %0d %h", $bits(w), $bits(l), $bits(a), l);
      w = $signed(a) * $signed(b[$bits(TD)-1:0]);
      h = w[$bits(TD)*2-1:$bits(TD)];
    endfunction
    function T3 g(); T3 x; x = '1; return x; endfunction
  endclass
  C c; C #(s16_t, s16_t, s8_t) d; C #(s16_t) e;
  initial begin
    c = new; d = new; e = new;
    $display("T|%0d %0d %0d", c.b1(), d.b1(), e.b1());
    $display("T|%0d %0d %0d", C#()::b2(), C#(s16_t, s16_t, s8_t)::b2(), C#(s16_t)::b2());
    $display("T|%h", c.h(8'h89, 16'h43cd));
    $display("T|%h", d.h(16'h1289, 16'h43cd));
    $display("T|%h", e.h(16'h1289, 16'h43cd));
    $display("T|%h", c.g());
  end
endmodule
module top; sub u(); endmodule
