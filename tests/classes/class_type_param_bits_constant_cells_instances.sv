// §6.20.4, §8.25, §23.9: a constant that a class and its base both declare, in classes of a module with two instances,
// read first in a loop of a class that extends `C #(30)` and then in one of C
module sub;
  int id;
  class A #(int W = 4); localparam int J = W + 64; endclass
  class C #(int W = 7) extends A #(10);
    localparam int J = W * 3 + 70;
    function int sum(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  class O extends C #(30);
    function int mine(int n); int s; s = 0; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  O o = new;
  initial begin
    #1 #(id) $display("T|instance %0d: %0d %0d", id, o.mine(3), o.sum(3));
  end
endmodule

module top;
  sub s1 (), s2 ();
  initial begin
    s1.id = 1; s2.id = 2;
  end
endmodule
