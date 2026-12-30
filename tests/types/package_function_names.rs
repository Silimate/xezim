//! §26.3, §13.4.3: a constant of a package that calls a function by its plain
//! name calls the package's own, though another package has a function of
//! that name too. It called that of the package that comes first by name.
//! Expected lines agree with Verilator 5.046.

use xezim::simulate;

fn output(src: &str) -> Vec<String> {
    let sim = simulate(src, 1000).unwrap_or_else(|e| panic!("{e}\n{src}"));
    sim.output.iter().map(|o| o.message.clone()).collect()
}

/// The issue's example.
#[test]
fn a_constant_calls_the_function_of_its_package() {
    let src = r#"
package pa;
  function automatic int width(int n); return n + 1; endfunction
  localparam int W = width(4);
endpackage

package pb;
  function automatic int width(int n); return n * 2; endfunction
  localparam int W = width(4);
  typedef logic [width(3)-1:0] word_t;
  typedef struct packed { logic valid; logic [7:0] first; } range_t;
  localparam range_t [1:0] MAP = '{0: '{1, width(5)}, default: '0};
endpackage

module top;
  initial begin
    $display("pa::W %0d, pb::W %0d", pa::W, pb::W);
    $display("word_t %0d bits, MAP %h", $bits(pb::word_t), pb::MAP);
    $display("called at run time: %0d", pb::width(4));
  end
endmodule
"#;
    assert_eq!(
        output(src),
        [
            "pa::W 5, pb::W 8",
            "word_t 6 bits, MAP 0010a",
            "called at run time: 8",
        ]
    );
}

/// The constants through an import, a static assertion on one, and a variable
/// of the package that starts from a call.
#[test]
fn an_importing_module_reads_the_constants() {
    let src = r#"
package pa;
  function automatic int offset(int a); return a - 100; endfunction
  localparam int FIRST = offset(108);
endpackage
package pb;
  function automatic int offset(int a); return a - 200; endfunction
  localparam int FIRST = offset(208);
  int start = offset(230);
endpackage
module m import pb::*; ();
  localparam int L = FIRST + 1;
  if (FIRST != 8) begin : g $error("FIRST is %0d", FIRST); end
  initial $display("%0d %0d %0d", FIRST, L, start);
endmodule
module top; m u(); endmodule
"#;
    assert_eq!(output(src), ["8 9 30"]);
}
