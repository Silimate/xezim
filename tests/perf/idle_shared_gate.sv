// §16.9.3: two uses of a named property share the samples of its `$past`, and
// the use evaluated last gives them its gate. `r_same` and `r_nine` are
// evaluated at every tick with the gate `on`, which is always 1, so their
// `$past(v)` is the value at the tick before. The other uses, whose gate is
// always 0, are evaluated at the ticks at 85 and 225 only. Until `r_same` and
// `r_nine` are evaluated again, no sample is taken.
`timescale 1ns/1ns
module top;
  bit clk = 0, on = 1, off = 0, use_off = 0;
  bit [3:0] v = 3;
  always #5 clk = ~clk;
  property same(g); @(posedge clk) $past(v, 1, g) == v; endproperty
  property nine(g); @(posedge clk) $past(v, 1, g) != 9; endproperty
  r_same: assert property (same(on)) else $display("r_same %0d", $time);
  r_nine: assert property (nine(on)) else $display("r_nine %0d", $time);
  o_same: assert property (use_off |-> same(off)) else ;
  o_nine: assert property (use_off |-> nine(off)) else ;
  // One tick at which the uses with the gate 0 are evaluated.
  task other_use;
    use_off = 1; @(negedge clk) use_off = 0;
  endtask
  initial begin
    repeat (8) @(negedge clk);
    other_use;                              // the tick at 85
    repeat (3) @(negedge clk);
    v = 5;                                  // seen at 125
    repeat (4) @(negedge clk);
    v = 9; @(negedge clk) v = 4;            // 165 and 175
    repeat (5) @(negedge clk);
    other_use;                              // the tick at 225
    repeat (1) @(negedge clk);
    v = 9; @(negedge clk) v = 2;            // 245 and 255
    repeat (5) @(negedge clk);
    $display("GATE_DONE %0d", $time);
    $finish;
  end
endmodule
