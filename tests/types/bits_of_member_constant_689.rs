//! #689: §20.6.2, §7.2, §7.4.5, §27.5: `$bits` of a member of a declared
//! variable, or of a select below one, is constant in the condition of a
//! generate `if` or `case`, a genvar loop's bound, a dimension and the value
//! that an instance gives a parameter, as in a localparam's value. It had no
//! answer there: a static assertion on a correct width failed (§20.11), and a
//! vector sized by one was a bit wide.
//! Expected lines agree with Verilator 5.046.

use xezim::simulate;

fn output(src: &str) -> Vec<String> {
    let sim = simulate(src, 1000).unwrap_or_else(|e| panic!("{e}\n{src}"));
    sim.output.iter().map(|o| o.message.clone()).collect()
}

/// The issue's example, with its static assertion.
#[test]
fn a_member_of_a_port_sizes_a_vector_and_a_loop() {
    let src = r#"
package p;
  typedef struct packed { logic [6:0] id; logic [2:0] size; } ch_t;
  typedef struct packed { ch_t aw; ch_t [1:0] ar; } req_t;
endpackage
module m (input p::req_t rq);
  localparam int B = $bits(rq.aw.id);
  logic [$bits(rq.aw.id)-1:0] v;
  if ($bits(rq.aw.id) != 7) begin : aw_id_width
    $error("id is not 7 bits wide");
  end
  for (genvar i = 0; i < $bits(rq.ar[1].size); i++) begin : g
    initial $display("instance %0d", i);
  end
  initial #1 $display("B %0d, v %0d bits", B, $bits(v));
endmodule
module top;
  p::req_t q;
  m i(.rq(q));
endmodule
"#;
    assert_eq!(
        output(src),
        ["instance 0", "instance 1", "instance 2", "B 7, v 7 bits"]
    );
}

/// The same in the top module, which has no instance to size it for.
#[test]
fn a_member_of_a_variable_of_the_top_module() {
    let src = r#"
module top;
  typedef struct packed { logic [2:0] id; logic v; } ch_t;
  ch_t [1:0] c;
  logic [$bits(c[0].id)-1:0] w;
  if ($bits(c[1].id) != 3) begin : g $error("id"); end
  for (genvar i = 0; i < $bits(c[1].id); i++) begin : l
    initial $display("loop %0d", i);
  end
  initial #1 $display("%0d", $bits(w));
endmodule
"#;
    assert_eq!(output(src), ["loop 0", "loop 1", "loop 2", "3"]);
}

/// Static assertions over ports, variables, a type parameter, unpacked and
/// packed arrays and part-selects: none fails.
#[test]
fn static_assertions_on_member_widths_hold() {
    let src = r#"
`define CHECK(n, c) if (!(c)) begin : n $error("%s", `"n`"); end
package p;
  typedef logic [6:0] id_t;
  typedef struct packed { id_t id; logic [2:0] size; logic [3:0] user; } ch_t;
  typedef struct packed { ch_t aw; ch_t ar; logic v; } req_t;
