// A method of a class of a module uses the variables of its own instance: a
// static one too, and also when the caller has a variable of the same name.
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
  int count;
  class user;
    static function int both(int i);
      store.one = new(i);
      count = i;
      return store.one.cut(1000);
    endfunction
    function int dynamic(int i); store.one = new(i); return store.one.cut(1000); endfunction
    function int gid(); return store.one.id; endfunction
  endclass
  user u;
  initial begin store = new; u = new; end
endmodule
module top;
  child #(6) a(1'b0);
  child #(10) b(1'b0);
  child #(7) c(1'b0);
  initial begin : own
    int store;
    #1;
    $display("T|static %0d %0d %0d", a.u.both(1), b.u.both(2), c.u.both(3));
    $display("T|written %0d %0d %0d", a.count, b.count, c.count);
    // Each number is also the handle of an object.
    for (int i = 1; i < 6; i++) begin
      store = i;
      $display("T|own %0d: %0d %0d %0d", i, a.u.dynamic(i), b.u.dynamic(i + 1), c.u.dynamic(i + 2));
      $display("T|items %0d %0d %0d", a.u.gid(), b.u.gid(), c.u.gid());
    end
  end
endmodule
