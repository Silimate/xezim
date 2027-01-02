// A property of a typedef whose arguments ask for the width of a parameter.
class item #(type T = logic [2:0], int N = 3);
  T value;
  function string s(int x);
    value = x;
    return $sformatf("%0d %0d %0d", value, N, $bits(T));
  endfunction
endclass
class own #(type T = logic [1:0]);
  typedef item #(T, $bits(T)) item_t;
  typedef item #(.N($bits(T) + 1), .T(logic [$bits(T):0])) wider_t;
  item_t one;
  item_t two [2];
  wider_t wider;
  function void make(); one = new; two[0] = new; wider = new; endfunction
endclass
class derived #(int N = 1) extends own #(logic [N-1:0]); endclass
module top;
  own #(logic [6:0]) p;
  derived #(5) d;
  initial begin
    p = new; p.make();
    $display("T|own method %s | %s | %s", p.one.s(300), p.two[0].s(300), p.wider.s(300));
    p.one = new; p.two[1] = new; p.wider = new;
    $display("T|from outside %s | %s | %s", p.one.s(300), p.two[1].s(300), p.wider.s(300));
    d = new; d.make(); d.two[1] = new;
    $display("T|inherited %s | %s | %s", d.one.s(300), d.two[1].s(300), d.wider.s(300));
  end
endmodule
