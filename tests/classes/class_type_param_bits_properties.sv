class C #(type T = byte);
  typedef logic [$bits(T)*2-1:0] w_t;
  typedef struct packed { T a; logic [$bits(T):0] b; } s_t;
  logic [$bits(T)-1:0] p;
  logic signed [$bits(T)/2:0] h;
  logic [1:0][$bits(T)-1:0] m;
  w_t w;
  s_t s;
  logic [$bits(s_t)-1:0] sb;
  logic [$bits(T)-1:0] f [2], q [$], a [int];
  static logic [1:0][$bits(T)-1:0] st;
  static T [1:0] tt;
  function void set(longint x);
    p = x; h = x; m = {x, x}; w = x; s = '1; sb = '1; f[1] = x; q.push_back(x); a[7] = x;
    st = x; st[1] = 5; tt = x; tt[0] = 6;
  endfunction
  function void show();
    $display("T|%h %h %h %h %h %h", p, h, m, w, s, sb);
    $display("T|%h %h %h %h %h", f[1], q[$], a[7], st, tt);
    $display("T|%0d %0d %0d %0d %0d", $bits(p), $bits(m), $bits(w), $bits(s), $bits(st));
  endfunction
endclass
module top;
  C c0;
  C #(int) c1;
  C #(logic [4:0]) c2;
  initial begin
    c0 = new; c1 = new; c2 = new;
    c0.set(64'h123456789abcdef5); c1.set(64'h123456789abcdef5); c2.set(64'h123456789abcdef5);
    c0.show(); c1.show(); c2.show();
    c1.p[31:28] = 4'h1; c1.st = '1; C#(int)::tt = 9;
    c1.show(); c0.show();
  end
endmodule
