// §8.25, §10.8: an argument is assigned to its parameter. Arguments that give one value name one
// specialization, however they are written.
package pk;
  localparam int K = 5;
  function automatic int f(int x); return x + 1; endfunction
  class b #(bit [3:0] B = 1); static int count = 0; function new(); count++; endfunction function string w(); return $sformatf("%0d/%0d", B, count); endfunction static function int made(); return count; endfunction endclass
  class s #(byte B = 1, string S = "m"); static int count = 0; function new(); count++; endfunction function string w(); return $sformatf("%0d/%0d", B, count); endfunction endclass
  class q #(longint unsigned B = 1, bit [63:0] C = 2, logic [39:0] D = 3); static int count = 0; function new(); count++; endfunction function string w(); return $sformatf("%0h/%0h/%0h/%0d", B, C, D, count); endfunction endclass
  class l #(longint A = 1, int B = 2, string S = "m"); static int count = 0; function new(); count++; endfunction function string w(); return $sformatf("%0h/%0d/%0d", A, B, count); endfunction endclass
  class user #(int W = 4); localparam longint H = 64'sh1_0000_0000;
    b #(K + W) x0; b #(f(W) + 4) x1; b #(9) x2; b #(25) x3; b #(W + 21) x4;
    s #(K + 300 - W) y0; s #(f(W) + 40) y1; s #(45) y2; s #(-211) y3;
    q #(-1, -1, -1) p0; q #(W - 5, W - 5, W - 5) p1; q #(f(W) - 6, f(W) - 6, f(W) - 6) p2;
    l #(H + W, -W) z0; l #(64'sh1_0000_0004, -4) z1; l #(-H, W - 8) z2; l #(-64'sh1_0000_0000, -4) z3;
    function new(); x0 = new; x1 = new; x2 = new; x3 = new; x4 = new; y0 = new; y1 = new; y2 = new; y3 = new; p0 = new; p1 = new; p2 = new; z0 = new; z1 = new; z2 = new; z3 = new; endfunction
    function void show();
      $display("T|b %s %s %s %s %s", x0.w(), x1.w(), x2.w(), x3.w(), x4.w());
      $display("T|s %s %s %s %s", y0.w(), y1.w(), y2.w(), y3.w());
      $display("T|q %s %s %s", p0.w(), p1.w(), p2.w());
      $display("T|l %s %s %s %s", z0.w(), z1.w(), z2.w(), z3.w());
      $display("T|made %0d %0d %0d %0d", b #(9)::made(), b #(25)::made(), b #(9)::count, b #(25)::count);
    endfunction
  endclass
endpackage
module top;
  import pk::*;
  localparam int W = 4;
  user #(4) u;
  b #(K + W) m0; b #(f(W) + 4) m1; b #(9) m2; b #(25) m3; b #(8'h19) m4; b #(f(W) + 20) m5;
  initial begin
    u = new;
    u.show();
    m0 = new; m1 = new; m2 = new; m3 = new; m4 = new; m5 = new;
    $display("T|module %s %s %s %s %s %s", m0.w(), m1.w(), m2.w(), m3.w(), m4.w(), m5.w());
  end
endmodule
