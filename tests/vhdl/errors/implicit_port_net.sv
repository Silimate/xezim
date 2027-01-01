module top;
  logic [3:0] data_in = 6, data_out;
  implicit_port_net u (.data_in, .Data_Out);
endmodule
