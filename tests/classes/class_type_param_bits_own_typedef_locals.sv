// §6.18, §8.25, §23.9: an object that a method builds for a local has the
// width of a typedef of the method's class in the running specialization. A
// value of all ones reads back with N ones when the width is N: with more when
// it is wider, and with fewer when it cuts bits.
class holder #(type T = logic [3:0]);
  T v;
  function int width();
    logic [255:0] a;
    a = ~256'd0;
    v = a;
    a = v;
    return $countones(a);
  endfunction
endclass

class one #(type T = logic [3:0]);
  holder #(T) h = new;
endclass

class two #(type T = logic [3:0]);
  one #(T) o = new;
endclass

package pk;
  class base #(int N = 8);
    typedef logic [N-1:0] base_t;
  endclass

  class agent #(int N = 8) extends base #(12);
    typedef logic [N-1:0] own_t;
    function void in_function();
      holder #(own_t) d;
      one #(own_t) o;
      two #(own_t) t = new;
      holder #(own_t) i = new;
      d = new;
      o = new;
      $display("T|function %0d: %0d %0d %0d %0d", N, d.width(), o.h.width(), t.o.h.width(),
               i.width());
    endfunction
    function automatic void in_block();
      for (int k = 0; k < 2; k++) begin
        holder #(own_t) d;
        one #(own_t) o = new;
        d = new();
        if (k == 1) $display("T|block %0d: %0d %0d", N, d.width(), o.h.width());
      end
    endfunction
    task in_task();
      holder #(own_t) d;
      one #(own_t) o;
      two #(own_t) t = new;
      #1 d = new;
      o = new;
      #1 $display("T|task %0d: %0d %0d %0d", N, d.width(), o.h.width(), t.o.h.width());
    endtask
    static function void in_static_function();
      holder #(own_t) d;
      one #(own_t) o;
      two #(own_t) t = new;
      d = new;
      o = new;
      $display("T|static function %0d: %0d %0d %0d", N, d.width(), o.h.width(), t.o.h.width());
    endfunction
    static task in_static_task();
      holder #(own_t) d;
      one #(own_t) o = new;
      #1 d = new;
      $display("T|static task %0d: %0d %0d", N, d.width(), o.h.width());
    endtask
    // The base has another N.
    function void inherited();
      holder #(base_t) d;
      one #(base_t) o = new;
      d = new;
      $display("T|inherited %0d: %0d %0d", N, d.width(), o.h.width());
    endfunction
  endclass

  // Its methods run for an object of a class with other parameters.
  class derived #(int M = 3) extends agent #(M + 6);
  endclass
endpackage

module sub #(parameter int P = 4);
  class local_c #(int N = 6);
    typedef logic [N+P-1:0] own_t;
    function void in_function();
      holder #(own_t) d;
      one #(own_t) o;
      two #(own_t) t = new;
      d = new;
      o = new;
      $display("T|module function %0d: %0d %0d %0d", N, d.width(), o.h.width(), t.o.h.width());
    endfunction
    task in_task();
      holder #(own_t) d;
      one #(own_t) o = new;
      #1 d = new;
      $display("T|module task %0d: %0d %0d", N, d.width(), o.h.width());
    endtask
    static function void in_static_function();
      holder #(own_t) d = new;
      one #(own_t) o;
      o = new;
      $display("T|module static function %0d: %0d %0d", N, d.width(), o.h.width());
    endfunction
  endclass
  local_c six = new;
  local_c #(9) nine = new;
  initial begin
    #100 six.in_function();
    six.in_task();
    local_c#(6)::in_static_function();
    nine.in_function();
    nine.in_task();
    local_c#(9)::in_static_function();
  end
endmodule

module top;
  import pk::*;
  agent eight = new;
  agent #(40) forty = new;
  derived nine = new;
  sub s ();
  initial begin
    eight.in_function();
    eight.in_block();
    eight.in_task();
    agent#(8)::in_static_function();
    agent#(8)::in_static_task();
    eight.inherited();
    forty.in_function();
    forty.in_block();
    forty.in_task();
    agent#(40)::in_static_function();
    agent#(40)::in_static_task();
    forty.inherited();
    nine.in_function();
    nine.in_task();
    nine.in_static_function();
    nine.inherited();
  end
endmodule
