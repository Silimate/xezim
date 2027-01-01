// Assertions at rest that take their clock from the default clocking of their
// instance (§14.12, §16.14.6), next to the same ones with that clock written
// out. The top module has another default clocking. The inputs rest for many
// ticks; some of their pulses fall between two edges of the slower clock.
`timescale 1ns/1ns
`define ASSERTIONS(clock) \
  r_plain:  assert property (clock v != 8'h11); \
  r_stable: assert property (clock $stable(v)); \
  r_ante:   assert property (clock a |-> $past(v) == 0); \
  r_next:   assert property (clock a |=> v == 0); \
  r_nested: assert property (clock $past($past(v)) == v); \
  r_guard:  assert property (clock disable iff ($past(a)) v != 8'h22);

module inferred(input logic k, a, input logic [7:0] v);
  default clocking cb @(posedge k); endclocking
  `ASSERTIONS()
endmodule

module named(input logic k, a, input logic [7:0] v);
  `ASSERTIONS(@(posedge k))
endmodule

module top;
  logic clk = 0, slow = 0, other = 0, a = 0;
  logic [7:0] v = 0;
  always #5 clk = ~clk;
  always #20 slow = ~slow;
  always #3 other = ~other;
  default clocking cb @(posedge other); endclocking
  inferred fast_i(clk, a, v);
  named    fast_n(clk, a, v);
  inferred slow_i(slow, a, v);
  named    slow_n(slow, a, v);

  // `v` and `a` are `x` and `y` for `n` cycles of `clk`, and 0 again for 40.
  task pulse(int n, logic [7:0] x, logic y);
    {v, a} = {x, y};
    repeat (n) @(negedge clk);
    {v, a} = 0;
    repeat (40) @(negedge clk);
  endtask
  initial begin
    repeat (42) @(negedge clk);
    pulse(1, 8'h11, 0);   // between two edges of `slow`
    pulse(6, 8'h11, 0);
    pulse(6, 8'h00, 1);
    pulse(9, 8'h33, 1);
    pulse(2, 8'h22, 0);
    pulse(1, 8'h22, 1);
    pulse(5, 8'h22, 1);
    $display("INFERRED_DONE %0t", $time);
    $finish;
  end
endmodule
