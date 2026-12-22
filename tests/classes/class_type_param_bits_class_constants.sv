class C #(type T = byte, int HW = $bits(T));
  localparam int L = $bits(T) + 1;
  localparam int M = L * 2;
  static logic [HW-1:0] s;
  function int o(); logic [M-1:0] m; logic [HW-1:0] h; m = '1; h = '1; return $countones(m) * 100 + $countones(h); endfunction
  static function int st(); logic [HW-1:0] h; h = '1; s = '1; return $countones(h) * 100 + $countones(s); endfunction
endclass
class D #(type U = byte) extends C #(U);
  function int d(); logic [HW-1:0] h; logic [L-1:0] l; h = '1; l = '1; return $countones(h) * 100 + $countones(l); endfunction
endclass
class E extends C #(int, 5); endclass
module top;
  C c0; C #(int) c1; D d0; D #(shortint) d1; E e;
  initial begin
    c0 = new; c1 = new; d0 = new; d1 = new; e = new;
    $display("T|%0d %0d %0d %0d %0d", c0.o(), c1.o(), d0.o(), d1.o(), e.o());
    $display("T|%0d %0d %0d %0d", C#()::st(), C#(int)::st(), D#()::st(), D#(shortint)::st());
    $display("T|%0d %0d", d0.d(), d1.d());
    e.s = '1;
    $display("T|%h", e.s);
  end
endmodule
