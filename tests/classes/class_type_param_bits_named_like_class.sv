// A property with the name of its class.
class item #(type T = logic [2:0], int N = 3);
  int id;
  function new(int i = 0); id = i; endfunction
  function string s(); return $sformatf("%0d cut %0d %0d", id, N, cut(300)); endfunction
  function int cut(T x); return x; endfunction
endclass
class cfg #(int W = 2);
  item #(logic [W-1:0], W) one;
  item #(logic [W-1:0], W) two [2];
endclass
class env;
  cfg #(7) cfg;
  function new(); cfg = new; endfunction
  function void make(); cfg.one = new(3); cfg.two[1] = new(4); endfunction
endclass
module top;
  env e;
  initial begin
    e = new; e.make();
    $display("T|property %s | %s", e.cfg.one.s(), e.cfg.two[1].s());
  end
endmodule
