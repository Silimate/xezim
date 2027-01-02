//! §11.4.3: `*`, `/` and `%` by a constant of more than 64 bits use all of its
//! bits. In a clocked block, `70'h20_0000_0000_0000_0001` counted as 1, so its
//! square was the number itself. Expected values are Verilator's and Icarus's.

use xezim::simulate;

const SRC: &str = r#"
module top;
  typedef bit [79:0] wide_t;
  localparam logic [69:0] ONE = 70'h20_0000_0000_0000_0001;
  localparam logic [69:0] EIGHT = 70'h20_0000_0000_0000_0008;
  logic clk = 0;
  logic [79:0] x = 80'h1234_5678_9abc_def0_1357;
  wide_t m, d, r, m8, d8, r8, s1, s8, q8, t8;
  logic [77:0] c;
  logic less;
  int n;
  always @(posedge clk) begin
    m = wide_t'(x) * ONE;
    d = wide_t'(x) / ONE;
    r = wide_t'(x) % ONE;
    m8 = wide_t'(x) * EIGHT;
    d8 = wide_t'(x) / EIGHT;
    r8 = wide_t'(x) % EIGHT;
    s1 = wide_t'(x) * 70'd1;
    s8 = wide_t'(x) * 70'd8;
    q8 = wide_t'(x) / 70'd8;
    t8 = wide_t'(x) % 70'd8;
    c = {ONE * ONE, 8'd1};
    less = ONE * ONE < 9;
    case (ONE * ONE)
      1: n = 1;
      default: n = 2;
    endcase
  end
  initial begin
    #1 clk = 1;
    #1;
    $display("T|one %h %h %h", m, d, r);
    $display("T|eight %h %h %h", m8, d8, r8);
    $display("T|narrow %h %h %h %h", s1, s8, q8, t8);
    $display("T|constants %h %0d %0d", c, less, n);
    $finish;
  end
endmodule
"#;

#[test]
fn a_wide_constant_is_not_its_low_64_bits() {
    let sim = simulate(SRC, 100).expect("simulate failed");
    let lines: Vec<&str> = sim.output.iter().map(|o| o.message.as_str()).collect();
    assert_eq!(
        lines,
        [
            "T|one 7d1456789abcdef01357 00000000000000000091 001456789abcdef012c6",
            "T|eight fc82b3c4d5e6f7809ab8 00000000000000000091 001456789abcdef00ecf",
            "T|narrow 123456789abcdef01357 91a2b3c4d5e6f7809ab8 02468acf13579bde026a 00000000000000000007",
            "T|constants 00000000000000000101 1 1",
        ]
    );
}
