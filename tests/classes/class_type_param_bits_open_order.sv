// An object of the default type and one with an unknown outer argument have
// one static and one declaration of a packed struct, whichever is used first.
class item #(type T = logic [5:0]);
  static T cell_s;
  struct packed { T a; logic [3:0] b; } ps;
  function string s(int x);
    cell_s = x; ps.a = x;
    return $sformatf("%0d %0d", cell_s, ps.a);
  endfunction
endclass
// The same class again, for the other order.
class item2 #(type T = logic [5:0]);
  static T cell_s;
  struct packed { T a; logic [3:0] b; } ps;
  function string s(int x);
    cell_s = x; ps.a = x;
    return $sformatf("%0d %0d", cell_s, ps.a);
  endfunction
endclass
class outer #(int W = 6);
  class inner;
    item #(logic [W-1:0]) a;
    item2 #(logic [W-1:0]) b;
    function string s(int x); a = new; return a.s(x); endfunction
    function string s2(int x); b = new; return b.s(x); endfunction
  endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::inner open;
  item d;
  item2 d2;
  initial begin
    open = new; d = new; d2 = new;
    repeat (2) $display("T|open first %s | %s", open.s(500), d.s(500));
    repeat (2) $display("T|default first %s | %s", d2.s(500), open.s2(500));
  end
endmodule
