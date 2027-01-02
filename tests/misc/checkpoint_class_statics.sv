`timescale 1ns/1ps
// §8.9, §8.25: objects of several specializations, built before and after a checkpoint.
interface bus_if #(type T = logic [7:0]); T data; endinterface
package pk;
  function automatic int f(int x); return x + 1; endfunction
  class c #(type T = logic [2:0], int N = 1, string S = "m"); static int count = 0; logic [$bits(T)-1:0] p; function new(); count++; p = '1; endfunction function string w(); return $sformatf("%0d/%0d/%0d/%s", count, $countones(p), N, S); endfunction endclass
  class d #(type T = logic, int N = 1); static int count = 0; T p; function new(); count++; p = '1; endfunction function string w(); return $sformatf("%0d/%0d/%0d", count, $countones(p), N); endfunction endclass
  class v #(type T = logic, int N = 1, string S = {"v", "i"}); static int count = 0; T vif; function new(); count++; endfunction function string w(); return $sformatf("%0d/%0d/%s", count, N, S); endfunction endclass
  class user #(type B = logic, int W = 4);
    c #(logic [W:0], f(W)) x[$]; d #(logic [W:0], f(W)) y[$]; c #(logic [W:0], {1'b1, 2'(W)}, {2{"z"}}) z; v #(virtual bus_if #(B), f(W)) i;
    function void more(); c #(logic [W:0], f(W)) a = new; d #(logic [W:0], f(W)) b = new; x.push_back(a); y.push_back(b); z = new; i = new; endfunction
    function string w(); return $sformatf("%0d: %s %s %s %s | %s %s %s", W, x[0].w(), x[$].w(), y[0].w(), y[$].w(), z.w(), i.w(), i.S); endfunction
  endclass
endpackage
module tb; import pk::*; localparam int K = 4;
  user #(logic, 4) a; user #(byte, 4) b; user #(logic, 9) e; c #(logic [K:0], f(K)) m; c #(logic [4:0], 5) n; d #(logic [K:0], K + 1) o;
  task show(string at); $display("R %s %s", at, a.w()); $display("R %s %s", at, b.w()); $display("R %s %s", at, e.w()); $display("R %s module %s %s %s", at, m.w(), n.w(), o.w()); endtask
  initial begin a = new; b = new; e = new; a.more(); b.more(); e.more(); m = new; n = new; o = new; #10 show("10"); #10 a.more(); e.more(); m = new; o = new; show("20"); #10 b.more(); n = new; a = new; a.more(); show("30"); end
endmodule
