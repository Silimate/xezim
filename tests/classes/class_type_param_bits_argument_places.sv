// §7.2, §7.4.2, §8.25, §23.9: a vector class argument that an element or a member
// of a constant sizes, where the constant and the class are in a module instance,
// an interface or a package. By value: a value that fits the type isn't cut.
class holder #(type T = logic [3:0]);
  T v;
  function longint put(longint x);
    v = x;
    return v;
  endfunction
endclass

class other;
  static function int sum(int a [3]);
    return a[0] + a[1] + a[2];
  endfunction
endclass

`define CONSTANTS \
  typedef struct packed {logic [3:0] a; logic [2:0] b;} st_t; \
  typedef struct {int x; byte y;} us_t; \
  localparam int LIST [3] = '{4, 5, 6}; \
  localparam byte GRID [0:1][1:0] = '{'{3, 4}, '{8, 9}}; \
  localparam logic [3:0] NIB [2] = '{4'd7, 4'd11}; \
  localparam logic [1:0][3:0] TWO = 8'hc5; \
  localparam bit [3:0] Q = 5; \
  localparam st_t CF = '{a: 4'd6, b: 3'd5}; \
  localparam us_t US = '{x: 9, y: 4}; \
  localparam st_t CA [2] = '{'{a: 4'd3, b: 3'd2}, '{a: 4'd9, b: 3'd4}}; \
  function automatic int total(int a [3]); \
    return a[0] + a[1] + a[2]; \
  endfunction

// `s` holders have their size, and `f` ones are given values that fit.
`define SIZED(name) \
  class name #(int W = 3, bit [2:0] U = 5); \
    typedef logic [W * 2 - 1:0] v_t; \
    typedef holder #(logic [$bits(v_t) + W:0]) typedef_t; \
    typedef holder #(logic [LIST[2] * 4 - 1:0]) element_t; \
    holder #(logic [W * LIST[2] - 1:0]) s0 = new; \
    holder #(logic [NIB[1] * 4 - 1:0]) s1 = new; \
    holder #(logic [GRID[1][0] + W:0]) s2 = new; \
    holder #(logic [GRID[1][0] * 2:0]) s3 = new; \
    holder #(logic [W * CF.a - 1:0]) s4 = new; \
    holder #(logic [CF.b * 8 - 1:0]) s5 = new; \
    holder #(logic [US.x + W:0]) s6 = new; \
    holder #(logic [LIST[Q - 4] + Q[2:1] + 9:0]) s7 = new; \
    holder #(logic [$size(LIST) + W:0]) s8 = new; \
    holder #(logic [U + 4'sd13 + W:0]) s9 = new; \
    holder #(logic [CA[1].a + W:0]) f0 = new; \
    holder #(logic [CA[1].a * 4 - 1:0]) f1 = new; \
    holder #(logic [total(LIST) + W:0]) f2 = new; \
    holder #(logic [total(LIST) + 3:0]) f3 = new; \
    holder #(logic [other::sum(LIST) + W:0]) f4 = new; \
    holder #(logic [TWO[1] + W:0]) f5 = new; \
    typedef_t f6 = new; \
    element_t f7 = new; \
    function void show(string at); \
      longint x; \
      x = 64'hfedcba987654321f; \
      $display("T|%s %0d element %h %h %h %h", at, W, \
          s0.put(x), s1.put(x), s2.put(x), s3.put(x)); \
      $display("T|%s %0d member %h %h %h", at, W, s4.put(x), s5.put(x), s6.put(x)); \
      $display("T|%s %0d other %h %h %h", at, W, s7.put(x), s8.put(x), s9.put(x)); \
      $display("T|%s %0d fits %h %h %h %h %h %h %h %h", at, W, \
          f0.put(13'h1fff), f1.put(36'hfffffffff), f2.put(19'h7ffff), f3.put(19'h7ffff), \
          f4.put(19'h7ffff), f5.put(16'hffff), f6.put(10'h3ff), f7.put(24'hffffff)); \
    endfunction \
  endclass

module sub;
  `CONSTANTS
  `SIZED(in_module)
  in_module x = new;
  in_module #(9, 2) y = new;
  initial begin
    x.show("module");
    y.show("module");
  end
endmodule

interface ifc;
  `CONSTANTS
  `SIZED(in_interface)
  in_interface x = new;
  in_interface #(9, 2) y = new;
  initial begin
    #1 x.show("interface");
    y.show("interface");
  end
endinterface

package p;
  `CONSTANTS
  `SIZED(in_package)
endpackage

module top;
  sub s ();
  ifc i ();
  p::in_package x = new;
  p::in_package #(9, 2) y = new;
  initial begin
    #2 x.show("package");
    y.show("package");
  end
endmodule
