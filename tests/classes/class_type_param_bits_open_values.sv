// §8.23, §8.25: a nested class whose enclosing class gets its arguments from a
// function call. A value that fits its type reads back unchanged and equals the
// same value after a cast (§6.24.1), however it was stored.
class outer #(int W = 3, type T = logic [2:0]);
  class inner;
    typedef logic [W-1:0] vec_t;
    T p;
    static T s;
    T q [$];
    vec_t v [$];
    vec_t d [];
    vec_t m [int];
    function T id(T x);
      T l;
      l = x;
      return l;
    endfunction
    function void go(logic [11:0] x, logic [11:0] y);
      T f [$];
      vec_t w;
      p = x;
      s = x;
      w = x;
      $display("T|%0h %0h %0h %0h", p, s, w, id(x));
      $display("T|%b %b %b %b", p == T'(x), s == T'(x), w == vec_t'(x), id(x) == T'(x));
      q = '{x, y};
      q.push_back(x);
      f = q.find(z) with (z == T'(x));
      $display("T|%0h %0h %0h %0d", q[0], q[1], q[2], f.size());
      v = '{x, y};
      d = '{x, y};
      m = '{3: x, 4: y};
      $display("T|%0h %0h, %0h %0h, %0h %0h", v[0], v[1], d[0], d[1], m[3], m[4]);
      $display("T|%b %b %b", v[1] == vec_t'(y), d[0] == vec_t'(x), m[4] == vec_t'(y));
    endfunction
  endclass
endclass

module top;
  function automatic int twelve();
    return 12;
  endfunction
  outer #(twelve(), logic [11:0])::inner k;
  outer #(12, logic [11:0])::inner n;
  initial begin
    k = new; n = new;
    k.go(12'h005, 12'hef1); k.go(12'hcd4, 12'h5a7);
    n.go(12'h005, 12'hef1); n.go(12'hcd4, 12'h5a7);
  end
endmodule
