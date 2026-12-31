// Two clocks that move in the same slot: the operands are sampled in the
// order of the assertions, whichever clock each function has. A function
// that prints shows when its operand is evaluated.
module top;
  logic early = 0, late = 0, clk = 0;
  function automatic logic told(int n);
    if ($time > 0) $display("sampled %0d at %0t", n, $time);
    return n[0];
  endfunction
  o_one:   assert property (@(posedge clk) $past(told(1), 1, , @(posedge late)) || 1);
  o_two:   assert property (@(posedge clk) $past(told(2), 1, , @(posedge early)) || 1);
  o_three: assert property (@(posedge clk) $past(told(3), 1, , @(posedge late)) || 1);
  initial begin
    #5 early = 1; late = 1;
    #5 early = 0; late = 0;
    #5 late <= 1; early <= 1;
    #5 $display("WATCH_ORDER_DONE");
    $finish;
  end
endmodule
