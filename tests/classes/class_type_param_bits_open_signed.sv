// An unsigned value given to a signed type of unknown width keeps its value.
class cells #(type T = logic signed [5:0]);
  static T elems [2];
  function int elem(logic [8:0] x); elems[1] = x; return elems[1]; endfunction
  function int elem_bit(bit x); elems[0] = x; return elems[0]; endfunction
  function int formal(T x); return x; endfunction
  function int from_method(logic [8:0] x); return formal(x); endfunction
  function int in_loop(logic [8:0] x);
    int sum = 0;
    for (int i = 0; i < 400; i++) sum = formal(x);
    return sum;
  endfunction
  function int result(int x); return T'(x); endfunction
endclass
class outer #(int W = 6);
  class inner;
    cells #(logic signed [W-1:0]) four_state;
    cells #(bit signed [W-1:0]) two_state;
    function new(); four_state = new; two_state = new; endfunction
  endclass
endclass
module top;
  function int f(); return 12; endfunction
  outer #(f())::inner open;
  outer #(12)::inner known;
  initial begin
    open = new; known = new;
    $display("T|elements %0d %0d | %0d %0d", open.four_state.elem(9'h1f0),
             open.four_state.elem_bit(1), open.two_state.elem(15), open.two_state.elem_bit(1));
    $display("T|formals %0d %0d | %0d %0d", open.four_state.formal(4'd15),
             open.four_state.from_method(9'h1f0), open.two_state.formal(4'd15),
             open.two_state.from_method(9'h1f0));
    $display("T|loop %0d %0d", open.four_state.in_loop(9'h1f0), open.two_state.in_loop(15));
    $display("T|known %0d %0d %0d %0d", known.four_state.elem(9'h1f0),
             known.four_state.formal(4'd15), known.four_state.in_loop(9'h1f0),
             known.four_state.elem_bit(1));
    $display("T|cast %0d %0d", known.four_state.result(-5), known.two_state.result(-5));
  end
endmodule
