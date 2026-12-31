// The signal of a `default disable iff` moves in the time slot of the clock:
// before the clock, by a nonblocking assignment at its edge, and by a
// continuous assignment that follows both. What the assertions read rests.
`timescale 1ns/1ns

module top;
  bit clk = 0, a = 0, before_clk = 0, nonblocking = 0;
  wire continuous;
  bit [3:0] n = 0;

  always #5 clk = ~clk;
  always @(posedge clk) begin
    n <= n + 1;
    nonblocking <= n % 4 == 1;
  end
  assign continuous = nonblocking & clk;
  // Ahead of the clock's edge in its slot.
  initial forever @(negedge clk) before_clk <= #5 n % 4 == 2;

  if (1) begin : g_before
    default disable iff (before_clk);
    r_before: assert property (@(posedge clk) !a);
  end
  if (1) begin : g_nonblocking
    default disable iff (nonblocking);
    r_nonblocking: assert property (@(posedge clk) !a);
  end
  if (1) begin : g_continuous
    default disable iff (continuous);
    r_continuous: assert property (@(posedge clk) !a);
  end

  initial begin
    #203 $display("GUARD_DONE %0d", $time);
    $finish;
  end
endmodule
