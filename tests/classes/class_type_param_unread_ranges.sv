// §8.25, §11.5.1: a type whose range has a part-select of a constant, handed on by a class. No
// value may lose bits.
class holder #(type T = logic [3:0]); T v; function int keeps(); logic [255:0] a = '1; v = a; a = v; return $countones(a); endfunction endclass
// The class of a module instance.
module instance_class;
  localparam logic [5:2] KO = 4'b1011;
  localparam int KL = KO[5:2] - 4;
  class handing #(type T = byte); holder #(T) h = new; endclass
  class sizing #(type T = byte); holder #(logic [$bits(T)-1:0]) s = new; holder #(T) h = new; endclass
  class user #(int X = 0);
    handing #(logic [KL:0]) a = new; sizing #(logic [KL:0]) b = new; handing #(logic [KL:0]) l;
    function void show(); l = new; $display("T|instance %b %b %b %b", a.h.keeps() >= 8, b.s.keeps() >= 8, b.h.keeps() >= 8, l.h.keeps() >= 8); endfunction
  endclass
  user u = new;
  initial #1 u.show();
endmodule
module top;
  localparam logic [5:2] KO = 4'b1011;
  localparam KL = KO[5:2] - 4;
  localparam int KI = KO[5:2] - 3;
  class handing #(type T = byte, string S = "a[K:0]"); holder #(T) h = new; function string w(int bits); return $sformatf("%b %s", h.keeps() >= bits, S); endfunction endclass
  class user #(int W = 0); handing #(logic [KL:0]) a = new; handing #(logic [KI:0]) b = new; handing #(logic [KO[5:2]:0]) c = new; handing #(logic [7:0]) d = new; endclass
  user u;
  user #(3) v;
  instance_class i ();
  initial begin
    u = new;
    v = new;
    $display("T|%s, %s, %s", u.a.w(8), u.b.w(9), u.c.w(12));
    $display("T|%s, %s, %s", v.a.w(8), v.b.w(9), v.c.w(12));
    $display("T|%0d %0d", u.d.h.keeps(), $bits(u.d.h.v));
  end
endmodule
