// §8.23, §8.25: the size of an input port as the argument of `outer`. A value
// that fits the type reads back unchanged.
class outer #(int W = 4, type T = bit [W-1:0]);
  class inner;
    T t;
    T q [$];
    function void go(string name, int v);
      T l;
      t = v;
      l = v;
      q.push_back(v);
      $display("T|%s %0h %0h %0h", name, t, l, q[0]);
    endfunction
  endclass
endclass

module sub #(int N = 8) (input logic [N-1:0] d, input bit [N:0] e);
  outer #($bits(d))::inner k;
  outer #($size(e) + 1)::inner m;
  initial begin
    #N;
    k = new; m = new;
    k.go("d", (1 << N) - 2);
    m.go("e", (1 << N) + 5);
  end
endmodule

module top;
  logic [9:0] a;
  bit [10:0] b;
  logic [5:0] c;
  sub #(10) s1 (a, b);
  sub #(5) s2 (c[4:0], c);
endmodule
