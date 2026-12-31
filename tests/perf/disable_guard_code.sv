// `disable iff` guards that are more than whole variables and operators: each
// cancels the attempts in flight whenever it holds, between clock edges too
// (§16.12), and reads the current values.
`timescale 1ns/1ns
package pk;
  typedef struct packed { logic p; logic n; } pair_t;
  typedef struct packed { logic [3:0] tag; pair_t [1:0] ev; } resp_t;
endpackage

module sender (input logic req, output pk::pair_t tx);
  assign tx = '{p: req, n: ~req};
endmodule

module top;
  import pk::*;
  logic clk = 0, a = 0, b = 0, req = 0, v = 0;
  pair_t tx;
  resp_t rsp = '0;
  logic [7:0] mask = 0;
  logic [2:0] sel = 0;
  logic [3:0] arr [0:3] = '{default: 0};
  int unsigned cnt = 0, calls = 0;
  sender u (.req, .tx);

  function automatic logic any(logic [7:0] m); return |m; endfunction
  function automatic logic noted(logic x); calls++; return x; endfunction

  sequence seen; @(posedge clk) v ##1 1; endsequence

`define CHECK(name, guard) \
  name: assert property (@(posedge clk) disable iff (guard) a |-> ##2 b) \
    $display("%s %0t pass", `"name`", $time); else $display("%s %0t fail", `"name`", $time);

  `CHECK(g_member, tx.p)
  `CHECK(g_either, !tx.n || rsp.ev[1].p)
  `CHECK(g_bit, mask[3])
  `CHECK(g_index, mask[sel])
  `CHECK(g_part, mask[5:4] == 2'd3)
  `CHECK(g_elem, arr[sel[1:0]][0])
  `CHECK(g_xs, rsp.tag[3:2] === 2'bx1)
  `CHECK(g_past, $past(v))
  `CHECK(g_rose, $rose(v) && !tx.p)
  `CHECK(g_sampled, $sampled(v))
  `CHECK(g_trig, seen.triggered)
  `CHECK(g_call, any(mask & 8'hc0))
  `CHECK(g_noted, noted(mask[0]))
  // reads the current value at the clock edge, not the sampled one
  always @(posedge clk) cnt = cnt + 1;
  `CHECK(g_now, cnt[2:0] == 3'd6)

  // An outer default, and an inner one that comes after its assertion.
  default disable iff (rsp.tag[0]);
  if (1) begin : blk
    g_inner: assert property (@(posedge clk) a |-> ##2 b)
      $display("g_inner %0t pass", $time); else $display("g_inner %0t fail", $time);
    default disable iff (rsp.tag[1]);
  end
  g_outer: assert property (@(posedge clk) a |-> ##2 b)
    $display("g_outer %0t pass", $time); else $display("g_outer %0t fail", $time);

  always #5 clk = ~clk;
  // a few clock edges with attempts in flight, then one guard after another,
  // set and reset between two edges
  task automatic pulse(input int k);
    #2;
    case (k)
      0: req = 1;
      1: rsp.ev[1].p = 1;
      2: mask[3] = 1;
      3: begin sel = 5; mask[5] = 1; end
      4: mask[5:4] = 3;
      5: arr[2'(sel)] = 1;
      6: rsp.tag[3:2] = 2'bx1;
      7: mask[7] = 1;
      8: mask[0] = 1;
      9: rsp.tag[0] = 1;
      10: rsp.tag[1] = 1;
      11: sel = 'x;
      default: ;
    endcase
    #1 {req, rsp, mask} = '0;
    arr = '{default: 0};
    if (k != 11) sel = k[2:0];
  endtask
  initial begin
    for (int k = 0; k < 40; k++) begin
      @(negedge clk);
      a = k % 3 != 2; b = k % 5 != 1; v = k % 7 == 3;
      @(posedge clk) pulse(k % 13);
    end
    $display("DISABLE_GUARD_DONE %0d", calls > 0);
    $finish;
  end
endmodule
