// A formal of a class method sized by a constant of the scope that declares
// the class (`input logic [W-1:0] x`), where other scopes declare another `W`:
// the instances of a module, a package, the compilation unit, an enum of the
// class, a generate block and the top module (IEEE 1800-2023 §8.23, §23.9,
// §26.3).
typedef enum {UA = 2, UB = 9} ue_t;
localparam int UW = 9;
package p;
  parameter int W = 9, UW = 3;
  localparam int LIM [2] = '{7, 9};
  class C;
    int k;
    function new(input logic [W-1:0] x = 0); k = x; endfunction
    function int f(input logic [W-1:0] x); return x; endfunction
    function int g(input logic [p::W-1:0] x); return x; endfunction
    function int h(input logic [LIM[1]-1:0] x); return x; endfunction
    function int i(input logic [$clog2(1 << W)-1:0] x); return x; endfunction
    task t(input logic [W-1:0] x, output int y); y = x; endtask
  endclass
  class E;
    typedef enum {W = 11} e_t;
    function int f(input logic [W-1:0] x); return x; endfunction
  endclass
endpackage
package q;
  parameter int W = 4;
  class D extends p::C;
    function int d(input logic [W-1:0] x); return x; endfunction
    function int u(input logic [UW-1:0] x, input logic [UB-1:0] y); return x + y; endfunction
  endclass
endpackage
class U;
  function int f(input logic [UW-1:0] x, input logic [UB-1:0] y); return x * 1000 + y; endfunction
endclass

module sub #(parameter int W = 3, parameter int UW = 5) (input logic clk, input logic [11:0] a, input logic [7:0] b);
  localparam int V = W + 1;
  typedef enum {EA = 1, EB = W} et;
  class L;
    int k;
    function new(input logic [W-1:0] x); k = x; endfunction
    function int f(input logic [W-1:0] x); return x; endfunction
    function int v(input logic [V-1:0] x); return x; endfunction
    function int e(input logic [EB-1:0] x); return x; endfunction
    function int u(input logic [UW-1:0] x); return x; endfunction
    static function int s(input logic [W-1:0] x); return x; endfunction
    virtual function int o(input logic [W-1:0] x); return x; endfunction
    task t(input logic [W-1:0] x, output int y); y = x; endtask
    task d(input logic [W-1:0] x, output int y); #1 y = x; endtask
  endclass
  class M extends L;
    function new(); super.new(12'd2001); endfunction
    virtual function int o(input logic [W-1:0] x); return 10000 + super.o(x + 8'd1); endfunction
  endclass
  class P extends p::C;
    function int w(input logic [W-1:0] x); return x; endfunction
  endclass
  if (W > 0) begin : g
    localparam int W = 9;
    class G; function int f(input logic [W-1:0] x); return x; endfunction endclass
    G o = new;
  end
  L l = new(12'd2047); M m = new; L lm; P c = new; int y [4];
  function automatic string r(int n);
    string s;
    for (int i = 0; i < n; i++)
      s = $sformatf("%0d %0d %0d %0d %0d %0d | %0d %0d %0d %0d | %0d %0d %0d %0d", l.f(a), l.f(b + b),
                    l.v(b + b), l.e(b + b), l.u(b + b), L::s(b + b), l.o(b + b), lm.o(b + b), l.k, m.k,
                    c.f(b + b), c.w(b + b), g.o.f(a), g.o.f(b + b));
    return s;
  endfunction
  always @(posedge clk) begin
    lm = m; l = new(12'd2047); l.t(a, y[0]); l.t(b + b, y[1]); l.d(a, y[2]); l.d(b + b, y[3]);
    $display("T|%m %s", r(1));
    $display("T|%m %s", r(40));
    $display("T|%m t %0d %0d %0d %0d", y[0], y[1], y[2], y[3]);
  end
endmodule

// A class nested in the class of a module with a narrow and a wide instance.
module nest #(parameter int W = 3) (input logic [11:0] a);
  class O;
    class I; function int f(input logic [W-1:0] x); return x; endfunction endclass
    I i = new;
  endclass
  O o = new;
  if (W > 8) initial #1 $display("T|%m %0d", o.i.f(a));
endmodule

module top #(parameter int W = 5);
  import p::C;
  logic [2:0] clk = 0; logic [11:0] a = 2047; logic [7:0] b = 200; int y;
  sub #(12) s12(clk[0], a, b);
  sub #(4, 9) s4(clk[1], a, b);
  sub s3(clk[2], a, b);
  nest #(4) n4(a);
  nest #(12) n12(a);
  class T; function int f(input logic [W-1:0] x); return x; endfunction endclass
  T t = new; C c = new; p::E e = new; q::D d = new; U u = new;
  function automatic string r(int n);
    string s;
    for (int i = 0; i < n; i++)
      s = $sformatf("%0d %0d %0d %0d %0d | %0d %0d | %0d %0d %0d %0d | %0d", c.f(b + b), c.g(b + b), c.h(b + b),
                    c.i(b + b), c.f(a), e.f(a), e.f(b + b), d.f(b + b), d.d(b + b), d.u(b + b, b + b), t.f(a),
                    u.f(b + b, b + b));
    return s;
  endfunction
  initial begin
    #5 clk = 1; #5 clk = 3; #5 clk = 7; #5 c.t(b + b, y);
    $display("T|top %s", r(1));
    $display("T|top %s", r(40));
    $display("T|top t %0d", y);
    $finish;
  end
endmodule
