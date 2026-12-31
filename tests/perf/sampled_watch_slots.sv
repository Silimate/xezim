// The samples of sampled-value functions whose clock moves in a later delta
// of the time slot than their operand, and reads of them at other clocks.
`timescale 1ns/1ns
module top;
  logic ck = 0;            // moves first in its slot
  logic en = 1;
  logic late = 0;          // follows ck
  logic later = 0;         // follows late
  logic zero = 0;          // moves when `d` has: in the Inactive region
  logic nba = 0;           // and in the NBA region
  logic other = 0;
  logic [7:0] d = 8'h10;   // written by a process that ck wakes
  logic [79:0] w = 80'h1_0000_0000_0000_0010;
  logic [7:0] nd = 8'h20;  // written in the NBA region
  logic g = 0;             // a gate, written the same way
  logic twice = 0;         // rises twice in a slot
  int n = 0;

  always @(posedge ck) begin
    d = d + 8'h01;
    w = {w[71:0], w[79:72] + 8'h03};
    g = ~g;
    nd <= nd + 8'h01;
  end
  always @(ck, en) late = ck & en;
  always @(late) later = late;
  always @(posedge ck) begin #0 zero = ~zero; end
  always @(posedge ck) nba <= ~nba;
  // The operands are edge signals too, and processes wait on them.
  int edges = 0, waits = 0;
  always @(posedge d[0]) edges++;
  always @(w) edges++;
  initial forever begin @(d); waits++; end

  // The values before the slot, whether or not the operands have moved yet.
  always @(posedge late)
    $display("late %0t: %h %h %b%b%b", $time, $past(d), $past(w), $rose(d[0]), $fell(d[0]), $stable(g));
  a_late: assert property (@(posedge later) $changed(d) && $past(d, 2, g) !== 8'h55)
    $display("a_late %0t: %h %h", $time, $sampled(d), $past(d, 1, g));
    else $display("a_late %0t: failed %h", $time, $sampled(d));

  // The operands have moved for certain, and `nd` too in the NBA region: each
  // clock's edges are seen in a pass after theirs.
  a_zero: assert property (@(edge zero) $changed(d) && $changed(w))
    $display("a_zero %0t: %h %h", $time, $past(d), $past(w, 2));
    else $display("a_zero %0t: failed %h %h", $time, $sampled(d), $sampled(w));
  a_nba: assert property (@(edge nba) $changed(nd) && $changed(w[79:8]))
    $display("a_nba %0t: %h %h %h", $time, $past(d), $past(nd), $past(w, 2));
    else $display("a_nba %0t: failed %h %h", $time, $sampled(d), $sampled(nd));

  // A function with a clock of its own, read at the assertion's clock, in the
  // same slot as its own clock moves and in others.
  a_own: assert property (@(posedge other) $changed(d, @(posedge late)))
    $display("a_own %0t: changed %h", $time, $past(d, 1, , @(posedge late)));
    else $display("a_own %0t: not changed %h", $time, $past(d, 1, , @(posedge late)));

  // Two edges of one clock in one slot, an edge clock and a guarded one.
  a_twice: assert property (@(posedge twice) $past(d) == d) $display("a_twice %0t: %h %h", $time, $past(d), $past(d, 2));
    else $display("a_twice %0t: failed %h", $time, $sampled(d));
  a_edge: assert property (@(edge late) $stable(d)) else $display("a_edge %0t: %h", $time, $sampled(d));
  a_iff: assert property (@(posedge late iff g) $past(d) === d) else $display("a_iff %0t: %h %h", $time, $past(d), $sampled(d));

  // `triggered` is read in this slot, its neighbour before it.
  sequence sq; @(posedge late) d[0] ##1 !d[0]; endsequence
  a_trig: assert property (@(posedge late) !$rose(sq.triggered)) else $display("a_trig %0t", $time);
  a_mix: assert property (@(posedge late) !$past(sq.triggered && d[1])) else $display("a_mix %0t: %h", $time, $sampled(d));

  initial begin
    repeat (8) begin
      #5 ck = 1;
      if (n % 3 == 0) other = 1;       // in the slot of ck
      #2 if (n % 3 == 1) other = 1;    // after it
      if (n % 4 == 1) begin twice = 1; #0 d = d + 8'h20; twice = 0; #0 twice = 1; end
      #3 ck = 0; other = 0; twice = 0;
      if (n == 5) en = 0;
      if (n == 6) en = 1;
      n++;
    end
    $display("SAMPLED_WATCH_SLOTS_DONE %0d %0d", edges > 0, waits);
    $finish;
  end
endmodule
