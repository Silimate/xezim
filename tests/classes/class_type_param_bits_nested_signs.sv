// §8.25, §11.8.1, §13.5: a nested class that extends a class with the outer
// one's `T`, bound to a signed vector. An unsigned actual narrower than `T` stays
// positive in a formal of that type, whoever calls the method.
class base #(type T = logic [2:0]);
  T kept;
  function longint val(T x); return longint'(x); endfunction
  virtual function longint keep(T x); kept = x; return longint'(kept); endfunction
  function longint inner(logic [7:0] a, b); return val(a - b); endfunction
  function longint literals(); return val(8'd200) * 1000 + val(8'shf0) + val(1'b1); endfunction
  function bit less(T a, T b); return a < b; endfunction
  function longint copy(T x); T y = x; return longint'(y); endfunction
  static function longint stat(T x); return longint'(x); endfunction
  task put(T x, output longint o); o = longint'(x); endtask
endclass
class outer #(type T = int);
  class in extends base #(T); endclass
  class in2 extends in; endclass
  in n = new;
  in2 m = new;
  base #(T) p = new;
endclass
module top;
  outer #(logic signed [8:0]) o9 = new;
  outer #(bit signed [15:0]) o16 = new;
  outer #(int) oi = new;
  outer #(byte) ob = new;
  logic [7:0] a, b;
  logic [8:0] c = 9'h1f0;
  longint put;
`define ROW(s, h) h.put(a, put); \
  $display("T|%s %0d | %0d %0d %0d | %0d %0d %0d | %0d %0d | %0d %0d %0d | %0d", s, i, h.val(a), h.val(-5), h.val(a - b), \
           h.keep(a), h.inner(a, b), h.literals(), h.less(a, 8'd3), h.less(-1, 8'd3), h.copy(a), h.stat(a), put, h.val(c));
  initial begin
    for (int i = 0; i < 40; i++) begin
      a = 200 + i;
      b = i;
      if (i inside {0, 39}) begin
        `ROW("n9", o9.n)
        `ROW("m9", o9.m)
        `ROW("p9", o9.p)
        `ROW("n16", o16.n)
        `ROW("ni", oi.n)
        `ROW("nb", ob.n)
      end else begin
        put = o9.n.inner(a, b) + o9.m.inner(a, b) + o16.n.inner(a, b) + o9.n.literals() + o16.n.keep(a);
        put += o9.n.less(a, b) + o16.n.less(a, b);
        put += o9.n.copy(a) + o9.m.keep(a);
      end
    end
    $finish;
  end
endmodule
