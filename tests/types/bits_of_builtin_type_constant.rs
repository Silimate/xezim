//! §20.6.2: `$bits(logic)` and `$bits(real)` in a constant are the size of the
//! type. They gave 0 where the constant evaluator that keeps values was used,
//! so a register of `$bits(logic)` bits never took its input.

use super::check_output::check;

#[test]
fn instance_width_from_a_one_bit_type() {
    check(
        r#"
module dff #(parameter WIDTH = 8) (input logic clk, clr, input logic [WIDTH-1:0] d,
                                   output logic [WIDTH-1:0] q);
  logic [WIDTH-1:0] next;
  assign next = {WIDTH{~clr}} & d;
  always_ff @(posedge clk) q <= next;
endmodule
module top;
  logic clk = 0, clr = 0;
  logic a, b, c;
  dff #(.WIDTH($bits(logic))) u_logic (.clk, .clr, .d(1'b1), .q(a));
  dff #(.WIDTH($bits(bit))) u_bit (.clk, .clr, .d(1'b1), .q(b));
  dff #($bits(reg)) u_reg (.clk, .clr, .d(1'b1), .q(c));
  initial begin
    #1 clk = 1;
    #1 $display("%0d %0d %0d", u_logic.WIDTH, u_bit.WIDTH, u_reg.WIDTH);
    $display("%b %b %b", a, b, c);
  end
endmodule
"#,
        &["1 1 1", "1 1 1"],
    );
}

#[test]
fn constants_from_a_type_size() {
    check(
        r#"
package p;
  localparam W = $bits(logic);
endpackage
module top;
  function automatic int count();
    count = 0;
    for (int i = 0; i < $bits(real); i++) count++;
  endfunction
  localparam ONE = $bits(logic), SUM = $bits(bit) + 3, LOG2 = $clog2($bits(real)), CALL = count();
  localparam int SIZES [3] = '{$bits(reg), $bits(realtime), $bits(shortreal)};
  if ($bits(logic) == 1) begin : one
    initial #1 $display("generated");
  end
  for (genvar g = 0; g < $bits(logic) + 1; g++) begin : loop
    localparam G = g;
  end
  initial begin
    #2 $display("%0d %0d %0d %0d %0d", ONE, SUM, LOG2, CALL, p::W);
    $display("%0d %0d %0d", SIZES[0], SIZES[1], SIZES[2]);
    $display("%0d", loop[1].G);
  end
endmodule
"#,
        &["generated", "1 4 6 64 1", "1 64 32", "1"],
    );
}
