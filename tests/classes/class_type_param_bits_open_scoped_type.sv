// §8.23, §8.25: `C#(W)::t` in a class whose enclosing class gets `W` from a
// function call. A value that fits the type reads back unchanged.
class C #(int N = 2);
  typedef logic [N-1:0] t;
endclass

class outer #(int W = 4);
  class inner;
    C#(W)::t p;
    C#(W)::t a [2];
    C#(W)::t q [$];
    C#(W)::t m [int];
    static C#(W)::t s [2];
    static logic [W-1:0] v [2];
    function void go(logic [11:0] x);
      C#(W)::t l [2];
      C#(W)::t g [2][2];
      p = x;
      a[1] = x;
      q.push_back(x);
      m[3] = x;
      $display("T|%0h %0h %0h %0h", p, a[1], q[$], m[3]);
      s = '{x, x + 1};
      v = '{x + 2, x};
      $display("T|%0h %0h, %0h %0h", s[0], s[1], v[0], v[1]);
      s = '{default: x};
      v = '{default: x};
      $display("T|%0h %0h, %0h %0h", s[0], s[1], v[0], v[1]);
      l = '{x, x + 1};
      g = '{'{x, x + 1}, '{x + 2, x + 3}};
      $display("T|%0h %0h, %0h %0h", l[0], l[1], g[0][1], g[1][0]);
      l = '{default: x};
      g[1][1] = x;
      $display("T|%0h %0h", l[1], g[1][1]);
    endfunction
  endclass
endclass

module top;
  function automatic int twelve();
    return 12;
  endfunction
  outer #(twelve())::inner k;
  outer #(12)::inner n;
  initial begin
    k = new; n = new;
    k.go(12'h005); k.go(12'hcd4);
    n.go(12'h005); n.go(12'hcd4);
  end
endmodule
