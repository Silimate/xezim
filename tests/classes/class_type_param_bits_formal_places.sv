// §7.2, §8.25, §13.5, §23.9: a method formal that `$bits` of a class type and a part
// of a constant size, where the class is in a module instance, an interface or a
// package. By value: an actual that fits the formal isn't cut. Constants of the same
// names around the instances have other values.
`define CONSTANTS(n, m) \
  typedef struct packed {logic [3:0] a; logic [2:0] b;} st_t; \
  typedef struct {int x; byte y;} us_t; \
  localparam bit [3:0] Q = n; \
  localparam int LIST [3] = '{n, n, n}; \
  localparam st_t CF = '{a: n, b: m}; \
  localparam us_t US = '{x: n, y: m}; \
  localparam st_t CA [2] = '{'{a: n, b: m}, '{a: n, b: m}};

`define METHODS(name) \
  class name #(int W = 3, type T = logic [W-1:0]); \
    typedef T w_t; \
    function longint f0(logic [$bits(w_t) * CF.a - 1:0] x); return x; endfunction \
    function longint f1(logic [$bits(w_t) + US.x + 8:0] x); return x; endfunction \
    function longint f2(logic [$bits(w_t) * LIST[2] - 1:0] x); return x; endfunction \
    function longint f3(logic [CA[1].a * 2 + $bits(w_t):0] x); return x; endfunction \
    function longint f4(logic [$bits(w_t) + Q + 8:0] x); return x; endfunction \
    static function longint s0(logic [$bits(w_t) * CF.a - 1:0] x); return x; endfunction \
    static function longint s1(logic [$bits(w_t) + US.x + 8:0] x); return x; endfunction \
    longint got; \
    task t0(input logic [$bits(w_t) * CF.a - 1:0] x); got = x; endtask \
    task t1(input logic [$bits(w_t) + US.x + 8:0] x); got = x; endtask \
    static task st(input logic [$bits(w_t) * CF.a - 1:0] x, string at); \
      $display("T|%s static task %h", at, x + 64'd0); \
    endtask \
    task show(string at); \
      $display("T|%s functions %h %h %h %h %h", at, f0(18'h2abcd), f1(18'h2abcd), \
          f2(18'h2abcd), f3(16'habcd), f4(18'h2abcd)); \
      $display("T|%s static %h %h", at, s0(18'h2abcd), s1(18'h2abcd)); \
      t0(18'h2abcd); \
      $write("T|%s tasks %h", at, got); \
      t1(18'h2abcd); \
      $display(" %h", got); \
      st(18'h2abcd, at); \
    endtask \
  endclass

module sub;
  `CONSTANTS(6, 5)
  `METHODS(in_module)
  in_module x = new;
  in_module #(9, byte) y = new;
  initial begin
    x.show("module");
    y.show("module");
  end
endmodule

interface ifc;
  `CONSTANTS(6, 5)
  `METHODS(in_interface)
  in_interface x = new;
  in_interface #(9, byte) y = new;
  initial begin
    #1 x.show("interface");
    y.show("interface");
  end
endinterface

package p;
  `CONSTANTS(6, 5)
  `METHODS(in_package)
endpackage

module sibling;
  `CONSTANTS(1, 2)
endmodule

module top;
  `CONSTANTS(2, 1)
  sub s ();
  ifc i ();
  sibling n ();
  p::in_package x = new;
  p::in_package #(9, byte) y = new;
  initial begin
    #2 x.show("package");
    y.show("package");
  end
endmodule
