// §6.18, §8.25, §23.9: an object that a property's declaration builds with a
// typedef of its class as the type argument has the width that the typedef has
// in that specialization. A value of all ones reads back with N ones when the
// width is N: with more when it is wider, and with fewer when it cuts bits.
class holder #(type T = logic [3:0]);
  T v;
  T q[$];
  function int width();
    logic [255:0] a;
    a = ~256'd0;
    v = a;
    a = v;
    return $countones(a);
  endfunction
  function int queued();
    logic [255:0] a;
    a = ~256'd0;
    q.push_back(a);
    a = q[0];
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
  class agent #(int N = 8);
    localparam int L = N + 2;
    typedef logic [N-1:0] own_t;
    typedef own_t alias_t;
    typedef logic [L-1:0] longer_t;
    holder #(own_t) d = new;
    one #(own_t) o = new;
    two #(own_t) t = new;
    holder #(alias_t) a = new;
    one #(longer_t) l = new;
    static one #(own_t) shared = new;
    one #(own_t) late;
    function new();
      late = new;
    endfunction
    function void show();
      $display("T|package %0d: %0d %0d %0d new() %0d static %0d", N, d.width(), o.h.width(),
               t.o.h.width(), late.h.width(), shared.h.width());
      $display("T|package %0d: queue %0d %0d alias %0d localparam %0d", N, d.queued(),
               t.o.h.queued(), a.width(), l.h.width());
    endfunction
  endclass

  class around #(int W = 4);
    agent #(W * 2) a = new;
  endclass

  class outer #(int N = 7);
    typedef logic [N-1:0] own_t;
    class inner;
      holder #(own_t) d = new;
      two #(own_t) t = new;
    endclass
    inner i = new;
    function void show();
      $display("T|nested %0d: %0d %0d", N, i.d.width(), i.t.o.h.width());
    endfunction
  endclass

  class base #(int N = 8);
    typedef logic [N-1:0] own_t;
  endclass

  class derived #(int M = 3) extends base #(M + 4);
    holder #(own_t) d = new;
    two #(own_t) t = new;
    function void show();
      $display("T|base %0d: %0d %0d queue %0d", M, d.width(), t.o.h.width(), d.queued());
    endfunction
  endclass

  // The typedef has the N of the class that declares it.
  class hiding #(int N = 3) extends base #(N * 5);
    holder #(own_t) d = new;
    two #(own_t) t = new;
    function void show();
      $display("T|hidden %0d: %0d %0d", N, d.width(), t.o.h.width());
    endfunction
  endclass
endpackage

module sub #(parameter int P = 4);
  class local_c #(int N = 6);
    typedef logic [N+P-1:0] own_t;
    holder #(own_t) d = new;
    one #(own_t) o = new;
    two #(own_t) t = new;
    function void show();
      $display("T|module %0d %0d: %0d %0d %0d queue %0d", N, P, d.width(), o.h.width(),
               t.o.h.width(), o.h.queued());
    endfunction
  endclass
  local_c six = new;
  local_c #(9) nine = new;
  initial begin
    #1 six.show();
    nine.show();
  end
endmodule

module fixed #(parameter int P = 4);
  // The range has a constant of the module only.
  class fixed_c;
    typedef logic [P:0] own_t;
    holder #(own_t) d = new;
    one #(own_t) o = new;
    one #(own_t) late;
    function new();
      late = new;
    endfunction
    function void show();
      one #(own_t) l = new;
      $display("T|module constant %0d: %0d %0d new() %0d local %0d", P, d.width(), o.h.width(),
               late.h.width(), l.h.width());
    endfunction
  endclass
  fixed_c c = new;
  initial #P c.show();
endmodule

module top;
  import pk::*;
  agent eight = new;
  agent #(6) six = new;
  agent #(40) forty = new;
  around #(5) ten = new;
  outer seven = new;
  outer #(13) thirteen = new;
  derived d7 = new;
  derived #(9) d13 = new;
  hiding h15 = new;
  hiding #(2) h10 = new;
  sub s ();
  fixed t ();
  fixed #(9) u ();
  initial begin
    #20 eight.show();
    six.show();
    forty.show();
    ten.a.show();
    seven.show();
    thirteen.show();
    d7.show();
    d13.show();
    h15.show();
    h10.show();
  end
endmodule
