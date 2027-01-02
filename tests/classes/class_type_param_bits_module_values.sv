// The outer class of a nested one gets parameters of the module, of every
// type.
class outer #(int W = 6, string S = "none", real G = 0.5, bit [63:0] M = 3, type T = byte);
  class inner;
    function void show(string p);
      $display("T|%s %0d %s %0.2f %h %0d", p, W, S, G, M, $bits(T));
    endfunction
  endclass
endclass
class keeper #(real G = 0.5, string S = "keeper");
  outer #(8, S, G)::inner a;
  function void run(); a = new; a.show("property"); endfunction
endclass
module sub #(int W = 2, string S = "sub", real G = 4.5,
             bit [63:0] M = 64'hF000_0000_0000_0009, int N = -3)();
  localparam string L = {S, "!"};
  outer #(W, S, G, M)::inner a;
  outer #(.W(W + 1), .S(L))::inner b;
  outer #(N, "text", 1.25)::inner c;
  outer #(.S({S, "?"}), .G(G * 2.0), .M(~M))::inner d;
  typedef outer #(W, S, G, M, shortint)::inner inner_t;
  inner_t e;
  inner_t q [$];
  initial begin
    #1 a = new; b = new; c = new; d = new; e = new;
    q.push_back(null); q[0] = new;
    a.show("scoped"); b.show("named"); c.show("literal"); d.show("computed");
    e.show("typedef"); q[0].show("queue");
  end
endmodule
module top;
  sub #(5, "five") u ();
  keeper #() k;
  keeper #(-2.25, "given") g;
  initial begin
    k = new; k.run();
    g = new; g.run();
  end
endmodule
