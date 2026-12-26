// §6.20.3, §8.25: packed ranges sized by `$bits` of a typedef of the class, its
// base or the module, or of a vector that a parameter sizes.
module sub #(int W = 6);
  typedef logic [W-1:0] m_t;
  class user;
    logic [$bits(m_t):0] p;
    function void show(); p = '1; $display("T|module %h %0d", p, $bits(p)); endfunction
  endclass
  user u;
  initial begin #W u = new; u.show(); end
endmodule
class base #(int BW = 3, type BT = byte);
  typedef logic [BW-1:0] v_t;
  typedef struct packed { v_t a; BT b; } bs_t;
endclass
class item #(int W = 4, type T = byte) extends base #(W, T);
  localparam int L = W + 1;
  typedef logic [W-1:0] w_t;
  typedef struct packed { w_t a; T b; } s_t;
  typedef logic [$bits(w_t)*2-1:0] y_t;
  typedef struct packed { y_t a; logic b; } z_t;
  logic [$bits(w_t):0] a; logic [$bits(s_t)-1:0] b; logic [$bits(v_t)-1:0] c; logic [$bits(bs_t)-1:0] d;
  y_t e; z_t f; struct packed { logic [$bits(w_t)-1:0] x; } g; logic [$bits(w_t)-1:0] q [$]; static y_t s;
  logic [$bits(logic [W-1:0])*2-1:0] v; logic [$bits(bit [L-1:0])-1:0] l; logic [$bits(logic [BW-1:0]):0] h;
  function void show();
    $display("T|bits %0d %0d %0d %0d %0d %0d %0d", $bits(a), $bits(b), $bits(c), $bits(d), $bits(e), $bits(f), $bits(s));
    a = '1; b = '1; c = '1; d = '1; e = '1; f = '1; g = '1; q.push_back('1); s = '1;
    $display("T|full %h %h %h %h %h %h %h %h %h", a, b, c, d, e, f, g, q[0], s);
    v = '1; l = '1; h = '1;
    $display("T|vector %h %h %h", v, l, h);
    a = 5; b = 6; e = 7; f.a = 9; s = 11; v = 12;
    $display("T|fits %0d %0d %0d %0d %0d %0d", a, b, e, f.a, s, v);
  endfunction
endclass
module top;
  sub #(9) s9 (); sub s6 ();
  item #(12, logic [19:0]) wide; item #(5, bit [2:0]) slim; item same;
  initial begin
    wide = new; slim = new; same = new;
    wide.show(); slim.show(); same.show();
  end
endmodule
