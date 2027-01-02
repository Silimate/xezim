// A null local or formal hides a property of a base class with its name, and a
// local queue one in an object whose outer argument is unknown.
class item #(type T = logic [2:0]);
  function int local_v(int x); T l; l = x; return l; endfunction
endclass
class base #(type T = logic [1:0]);
  item #(T) h;
endclass
class derived #(int K = 1) extends base #(logic [6:0]);
  function int of_local(int x);
    item #(logic [4:0]) h;
    return h.local_v(x);
  endfunction
  function int of_formal(item #(logic [4:0]) h, int x); return h.local_v(x); endfunction
  function int of_property(int x); return h.local_v(x); endfunction
endclass
class with_queue #(type T = logic [2:0]);
  item #(T) list [$];
  function int of_queue(int x);
    item #(logic [4:0]) list [$];
    list.push_back(null);
    list[0] = new;
    return list[0].local_v(x);
  endfunction
endclass
class outer #(int W = 6);
  class inner;
    with_queue #(logic [W-1:0]) q;
    function new(); q = new; endfunction
  endclass
endclass
module top;
  function int f(); return 12; endfunction
  derived #(2) d;
  outer #(f())::inner open;
  initial begin
    d = new;
    $display("T|local %0d formal %0d property %0d", d.of_local(300), d.of_formal(null, 300),
             d.of_property(300));
    open = new;
    $display("T|queue %0d", open.q.of_queue(300));
  end
endmodule
