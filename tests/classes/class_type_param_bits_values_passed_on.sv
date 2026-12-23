// A class passes its own parameters on from a method that the object of a
// derived class with a `W` of its own runs.
class item #(real R = 1.5, string S = "none", bit [63:0] M = 0, int K = 0, type T = int);
  function void show(string p);
    $display("T|%s %0.2f %s %h %0d %0d", p, R, S, M, K, $bits(T));
  endfunction
endclass
class tally #(int K = 1, string S = "none");
  static int n;
  function new(); n++; endfunction
endclass
class base #(int W = 3, real G = 2.75, string S = "base", bit [63:0] M = 64'hF000_0000_0000_0001,
             int N = -5, int unsigned U = 32'hFFFF_FFF0);
  item #(G, S, M, N, logic [W-1:0]) a;
  item #(G * 2.0, {S, "!"}, M + 1, N * W, logic [(G > 1.0 ? W : 1)-1:0]) b;
  item #(.K(W), .R(G), .M(U)) c;
  tally #(W, S) t;
  function void run(string p);
    item #(.S(S), .K(N - W), .M(~M)) d;
    item #(.K(M[63:60]), .R(-G)) e = new;
    a = new; b = new; c = new; d = new;
    a.show({p, " a"}); b.show({p, " b"}); c.show({p, " c"}); d.show({p, " d"}); e.show({p, " e"});
    t = new;
  endfunction
endclass
class derived #(int W = 9) extends base #(W + 1);
endclass
class renamed #(int W = 9, string S = "renamed") extends base #(4);
endclass
class real_base #(int W = 9) extends base #(W, -1.25, "real_base");
endclass
module top;
  base #(4) p;
  derived #(6) q;
  renamed #(2) r;
  real_base #(5) s;
  initial begin
    p = new; p.run("base");
    q = new; q.run("derived");
    r = new; r.run("renamed");
    s = new; s.run("real");
    $display("T|shared %0d %0d %0d", tally #(4, "base")::n, tally #(7, "base")::n, tally #(5, "real_base")::n);
  end
endmodule
