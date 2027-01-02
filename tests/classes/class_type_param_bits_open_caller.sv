// A method of an object with an unknown outer argument writes what belongs to
// objects and classes whose types are known.
class item #(type T = logic [2:0]);
  T value;
  static T cell_s;
  struct packed { T a; logic [3:0] b; } ps;
  function void put(int x); value = x; ps.a = x; endfunction
endclass
class cells #(type T = logic [5:0]);
  static T by_key [int];
  static T by_index [2];
  function string of(int x);
    by_key[1] = x; by_index[1] = x;
    return $sformatf("%0d %0d", by_key[1], by_index[1]);
  endfunction
endclass
class outer #(int W = 6);
  class inner;
    cells #(logic [W-1:0]) c;
    function string of_cells(int x); c = new; return c.of(x); endfunction
    function int of_object(item #(logic [5:0]) m, int x); m.value = x; return m.value; endfunction
    function int of_struct(item #(logic [5:0]) m, int x); m.ps.a = x; return m.ps.a; endfunction
    function int of_class(int x);
      item#(logic [5:0])::cell_s = x;
      return item#(logic [5:0])::cell_s;
    endfunction
  endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::inner open;
  item #(logic [5:0]) first, later;
  cells by_default;
  initial begin
    open = new; first = new;
    $display("T|written by it %0d %0d %0d",
             open.of_object(first, 300), open.of_class(300), open.of_struct(first, 300));
    later = new;
    later.put(300);
    $display("T|by its own method %0d %0d", later.value, later.ps.a);
    first.ps.a = 300;
    $display("T|from outside %0d", first.ps.a);
    // Elements of static arrays, whichever class uses its own first.
    by_default = new;
    $display("T|static elements %s | %s", by_default.of(500), open.of_cells(500));
    $display("T|static elements %s", by_default.of(500));
  end
endmodule
