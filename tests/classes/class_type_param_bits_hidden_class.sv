// A variable with the name of a class hides the class only from code that can
// see the variable.
class item #(type T = logic [2:0]);
  int id;
  function new(int i = 0); id = i; endfunction
  function int cut(T x); return x; endfunction
endclass
class node;
  int id;
  function new(int i = 0); id = i; endfunction
endclass
class nodes;
  static node list [2];
endclass
class store;
  static item #(logic [6:0]) items [2];
endclass
class other;
  int count;
endclass
package pk;
  class held;
    item #(logic [3:0]) one;
  endclass
  class holder;
    item #(logic [6:0]) one;
  endclass
  holder held = new;
  class user;
    function string s();
      held.one = new(4);
      return $sformatf("%0d cut %0d", held.one.id, held.one.cut(1000));
    endfunction
  endclass
endpackage
class user;
  function void set_node(); nodes::list[1] = new(43); endfunction
  function string s();
    store::items[1] = new(5);
    return $sformatf("%0d cut %0d", store::items[1].id, store::items[1].cut(1000));
  endfunction
endclass
module top;
  other store;
  int nodes = 1000;
  user u;
  pk::user p;
  initial begin
    store = new;
    store.count = 7;
    u = new;
    $display("T|unit %s, variable %0d", u.s(), store.count);
    u.set_node();
    $display("T|number %0d", nodes);
    p = new;
    $display("T|package %s", p.s());
  end
endmodule
