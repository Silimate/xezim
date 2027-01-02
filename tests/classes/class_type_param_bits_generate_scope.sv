// §8.25, §23.9: an object of a generate loop, built through the loop's name.
package pk; class C #(type T = logic [3:0], int N = 0); T v; function int f(T x); return x; endfunction function int b(); return $bits(v); endfunction function int k(); return N; endfunction endclass endpackage
module sub #(parameter int W = 12) (); import pk::C;
  for (genvar i = 1; i < 3; i++) begin : h C #(logic [7:0], 1) ha; C #(logic [i*4-1:0], i) hi; C #(logic [7:0], 1) q [$]; C #(logic [W-1:0], W) f [2]; C #(logic [7:0], 1) a [string]; C hd;
    if (1) begin : n C #(logic [8:0], 3) x; C #(logic [8:0], 3) xq [$]; end
    initial begin #7 h[3-i].hi = new; #1 $display("T|sib %0d %0d %0d", i, hi.f(1023), hi.k()); end
  end
  if (1) begin : g C #(logic [7:0], 1) ga; C #(logic [7:0], 1) gq [$]; C #(logic [W-1:0], 1) gf [2]; end
  localparam int L = 2;
  function automatic void fx(); h[1].ha = new; h[1].hi = new; $display("T|fx %0d %0d %0d %0d", h[1].ha.f(1000), h[1].ha.b(), h[1].hi.f(1000), h[1].hi.k()); endfunction
  task tk(); h[2].ha = new; h[2].hi = new; h[2].n.x = new; $display("T|tk %0d %0d %0d %0d %0d", h[2].ha.f(1000), h[2].ha.b(), h[2].hi.f(1000), h[2].hi.b(), h[2].n.x.f(1000)); endtask
  task tq(); h[2].q.push_back(null); h[2].q[0] = new; h[2].f[1] = new; h[2].a["k"] = new; $display("T|tq %0d %0d %0d %0d %0d %0d", h[2].q[0].f(1000), h[2].q[0].k(), h[2].f[1].f(65535), h[2].f[1].k(), h[2].a["k"].f(1000), h[2].a["k"].k()); endtask
  initial begin h[2].ha = new; h[2].hi = new; h[1].hd = new; h[2].n.x = new; h[L].ha = new; $display("T|in %0d %0d %0d %0d %0d %0d", h[2].ha.f(1000), h[2].ha.b(), h[2].hi.f(1000), h[2].hi.b(), h[1].hd.f(1000), h[2].n.x.f(1000));
    h[1].q.push_back(null); h[1].q[0] = new; h[1].f[0] = new; h[1].a["k"] = new; $display("T|iq %0d %0d %0d %0d %0d %0d", h[1].q[0].f(1000), h[1].q[0].k(), h[1].f[0].f(65535), h[1].f[0].k(), h[1].a["k"].f(1000), h[1].a["k"].k());
    h[1].n.xq.push_back(null); h[1].n.xq[0] = new; g.gq.push_back(null); g.gq[0] = new; g.gf[1] = new; $display("T|nq %0d %0d %0d %0d %0d %0d", h[1].n.xq[0].f(1000), h[1].n.xq[0].k(), g.gq[0].f(1000), g.gq[0].k(), g.gf[1].f(65535), g.gf[1].k());
    tk(); fx(); tq(); end
endmodule
module top; import pk::C; sub s1 (); sub #(5) s2 (); for (genvar i = 0; i < 2; i++) begin : t C #(logic [5:0], 6) tx; C #(logic [5:0], 6) tq [$]; end
 initial begin #2 t[1].tx = new; t[1].tq.push_back(null); t[1].tq[0] = new; $display("T|top %0d %0d %0d %0d", t[1].tx.f(1000), t[1].tx.k(), t[1].tq[0].f(1000), t[1].tq[0].k()); #20 s1.h[1].ha = new; $display("T|dn %0d %0d", s1.h[1].ha.f(1000), s1.h[1].ha.b()); s1.h[1].q[0] = new; $display("T|dq %0d", s1.h[1].q[0].f(1000)); $finish; end endmodule
