// A class of a module sees the variables of that module, whoever calls it.
class item #(type T = logic [2:0]);
  int id;
  function new(int i = 0); id = i; endfunction
  function int cut(int x); T l; l = x; return l; endfunction
endclass
class store #(type T = logic [2:0]);
  item #(T) one;
endclass
module child #(int W = 7)(input logic x);
  localparam int Z = 1;
  store #(logic [W-1:0]) store;
  class user;
    function int cut(int x); store.one = new(2); return store.one.cut(x); endfunction
  endclass
  user u;
  initial begin store = new; u = new; end
endmodule
interface bus;
  localparam int Z = 1;
  store #(logic [6:0]) store;
  class user;
    function int cut(int x); store.one = new(2); return store.one.cut(x); endfunction
  endclass
  user u;
  initial begin store = new; u = new; end
endinterface
module top;
  child #(6) a(1'b0);
  child #(10) b(1'b0);
  child #(7) c(1'b0);
  bus i();
  if (1) begin : g
    store #(logic [7:0]) store;
    class user;
      function int cut(int x); store.one = new(2); return store.one.cut(x); endfunction
    endclass
    user u;
    initial begin store = new; u = new; end
  end
  initial begin
    #1;
    $display("T|instances %0d %0d %0d", a.u.cut(1000), b.u.cut(1000), c.u.cut(1000));
    $display("T|again %0d %0d %0d", c.u.cut(1000), a.u.cut(1000), b.u.cut(1000));
    $display("T|interface %0d", i.u.cut(1000));
    $display("T|block %0d", g.u.cut(1000));
  end
endmodule
