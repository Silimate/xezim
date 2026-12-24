// §8.23, §8.25, §13.4.3: the enclosing class of each `inner` gets an argument
// from a function call. Its value sizes the object, as a literal does.
function automatic int width(int w);
  $display("T|not shown: §13.4.3 ignores this call");
  return w;
endfunction

class C #(int N = 2);
  typedef logic [N-1:0] t;
endclass

// A parameter with a known argument keeps its size.
class known #(int W = 4, int N = 8);
  class inner;
    logic [N-1:0] p;
    C #(N)::t s;
    function void go();
      logic [N-1:0] c;
      C #(N)::t l;
      c = 8'hff;
      c = c + 1;
      p = 12'hfff;
      l = 12'habc;
      s = 12'habc;
      $display("T|known %0d %h, %h %h", c, p, l, s);
    endfunction
  endclass
endclass

// A value wider than 64 bits.
class wide #(int W = 128);
  class inner;
    logic [W-1:0] p;
    function logic [W-1:0] id(logic [W-1:0] v);
      return v;
    endfunction
    function void go(logic [127:0] v);
      logic [W-1:0] l;
      l = v;
      p = v;
      $display("T|wide %h %h %h", l, p, id(v));
    endfunction
  endclass
endclass

// `T` has a size of its own.
class bound #(int W = 4, type T = byte);
  class inner;
    T q [$];
    function void go();
      T a [2];
      T l [$];
      a[0] = 300;
      q = '{1'b1 + 1'b1};
      l = '{1'b1 + 1'b1, 100};
      $display("T|bound %0d %0d, %0d %0d", a[0], q[0], l[0], l[1]);
      a = '{1'b1 + 1'b1, 100};
      $display("T|bound %0d %0d", a[0], a[1]);
    endfunction
  endclass
endclass

// A bit is stored first, in an element that has no value yet.
class bits #(int W = 4);
  class inner;
    bit [W-1:0] a [2];
    bit [W-1:0] n [2][2];
    bit [W-1:0] m [int];
    logic [W-1:0] d [];
    function void go();
      a[0][2] = 1'b1;
      n[1][0][W-1 -: 4] = 4'h9;
      m[3][W-1] = 1'b1;
      d = new [1];
      d[0] = '0;
      d[0][W-1] = 1'b1;
      $display("T|bits %0h %0h %0h %0h", a[0], n[1][0], m[3], d[0]);
    endfunction
  endclass
endclass

// The size counts in an expression, also when it is the default's.
class sums #(int W = 4);
  class inner;
    logic [W-1:0] p;
    function void go(string n);
      logic [W-1:0] l;
      l = '1;
      p = l + 1;
      $display("T|%s %0d %b %h %h", n, p, &l, {l, l}, ~p);
      p = '1;
      p++;
      l = 3;
      $display("T|%s %0d %b %0d", n, p, l == W'(16'h0f03) & W'(3), $bits({l, p}));
    endfunction
  endclass
endclass

module top;
  known #(width(12))::inner k;
  wide #(width(128))::inner w;
  bound #(width(12))::inner b;
  bits #(width(12))::inner s;
  sums #(width(4))::inner same;
  sums #(width(9))::inner other;
  initial begin
    k = new; w = new; b = new; s = new; same = new; other = new;
    k.go();
    w.go(128'h0123456789abcdeffedcba9876543210);
    b.go();
    s.go();
    same.go("same");
    other.go("other");
  end
endmodule
