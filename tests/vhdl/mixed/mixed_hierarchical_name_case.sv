// Hierarchical names into VHDL instances find what they name whatever its
// case, those into SystemVerilog instances only as it is written.
`timescale 1ns/1ps
module path_case_wrap (input logic en, input logic [3:0] data);
  wire toggle;
  path_case_hub u_hub (.bus_enable(en), .bus_data(data), .bus_toggle(toggle), .\reg ());
  path_case_above above ();
endmodule

module path_case_sv (input logic en);
  wire Sig = en, sig = !en;
  logic [3:0] Count = 0, count = 0;
endmodule

module path_case_above;
  initial #2 $display("%m %b %h", u_hub.Bus_Enable, u_hub.Dev_Status);
endmodule

module path_case_checker;
  localparam P = 2;
  wire en = mixed_hierarchical_name_case.dut.u_hub.Bus_Enable;
  wire toggle = $root.mixed_hierarchical_name_case.dut.u_hub.BUS_TOGGLE;
  wire [3:0] data = mixed_hierarchical_name_case.g[P-1].w.u_hub.Bus_Data;
  initial #1 $display("other top %b %b %h", en, toggle, data);
endmodule

module mixed_hierarchical_name_case;
  logic en = 1;
  logic [3:0] data = 4'h6;
  logic clk = 0;
  int edges = 0, changes = 0, passes = 0;
  path_case_wrap dut (.en, .data);
  path_case_sv s (.en);
  for (genvar i = 0; i < 2; i++) begin : g
    path_case_wrap w (.en(!en), .data(4'(data + i)));
  end
  function automatic logic [3:0] inverted(input logic [3:0] v); return ~v; endfunction
  always @(posedge dut.u_hub.Bus_Toggle) edges++;
  always @(dut.u_hub.Bus_Data) changes++;
  assert property (@(posedge clk) dut.u_hub.Bus_Enable |-> dut.u_hub.Bus_Data == 6) passes++;
  initial begin
    #3 $display("ports %b %h %b", dut.u_hub.Bus_Enable, dut.u_hub.Bus_Data, dut.u_hub.Bus_Toggle);
    $display("selects %b %h", dut.u_hub.Bus_Data[2], g[1].w.u_hub.Bus_Data[2:0]);
    $display("signals %h %b", dut.u_hub.Dev_Status, dut.u_hub.\\Mixed\ );
    $display("lower case %b %h", dut.u_hub.bus_enable, dut.u_hub.dev_status);
    $display("systemverilog %b %b", s.Sig, s.sig);
    $display("below vhdl %b %b", dut.u_hub.U_SV.Sig, dut.u_hub.U_SV.sig);
    $display("keyword %b %b", dut.u_hub.\Reg , dut.u_hub.\reg );
    $display("argument %h", inverted(dut.u_hub.Bus_Data));
    assert (dut.u_hub.Bus_Enable && !dut.u_hub.Bus_Toggle) $display("assertion holds");
    clk = 1;
    dut.u_hub.U_SV.Count = 4'hc;
    dut.u_hub.U_SV.Count[1:0] <= 2'h1;
    #1 $display("written %h %h", dut.u_hub.U_SV.Count, dut.u_hub.U_SV.count);
    changes = 0;
    force dut.u_hub.Bus_Data = 4'h9;
    #1 $display("forced port %h %h", data, dut.u_hub.Dev_Status);
    release dut.u_hub.Bus_Data;
    #1 $display("released port %h, changes %0d, passes %0d", dut.u_hub.Dev_Status, changes, passes);
    en = 0;
    #1 $display("edges %0d", edges);
    force dut.u_hub.Dev_Status = 5'h15;
    #1 $display("forced %h", dut.u_hub.dev_status);
    $finish;
  end
endmodule
