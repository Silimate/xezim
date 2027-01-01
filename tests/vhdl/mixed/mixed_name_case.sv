// VHDL ports and generics named from SystemVerilog in another case: a plain
// name, an expression, an implicit connection and an extended identifier.
`timescale 1ns/1ps
module mixed_name_case;
  logic live = 0, EN = 1, keep = 1;
  wire ready;
  wire [7:0] total;
  name_case #(.WIDTH(8), .Offset(3)) u (
    .Bus_Live(live), .EN, .\\Mixed\ (keep & 1'b1), .READY(ready), .Sum(total));
  initial begin
    #1 $display("ready=%b sum=%h", ready, total);
    live = 1;
    #1 $display("ready=%b sum=%h", ready, total);
    live = 0; EN = 0;
    #1 $display("ready=%b sum=%h", ready, total);
    EN = 1; keep = 0;
    #1 $display("ready=%b sum=%h", ready, total);
    $finish;
  end
endmodule
