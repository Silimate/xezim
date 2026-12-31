// 200 instances whose sampled-value functions read a signal, on clocks of
// which one moves often and the others once.
module cell_checks (input logic ck, input logic [3:0][7:0] v, output int hits);
  int count = 0;
  a_past: assert property (@(posedge ck) $past(v[0] ^ v[1]) == (v[2] | v[3])) count++; else count += 2;
  a_rose: assert property (@(posedge ck) $changed({v[0], v[1], v[2], v[3]})) count += 4; else count += 8;
  assign hits = count;
endmodule

module top;
  logic [199:0] ck = 0;
  logic [3:0][7:0] v = 32'h04030201;
  int hits [0:199];
  for (genvar i = 0; i < 200; i++) begin : g
    cell_checks u (.ck(ck[i]), .v, .hits(hits[i]));
  end
  int sum = 0;
  initial begin
    #1 ck = '1; #1 ck = 0;
    repeat (500) begin #1 ck[7] = 1; v[1] = v[1] + 1; #1 ck[7] = 0; end
    foreach (hits[i]) sum += hits[i];
    $display("WATCH_CLOCKS_DONE %0d %0d", sum, hits[7]);
    $finish;
  end
endmodule
