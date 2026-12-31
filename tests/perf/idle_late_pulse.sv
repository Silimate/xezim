// A sampled-value function whose operand has another value only for a tick with
// no sample (§16.9.3): at 85 the clock rises after its slot's edge pass, as `on`
// does, and the operands are back in the same slot. The function goes by its
// operand's Preponed value (§16.5.1) at that tick, and no sample shows it later.
// Nothing brings another edge pass in that slot, which would take the sample:
// no clocking block, and no assertion that fails at 85 and runs an action block.
`timescale 1ns/1ns
module top;
  bit clk = 0, on = 1, warm = 1, up = 0;
  bit [5:0] y = 0;
  wire late;
  assign late = clk & on;
  always #5 clk = ~clk;

  // Fails at every tick but the one at 85, which gives a vacuous success.
  r_fails: assert property (@(posedge late) !$rose(up) |-> 0)
    else $display("r_fails %0d", $time);
  // Passes at every tick but that one.
  r_passes: assert property (@(posedge late) $stable(y) |-> 1);
  // Passes at that one, and is a vacuous success once `warm` has fallen.
  r_vacuous: assert property (@(posedge late) warm || $changed(y) |-> 1);

  initial begin
    repeat (6) @(posedge clk);
    #1 warm = 0;
    repeat (2) @(posedge clk);
    #2 on = 0;
    #1 up = 1; y = 1;
    @(posedge clk) on = 1;
    up = 0; y = 0;
    repeat (4) @(posedge clk);
    #1 $display("PULSE_DONE %0d", $time);
    $finish;
  end
endmodule
