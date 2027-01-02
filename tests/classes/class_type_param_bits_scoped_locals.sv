// §8.23, §8.25: `C#(W)::t` as the type of a local, a result, a static property
// and a queue, `C#($bits(T))::t`, and the label of an enum of `C#(W)` in `%p`.
class C #(int N = 2);
  typedef logic [N-1:0] t;
  typedef enum logic [N-1:0] {ZERO, ONE} enum_t;
endclass

class user #(int W = 3, type T = logic [2:0]);
  typedef C#(W)::enum_t enum_t;
  static C#($bits(T))::t s;
  C#($bits(T))::t p;
  C#(W)::t q [$];
  enum_t e;
  function C#(W)::t by_local(logic [27:0] v);
    C#(W)::t l;
    l = v;
    return l;
  endfunction
  function C#(W)::t by_wide(logic [27:0] v);
    logic [27:0] l;
    l = v;
    return l;
  endfunction
  function void go(logic [27:0] x);
    C#(W)::t l;
    l = by_local(x);
    $display("T|%0d local %h %h %h", W, by_local(x), by_wide(x), l);
    s = x;
    p = x;
    q = '{x, x + 1};
    q.push_back(x + 2);
    $display("T|%0d store %h %h, %h %h %h", W, s, p, q[0], q[1], q[2]);
    e = enum_t'((1 << W) + 1);
    $display("T|%0d enum %p %h", W, e, e);
  endfunction
endclass

class outer #(int W = 3, type T = logic [2:0]);
  class inner;
    C#($bits(T))::t q [$];
    C#(W)::t r [$];
    function void go(logic [27:0] x);
      q = '{x, x + 1};
      r = '{x, x + 1};
      $display("T|%0d nested %h %h, %h %h", W, q[0], q[1], r[0], r[1]);
    endfunction
  endclass
endclass

module top;
  user #(12, logic [11:0]) a;
  user #(5, logic [6:0]) b;
  user c;
  outer #(12, logic [11:0])::inner n;
  initial begin
    a = new; b = new; c = new; n = new;
    a.go(28'habcdef1); b.go(28'h11); c.go(28'habcdef1); a.go(28'h5);
    n.go(28'habcdef1);
  end
endmodule
