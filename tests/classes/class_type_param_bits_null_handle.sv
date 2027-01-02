// A method that uses no property, called through a null handle whose
// declaration gives the type.
class item #(type T = logic [2:0]);
  function int formal(T x); return x; endfunction
  function int local_v(int x); T l; l = x; return l; endfunction
  function int result(int x); return T'(x); endfunction
endclass
class owner;
  item #(logic [5:0]) of_owner;
endclass
class base #(type T = logic [1:0]);
  item #(T) inherited;
endclass
class derived #(type T = logic [3:0]) extends base #(logic [6:0]);
  function string s(int x);
    return $sformatf("%0d %0d %0d", inherited.formal(x), inherited.local_v(x), inherited.result(x));
  endfunction
endclass
module top;
  item #(logic [5:0]) h;
  owner p;
  derived d;
  initial begin
    $display("T|variable %0d %0d %0d", h.formal(300), h.local_v(300), h.result(300));
    p = new;
    $display("T|property %0d %0d %0d", p.of_owner.formal(40), p.of_owner.local_v(40),
             p.of_owner.result(40));
    d = new;
    $display("T|inherited %s", d.s(100));
  end
endmodule