endpackage
module m #(parameter type T = logic)
    (input T req, input p::req_t rq, input p::req_t [1:0] ra, output p::ch_t o);
  T t; p::req_t un [2];
  `CHECK(a_port, $bits(rq.aw.id) == $bits(p::id_t))
  `CHECK(a_type_parameter, $bits(req.ar.size) == 3 && $bits(t.ar.user) == 4)
  `CHECK(an_array, $bits(ra[0].ar.size) == 3 && $bits(un[1].aw.id) == 7)
  `CHECK(an_output, $bits(o.id) == 7)
  `CHECK(a_part, $bits(rq.aw.id[3:0]) == 4)
  case ($bits(rq.aw)) 14: begin : c initial $display("case 14"); end
    default: begin : c initial $display("default"); end endcase
endmodule
module top;
  p::req_t q, r; p::req_t [1:0] a; p::ch_t o;
  m #(.T(p::req_t)) u(.req(q), .rq(r), .ra(a), .o(o));
endmodule
"#;
    assert_eq!(output(src), ["case 14"]);
}

/// §6.20.3: the members of a type parameter's actual have types that the
/// instance around declares with its own parameters.
#[test]
fn a_static_assertion_on_a_type_of_the_instance_around_holds() {
    let src = r#"
module back #(parameter int N = 1, parameter type req_t = logic, parameter int IW = 2)
    (input req_t [N-1:0] req);
  if ($bits(req[0].opt.id) != IW) begin : a $error("opt.id"); end
  if ($bits(req[0].addr) != 40) begin : b $error("addr"); end
  initial $display("%0d %0d", $bits(req), $bits(req[0].opt.id));
endmodule
module wrap #(parameter int AW = 56, parameter int IW = 2) ();
  typedef logic [IW-1:0] id_t;
  typedef logic [AW-1:0] addr_t;
  typedef struct packed { logic [2:0] prot; id_t id; } opt_t;
  typedef struct packed { addr_t addr; opt_t opt; } req_t;
  req_t [1:0] r;
  back #(.N(2), .req_t(req_t), .IW(IW)) u (.req(r));
endmodule
module top; wrap #(.AW(40), .IW(5)) w(); endmodule
"#;
    assert_eq!(output(src), ["96 5"]);
}

/// §23.10, §23.9: widths passed to an instance of a generate block, a variable
/// that another module has too, with other members, and a member below an
/// array member.
#[test]
fn a_wrapper_passes_the_widths_of_its_port() {
    let src = r#"
package p;
  typedef struct packed { logic [31:0] data; logic [3:0] strb; } w32_t;
  typedef struct packed { logic [63:0] data; logic [7:0] strb; } w64_t;
  typedef struct packed { w32_t w; logic valid; } req32_t;
  typedef struct packed { w64_t w; logic valid; } req64_t;
  typedef struct { logic [25:0] value; } field_t;
  typedef struct { field_t select; } reg_t;
  typedef struct { reg_t src [3]; logic lock; } regs_t;
endpackage
module check #(parameter int DW = 1, parameter int SW = 1, parameter type req_t = logic)
    (input req_t req);
  if ($bits(req.w.data) != DW) begin : a $error("data"); end
  if ($bits(req.w.strb) != SW) begin : b $error("strb"); end
  initial $display("%m %0d %0d", DW, SW);
endmodule
module wrap #(parameter bit EN = 1, parameter type req_t = logic) (input req_t req);
  if (EN) begin : g
    check #(.DW($bits(req.w.data)), .SW($bits(req.w.strb)), .req_t(req_t)) u (.req(req));
  end
endmodule
module narrow; p::req32_t [1:0] req; wrap #(.req_t(p::req32_t)) u (.req(req[1])); endmodule
module wide;
  p::req64_t req; p::regs_t regs;
  localparam int N = $bits(regs.src[0].select.value);
  if ($bits(req.w.data) != 64) begin : a $error("data of another module"); end
  if (N != 26) begin : b $error("member of an array element"); end
  wrap #(.req_t(p::req64_t)) u (.req(req));
endmodule
module top; narrow n(); wide w(); narrow n2(); endmodule
"#;
    let mut lines = output(src);
    lines.sort();
    let want = ["top.n.u.g.u 32 4", "top.n2.u.g.u 32 4", "top.w.u.g.u 64 8"];
    assert_eq!(lines, want);
}

/// §20.11: one that does not hold still stops the elaboration.
#[test]
fn a_false_static_assertion_on_a_member_fails() {
    let src = r#"
module m (input struct packed { logic [4:0] id; logic v; } rq);
  if ($bits(rq.id) != 7) begin : g $error("id is %0d bits wide", $bits(rq.id)); end
endmodule
module top; struct packed { logic [4:0] id; logic v; } q; m u(.rq(q)); endmodule
"#;
    let e = simulate(src, 1000).err().expect("the assertion fails");
    assert!(format!("{e}").contains("id is 5 bits wide"), "{e}");
}

/// §25.3: the signals of an interface port are sized as before.
#[test]
fn a_signal_of_an_interface_port() {
    let src = r#"
interface bus #(parameter int W = 5) (); logic [W-1:0] sig; endinterface
module m (bus b);
  logic [7:0] sig;
  initial $display("%0d %0d", $bits(b.sig), $bits(sig));
endmodule
module top; bus #(9) i(); m u(.b(i)); endmodule
"#;
    assert_eq!(output(src), ["9 8"]);
}
