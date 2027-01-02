// A method called through a null handle that a base class declares, with a
// type that names a parameter of the base.
class item #(type T = logic [2:0]);
  function int local_v(int x); T l; l = x; return l; endfunction
  function int result(int x); return T'(x); endfunction
endclass
class base #(type T = logic [1:0]);
  item #(T) h;
  item #(T) list [2];
endclass
class by_value #(int K = 1) extends base #(logic [6:0]);
  function string s(int x);
    return $sformatf("%0d %0d %0d", h.local_v(x), h.result(x), list[1].local_v(x));
  endfunction
endclass
class by_type #(type T = logic [3:0]) extends base #(T);
  function string s(int x);
    return $sformatf("%0d %0d %0d", h.local_v(x), this.h.local_v(x), list[1].local_v(x));
  endfunction
endclass
module top;
  by_value #(5) v;
  by_type #(logic [6:0]) t;
  initial begin
    v = new; t = new;
    $display("T|by value %s", v.s(300));
    $display("T|by type %s", t.s(300));
    $display("T|from outside %0d %0d", v.h.local_v(300), t.h.local_v(300));
  end
endmodule
