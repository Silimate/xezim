// Names that a VHDL instance shares with a block, a nested module's instance or
// a structure: a path follows the innermost one, and only the VHDL names may be
// written in another case.
`timescale 1ns/1ps
module leaf #(int V = 0);
  logic [7:0] Count = V, count = 8'hee;
endmodule

module in_process;
  initial begin : u_hub
    int Count;
    Count = 1;
    #1 $display("process %0d", u_hub.Count);
  end
  if (1) begin : inner
    name_scopes u_hub (.Data_In(8'h20), .Data_Out());
    initial #2 $display("block's instance %h", u_hub.Count);
  end
endmodule

module in_block;
  if (1) begin : u_hub
    logic [7:0] Count = 2, count = 8'hee;
  end
  initial #3 $display("block %h", u_hub.Count);
endmodule

module in_nested;
  module nested;
    leaf #(3) name_scopes ();
    wire [7:0] seen = name_scopes.Count;
  endmodule
  nested n ();
  initial #4 $display("nested %h", n.seen);
endmodule

module in_struct;
  struct packed { logic [7:0] Count, count; } u_hub = 16'h04ee;
  initial #5 $display("structure %h", u_hub.Count);
endmodule

module upward;
  initial #6 $display("upward %h %h", u_hub.COUNT, mixed_name_scopes.u_hub.Data_Out);
  initial #7 $display("from the top %h", $root.mixed_name_scopes.u_hub.Data_Out);
endmodule

module mixed_name_scopes;
  name_scopes u_hub (.Data_In(8'h10), .Data_Out());
  in_process p ();
  in_block b ();
  in_nested n ();
  in_struct s ();
  upward u ();
endmodule

module unused;
  mixed_name_scopes t ();
endmodule
