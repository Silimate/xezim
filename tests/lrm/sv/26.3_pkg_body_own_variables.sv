// §26.3: the body of an imported package function or task reads its
// package's own variables (an int, an unpacked array, a packed vector and a
// packed struct), also where the calling instance or the top declares
// variables of the same names: through explicit imports, a wildcard import,
// a qualified call and a task that calls a function. A local of the same
// name hides the package's variable, and a task writes the package's. Its
// expected lines are Verilator 5.046's.
package p;
  int state = 7;
  int tab [4] = '{1, 2, 3, 4};
  logic [7:0] vec = 8'hc3;
  typedef struct packed {logic [3:0] a; logic [3:0] b;} s_t;
  s_t cfg = 8'h5a;
  function automatic int fr(int x); return x + state; endfunction
  function automatic int fa(int x); return x + tab[x & 3]; endfunction
  function automatic int fv(int x); return x + vec[x & 7] + vec[7:4]; endfunction
  function automatic int fc(int x); return x + cfg.a; endfunction
  task automatic tr(input int x, output int y); y = x + state; endtask
  task automatic ta(input int x, output int y); y = x + tab[x & 3]; y += fr(x); endtask
  task automatic tv(input int x, output int y);
    int t;
    t = x;
    for (int i = 0; i < 3; i++) t += vec[i] + cfg.b;
    y = t;
  endtask
  task automatic tw(input int x); state = x; endtask
  function automatic int hid(int x); int state; state = x * 2; return state; endfunction
endpackage
module leaf(input logic clk, input int a);
  import p::fr; import p::fa; import p::fv; import p::fc;
  import p::tr; import p::ta; import p::tv; import p::tw; import p::hid;
  int state = 1000;
  int tab [4] = '{100, 200, 300, 400};
  logic [7:0] vec = 8'h01;
  p::s_t cfg = 8'h11;
  int y1, y2, y3, y4, y5, o1, o2, o3, r1, r2;
  assign y1 = fr(a) + 0 * p::state;
  assign y2 = fa(a);
  assign y3 = fv(a);
  assign y4 = fc(a);
  assign y5 = hid(a);
  always @(posedge clk) begin
    tr(a, o1);
    ta(a, o2);
    tv(a, o3);
    r1 <= fr(a) + state;
    r2 <= p::fa(a) + tab[1];
  end
endmodule
module bare(input logic clk, input int a);
  import p::*;
  int y1, y2, y3, y4, o1, o2, o3;
  assign y1 = fr(a) + 0 * state;
  assign y2 = fa(a);
  assign y3 = fv(a);
  assign y4 = fc(a);
  always @(posedge clk) begin
    tr(a, o1);
    ta(a, o2);
    tv(a, o3);
  end
  always @(negedge clk) if (a == 20) tw(50);
endmodule
module top;
  logic clk = 0;
  int a = 0;
  int state = 5000;
  int z;
  leaf u(.*);
  bare b(.*);
  assign z = p::fr(a) + 0 * p::state;
  initial begin
    for (int i = 0; i < 40; i++) begin
      a = i;
      #1 clk = 1;
      #1 clk = 0;
      #1;
      if (i % 6 == 1 || i > 37) begin
        $display("T|%0d u %0d %0d %0d %0d %0d | %0d %0d %0d %0d %0d", i, u.y1, u.y2, u.y3, u.y4,
                 u.y5, u.o1, u.o2, u.o3, u.r1, u.r2);
        $display("T|%0d b %0d %0d %0d %0d | %0d %0d %0d z %0d", i, b.y1, b.y2, b.y3, b.y4, b.o1,
                 b.o2, b.o3, z);
      end
    end
    $finish;
  end
endmodule
