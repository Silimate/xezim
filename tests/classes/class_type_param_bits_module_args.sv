// §8.25, §20.6.2, §26.3: `$bits(T)` in an object that code outside a class builds, where another
// argument of its class is an expression over the constants of a package.
package pk;
  localparam int K = 5;
  localparam logic [7:0] V = 8'h35;
  localparam string S = "abc";
  function automatic int f(int x); return x + 1; endfunction
  class sized #(type T = logic [2:0], int N = 1);
    logic [$bits(T)-1:0] p;
    function int w();
      logic [$bits(T)-1:0] l = '1;
      return $bits(p) * 100 + $countones(l);
    endfunction
    function int keeps(logic [$bits(T)-1:0] x); return $countones(x); endfunction
  endclass
  class named #(type T = logic [2:0], string A = "q", real R = 1.0, logic signed [3:0] B = 1, type U = logic [$bits(T):0]);
    logic [$bits(T)-1:0] p;
    logic [$bits(U)-1:0] q;
    function void show(string at);
      $display("T|%s %0d %0d: %s %0.2f %0d", at, $bits(p), $bits(q), A, R, B);
    endfunction
  endclass
endpackage

package other;
  localparam int K = 9;
endpackage

interface port #(int P = 2);
  import pk::*;
  sized #(logic [8:0], K + 1) o = new;
  sized #(logic [P:0], K + P) own = new;
endinterface

module sub #(int P = 3) (input logic clk);
  import pk::*;
  sized #(logic [P:0], K + 1) o = new;
  sized #(logic [P:0], (K + P) * 2) own = new;
  bit done = 0;
  always @(posedge clk) if (!done) begin
    automatic sized #(logic [P+1:0], f(P)) local_o = new;
    done = 1;
    #(P) $display("T|submodule %0d: %0d %0d always %0d N %0d %0d %0d", P, o.w(), own.w(), local_o.w(), o.N, own.N,
                  local_o.N);
  end
endmodule

module two;
  import other::*;
  pk::sized #(logic [8:0], K + 1) o = new;
  initial #9 $display("T|other package %0d N %0d", o.w(), o.N);
endmodule

program run;
  import pk::*;
  sized #(logic [6:0], K * 2) o = new;
  initial begin
    automatic sized #(logic [6:0], -K) local_o = new;
    #10 $display("T|program %0d %0d N %0d %0d", o.w(), local_o.w(), o.N, local_o.N);
    #20;
  end
endprogram

module top;
  import pk::*;
  logic clk = 0;
  port #(4) u_port ();
  sub #(3) u_sub3 (clk);
  sub #(7) u_sub7 (clk);
  two u_two ();
  run u_run ();
  sized #(logic [8:0], {4'd1, 4'd2}) concat = new;
  sized #(logic [8:0], K > 3 ? 7 : 8) choice = new;
  sized #(logic [8:0], f(3)) call = new;
  sized #(logic [8:0], V[5:2]) part = new;
  sized #(logic [8:0], int'(V)) cast = new;
  sized #(logic [8:0], $clog2(K)) log = new;
  sized #(.N(K + 1), .T(logic [10:0])) by_name = new;
  sized #(logic [8:0], K + 1) array [2];
  named #(logic [8:0], {"x", "y"}) text = new;
  named #(logic [8:0], {S, "d"}, 2.0 * 1.25, -4'sd3) numbers = new;
  named #(.B(K - 8), .T(logic [4:0])) minus = new;
  initial begin
    automatic sized #(logic [8:0], (K << 2) | 1) shift = new;
    foreach (array[i]) array[i] = new;
    #1 clk = 1;
    #11 $display("T|interface %0d %0d N %0d %0d", u_port.o.w(), u_port.own.w(), u_port.o.N, u_port.own.N);
    $display("T|module %0d %0d %0d %0d %0d %0d N %0d %0d %0d %0d %0d %0d", concat.w(), choice.w(), call.w(), part.w(),
             cast.w(), log.w(), concat.N, choice.N, call.N, part.N, cast.N, log.N);
    $display("T|initial %0d N %0d by name %0d N %0d array %0d %0d formal %0d", shift.w(), shift.N, by_name.w(),
             by_name.N, array[0].w(), array[1].w(), array[0].keeps(12'hfff));
    text.show("text");
    numbers.show("numbers");
    minus.show("by name");
    $finish;
  end
endmodule
