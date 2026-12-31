// The booleans and guards of these assertions read `*_read`; `*_other` lies
// beside it and is read by none. One of the two moves during or after the
// first evaluations, which the interpreter checks.
`timescale 1ns / 1ns
module top;
  logic clk = 0;
  logic a_read = 1, b_read = 1, c_read = 1;
  logic a_other = 0, b_other = 1, c_other = 1;
  logic d_read = 0, e_read = 0, f_read = 0;
  logic d_other = 1, e_other = 0, f_other = 0;
  logic zero = 0;

  r_a: assert property (@(posedge clk) a_read == 1'b1)
  else $display("r_a %0t", $time);
  r_b: assert property (@(posedge clk) b_read == 1'b1)
  else $display("r_b %0t", $time);
  r_c: assert property (@(posedge clk) c_read == 1'b1)
  else $display("r_c %0t", $time);

  // A guard with `?:` is not quiet by its form and gets a program.
  r_d: assert property (@(posedge clk) disable iff (d_read ? 1'b1 : 1'b0) zero)
  else $display("r_d %0t", $time);
  r_e: assert property (@(posedge clk) disable iff (e_read ? 1'b1 : 1'b0) zero)
  else $display("r_e %0t", $time);
  r_f: assert property (@(posedge clk) disable iff (f_read ? 1'b1 : 1'b0) zero)
  else $display("r_f %0t", $time);

  always #5 clk = ~clk;
  initial begin
    #12;
    b_read = 0;
    c_other = 0;
    e_read = 1;
    f_other = 1;
    #100;
    a_read = 0;
    c_read = 0;
    d_read = 1;
    f_read = 1;
    #100 $display("CHECKS_DONE %0t", $time);
    $finish;
  end
endmodule
