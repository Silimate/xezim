class In #(type T = byte, int N = 8);
  logic [N-1:0] q = '1;
  logic [$bits(T)-1:0] p = '1;
  function int bits(); return $bits(T); endfunction
  static function int sbits(); return $bits(T) * 100 + N; endfunction
  function string s(); return $sformatf("%h %h %0d %0d", q, p, bits(), sbits()); endfunction
endclass
class M0 #(type U = int, int K = 5) extends In #(logic [$bits(U)+K-1:0], K); endclass
class M1 #(type V = int, int J = 4) extends M0 #(logic [$bits(V)*2-1:0], J + 1); endclass
class M2 extends M1 #(byte, 3); endclass
class M3 extends M0; endclass
class M4 #(int Q = 6) extends M1 #(logic [Q-1:0], Q); endclass
class M5 #(type A = shortint) extends In #(A, $bits(A)); endclass
class M6 #(type A = shortint) extends In #(logic [$bits(A)-1:0], $bits(A) * 2); endclass
class H #(type B = logic [2:0], int L = 3);
  M0 #(B, L) a = new;
  M1 #(B, L) b = new;
  M4 #(L) c = new;
  M5 #(B) d = new;
  M6 #(B) e = new;
  M1 #(logic [$bits(B)+L-1:0], $bits(B)) f;
  function new(); f = new; endfunction
endclass

module top;
  M0 a0 = new; M0 #(byte, 3) a1 = new;
  M1 b0 = new; M1 #(byte, 3) b1 = new;
  M2 c0 = new; M3 c1 = new;
  M4 d0 = new; M4 #(9) d1 = new;
  M5 e0 = new; M5 #(byte) e1 = new;
  M6 f0 = new; M6 #(byte) f1 = new;
  H h0 = new; H #(byte, 6) h1 = new;
  initial begin
    $display("T|a %s | %s", a0.s(), a1.s());
    $display("T|b %s | %s", b0.s(), b1.s());
    $display("T|c %s | %s", c0.s(), c1.s());
    $display("T|d %s | %s", d0.s(), d1.s());
    $display("T|e %s | %s", e0.s(), e1.s());
    $display("T|f %s | %s", f0.s(), f1.s());
    $display("T|h0 %s | %s | %s", h0.a.s(), h0.b.s(), h0.c.s());
    $display("T|h1 %s | %s | %s", h0.d.s(), h0.e.s(), h0.f.s());
    $display("T|h2 %s | %s | %s", h1.a.s(), h1.b.s(), h1.c.s());
    $display("T|h3 %s | %s | %s", h1.d.s(), h1.e.s(), h1.f.s());
    $finish;
  end
endmodule
