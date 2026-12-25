// §6.20.2, §6.20.3, §8.25: a type parameter whose default has a constant that selects bits
// of a vector which doesn't end at 0. An object keeps every bit of its default type.
package pk;
  localparam logic [4:1] K = 4'b1011;
  localparam int SIZE = K[2:1];
  class in_package #(type T = logic [SIZE + 3:0]);
    T v;
    function int keeps(int n);
      logic [63:0] all;
      all = 64'hffffffffffffffff >> (64 - n);
      v = all;
      return $countones(v);
    endfunction
  endclass
endpackage

class in_unit #(type T = logic [pk::SIZE + 3:0]);
  T v;
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

class derived extends in_unit;
endclass

module sub;
  localparam int BITS = pk::K[2:1];
  localparam int TWICE = BITS * 2;
  class in_module #(type T = logic [BITS + 3:0], type U = logic [TWICE:0]);
    T v;
    U u;
    function int keeps(int n);
      logic [63:0] all;
      all = 64'hffffffffffffffff >> (64 - n);
      v = all;
      u = all;
      return $countones(v) + 100 * $countones(u);
    endfunction
  endclass
  // §8.25: the parameters of the class have the values of each object.
  class own #(int W = 4, type T = logic [W + 2:0]);
    T v;
    function int keeps(int n);
      logic [63:0] all;
      all = 64'hffffffffffffffff >> (64 - n);
      v = all;
      return $countones(v);
    endfunction
  endclass

  pk::in_package p = new;
  in_unit u = new;
  derived d = new;
  in_module m = new;
  own o4 = new;
  own #(7) o7 = new;
  initial begin
    #1 $display("T|keeps %0d %0d %0d %0d", p.keeps(7), u.keeps(7), d.keeps(7), m.keeps(7));
    $display("T|own %0d %0d", o4.keeps(20), o7.keeps(20));
  end
endmodule

module top;
  sub s ();
endmodule
