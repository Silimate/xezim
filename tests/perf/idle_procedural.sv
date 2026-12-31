// §16.14.6: an assertion in a procedure starts an attempt only when the
// procedure reaches it, so a tick at rest does not repeat its last result.
// `req` and `gnt` rest most of the time; `en` lets the block of `r_when`
// reach its assertion at every third tick. `r_item` has the property of the
// others and is no part of a procedure.
`timescale 1ns / 1ns
module leaf(
    input logic clk,
    input logic rst,
    input logic req,
    input logic bad,
    input logic en
);
  logic gnt, seen, held;

  r_item: assert property (@(posedge clk) disable iff (rst) req |-> gnt)
  else $display("r_item %0t", $time);

  always_comb begin
    gnt = 1'b0;
    unique case (1'b1)
      req: gnt = !bad;
      default: ;
    endcase
    r_comb: assert property (@(posedge clk) disable iff (rst) req |-> gnt)
    else $display("r_comb %0t", $time);
  end

  always_ff @(posedge clk) begin
    seen <= req;
    r_ff: assert property (disable iff (rst) req |-> gnt)
    else $display("r_ff %0t", $time);
  end

  always_ff @(posedge clk)
    if (en) begin
      held <= req;
      r_when: assert property (req |-> gnt)
      else $display("r_when %0t", $time);
    end

  initial
    r_once: assert property (@(posedge clk) req |-> gnt)
    else $display("r_once %0t", $time);
endmodule

module top;
  logic clk = 0, rst = 0, req = 0, bad = 0, en = 1;
  int n = 0;
  leaf u(.*);
  always #5 clk = ~clk;
  always @(negedge clk) begin
    n = n + 1;
    en = n % 3 == 0;
  end
  initial begin
    #42 req = 1;
    #60 rst = 1;
    #30 rst = 0;
    #70 bad = 1;
    #30 bad = 0;
    #160 req = 0;
    #100 $display("PROCEDURAL_DONE %0t", $time);
    $finish;
  end
endmodule
