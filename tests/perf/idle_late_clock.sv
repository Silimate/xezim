// Assertions whose clock rises in a time slot after the edge pass that takes
// the samples of the sampled-value functions (§16.9.3), with nothing else
// waiting for that clock, so that no other pass takes them. Everything is at
// rest for some ticks; then the operands change between two ticks.
//   Without a macro the clock is gated, `clk & on`: `on` rises in the slot of
//   `clk`'s edge at 65 (blocking: the late tick) and at 185 (nonblocking), and
//   between two edges at 136. With CLOCKING it is the same through a clocking block.
//   With INACTIVE a `#0` moves the clock, with REACTIVE an action block and
//   with PROGRAM a program (§24.3.1), so every tick is a late one.
`timescale 1ns/1ns
`define ROW(NAME, PROP) \
  r_``NAME: assert property (@(`EV) PROP) else $display(`"r_``NAME %0d`", $time);
`ifdef PROGRAM
program driver (input bit clk, output bit late);
  initial forever begin
    @(posedge clk);
    late = ~late;
  end
endprogram
`endif

module top;
  bit [5:0] m [0:7];
  bit [5:0] n [0:7] = '{default: 1};
  bit [2:0] i = 0;
  bit [5:0] x = 0;
  bit [99:0] big = 0;
  bit on = 1, clk = 0;
  always #5 clk = ~clk;
  clocking cb @(posedge clk); input x; endclocking
`ifdef INACTIVE
  bit late = 0;
  always @(posedge clk) begin #0 late = ~late; end
  `define EV edge late
`elsif REACTIVE
  bit late = 0;
  drive: assert property (@(posedge clk) 0) else late = ~late;
  `define EV edge late
`elsif PROGRAM
  bit late;
  driver d (.clk, .late);
  `define EV edge late
`else
  wire late;
  assign late = clk & on;
  `ifdef CLOCKING
  clocking cg @(posedge late); endclocking
  `define EV cg
  `else
  `define EV posedge late
  `endif
`endif

  `ROW(changed, !$changed(m[i[1:0]]))
  `ROW(rose, !$rose(m[i[1:0]]))
  `ROW(fell, !$fell(n[i[1:0]]))
  `ROW(stable, $stable(m[i[1:0]]))
  `ROW(elem, $stable(m[0]))
  `ROW(whole, $stable(x))
  `ROW(wide, $stable(big))
  `ROW(expr, !$changed(x + m[i[1:0]]))
  `ROW(nest, !$changed(m[$past(i[1:0])]))
  `ROW(ante, on |-> $stable(m[i[1:0]]))
  `ROW(cbstable, $stable(cb.x))
  `ROW(past, $past(m[i[1:0]]) == m[i[1:0]])
  `ROW(past2, $past(m[i[1:0]], 2) == 0)
  `ROW(sampled, $sampled(x) == 0)
  `ROW(plain, m[i[1:0]] == 0)
`ifndef NO_ARGS
  // Verilator 5.046 takes none of these: +define+NO_ARGS leaves them out.
  `ROW(past0, $past(m[i[1:0]], 0) == 0)
  `ROW(gpast, $past(x, 1, on) == x)
  `ROW(cpast, $past(m[i[1:0]], 1, , @(posedge clk)) == 0)
  `ROW(cchanged, !$changed(x, @(posedge clk)))
`endif

  initial begin
    repeat (6) @(posedge clk);
    #2 on = 0;
    #1 m[0] = 1; n[0] = 0; x = 1; big[80] = 1;
    @(posedge clk) on = 1;
    repeat (5) @(posedge clk);
    #2 on = 0;
    #1 m[0] = 2; x = 2; big[80] = 0;
    @(posedge clk);
    @(posedge clk);
    #1 on = 1;
    repeat (4) @(posedge clk);
    #2 on = 0;
    #1 m[0] = 0; x = 0; big[3] = 1;
    @(posedge clk) on <= 1;
    repeat (5) @(posedge clk);
    #2 i = 1;
    repeat (4) @(posedge clk);
    #2 m[1] = 7;
    repeat (4) @(posedge clk);
    #2 m[1] = 0;
    repeat (4) @(posedge clk);
    #1 $display("LATE_DONE %0d", $time);
    $finish;
  end
endmodule
