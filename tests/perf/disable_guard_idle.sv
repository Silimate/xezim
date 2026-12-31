// 300 assertions that never have an attempt in flight, each with a
// `disable iff` guard that reads a member of its instance's packed structure
// (§16.12), and one that has, while an unrelated clock runs.
package pk;
  typedef struct packed { logic [2:0] code; logic p; logic n; } pair_t;
endpackage

module unit (input logic clk, input logic start, input logic stop);
  pk::pair_t tx;
  assign tx = '{code: 3'd5, p: stop, n: ~stop};
  a_rest: assert property (@(posedge clk) disable iff (tx.p) start |-> ##2 !start);
endmodule

module top;
  logic clk = 0, other = 0, stop = 0;
  int n = 0, passed = 0, failed = 0;
  pk::pair_t live = '0;
  always #50 clk = ~clk;
  always #1 other = ~other;
  always @(posedge other) n++;
  for (genvar i = 0; i < 300; i++) begin : g
    unit u (.clk, .start(1'b0), .stop);
  end
  // The guard holds for a while after some of the clock edges.
  always @(posedge clk) begin #10 live.p = n % 3 == 0; #10 live.p = 0; end
  a_live: assert property (@(posedge clk) disable iff (live.p) 1'b1 |-> ##2 n > 200)
    passed++; else failed++;
  initial #2000 begin
    $display("GUARD_IDLE_DONE %0d %0d", passed, failed);
    $finish;
  end
endmodule
