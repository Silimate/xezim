// §8.9, §8.25, §25.9: a type argument that is a virtual interface with a type parameter as its argument.
interface bus_if #(type T = logic [7:0]); T data; endinterface
package pk;
  function automatic int f(int x); return x + 1; endfunction
  class v #(type T = logic, int N = 1); static int count = 0; T vif; function new(); count++; endfunction function int seen(); return count; endfunction endclass
  class box #(type T = logic); T t; endclass
  class user #(type B = logic [7:0], int W = 4);
    v #(virtual bus_if #(B)) a; v #(virtual bus_if #(B), 3) b; v #(virtual bus_if #(B), W) c; v #(virtual bus_if #(B), W + 1) d; v #(virtual bus_if #(B), f(W)) e; v #(box #(B), f(W) + 7) g; v #(virtual bus_if #(logic [W:0]), f(W) + 20) h;
    function new(); a = new; b = new; c = new; d = new; e = new; g = new; h = new; endfunction
    function string w(); return $sformatf("%0d %0d %0d %0d %0d %0d %0d", a.seen(), b.seen(), c.seen(), d.seen(), e.seen(), g.seen(), h.seen()); endfunction
    function string l(); v #(virtual bus_if #(B)) a = new; v #(virtual bus_if #(B), 13) b = new; v #(virtual bus_if #(B), W + 10) c = new; v #(virtual bus_if #(B), f(W) + 40) e = new; return $sformatf("%0d %0d %0d %0d", a.seen(), b.seen(), c.seen(), e.seen()); endfunction
  endclass
endpackage
module top; import pk::*; user #(logic [7:0], 4) x, y; user #(logic [15:0], 4) z; user #(byte, 4) q;
  initial begin x = new; y = new; z = new; q = new; $display("T|%s | %s | %s", x.w(), z.w(), q.w()); $display("T|%s | %s | %s | %s", x.l(), y.l(), z.l(), q.l()); $display("T|scoped %0d %0d %0d", v #(virtual bus_if #(logic [7:0]))::count, v #(virtual bus_if #(logic [15:0]), 5)::count, v #(virtual bus_if #(byte), 3)::count); end endmodule
