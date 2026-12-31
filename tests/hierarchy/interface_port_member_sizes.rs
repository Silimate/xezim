//! IEEE 1800-2023 §20.6.2, §20.7, §25.3: `$bits` and the array queries of an
//! interface port's member size ports and variables, end generate loops and
//! choose generate blocks, each instance by the interface connected to it.
//! They read 0 at elaboration: a port was a bit wide, a generate condition
//! took the other branch and a loop made no blocks, while the same query at
//! run time was right.

use xezim::simulate;

#[track_caller]
fn check_output(src: &str, expected: &str) {
    let sim = simulate(src, 100).unwrap_or_else(|e| panic!("{e}"));
    let mut out: Vec<_> = (sim.output.iter())
        .filter_map(|o| o.message.strip_prefix("CHECK "))
        .collect();
    out.sort_unstable();
    assert_eq!(out.join("\n"), expected);
}

/// §20.6.2, §20.7, §25.3: an adapter for two buses of different sizes; both
/// instances have the same parameters of their own.
#[test]
fn sizes_come_from_the_connected_interface() {
    check_output(
        r#"
interface axi_if #(parameter int AW = 32, parameter int IW = 4, parameter type user_t = logic);
  typedef struct packed { logic [IW-1:0] id; user_t user; } tag_t;
  logic [AW-1:0] addr; tag_t tag; logic [1:0][7:0] lanes;
  modport slv (input addr, tag, lanes);
endinterface
module adapter (axi_if.slv s, input logic [$bits(s.addr)-1:0] strap, input logic [31:0] n);
  logic [$bits(s.tag.id)-1:0] id;
  logic [$bits(s.tag)-1:0] tag;
  logic [$size(s.lanes)-1:0] lanes;
  logic [$bits(s.tag.user)-1:0] user;
  logic [$bits(s.addr):0] ones = '0;
  string kind;
  assign user = s.tag.user;
  if ($bits(s.addr) > 32) begin : g_wide initial kind = "wide"; end
  else begin : g_narrow initial kind = "narrow"; end
  for (genvar i = 0; i < $bits(s.addr); i++) begin : g_bit initial ones[i] = 1'b1; end
  leaf #(.W($bits(id))) u_leaf ();
  initial #1 begin
    $display("CHECK %m %s id=%0d tag=%0d lanes=%0d strap=%h user=%h/%0d ones=%0d leaf=%0d", kind,
             $bits(id), $bits(tag), $bits(lanes), strap, user, $bits(user), $countones(ones), $bits(u_leaf.v));
    assert ($bits(s.addr) == n && $bits(strap) == n && $bits(s.tag) == $bits(tag));
  end
endmodule
module leaf #(parameter int W = 1) (); logic [W-1:0] v; endmodule
module top;
  axi_if #(.AW(48), .IW(6), .user_t(logic [11:0])) wide ();
  axi_if narrow ();
  adapter a (.s(wide), .strap(48'hfedc_ba98_7654), .n(48));
  adapter b (.s(narrow.slv), .strap(32'hdead_beef), .n(32));
  initial begin wide.tag = {6'h2a, 12'habc}; narrow.tag = 5'b10101; end
endmodule
"#,
        "\
top.a wide id=6 tag=18 lanes=2 strap=fedcba987654 user=abc/12 ones=48 leaf=6
top.b narrow id=4 tag=5 lanes=2 strap=deadbeef user=1/1 ones=32 leaf=4",
    );
}

/// §23.3.3.5, §25.3: a struct bridge (variables sized by a forwarded port), an
/// element of an interface array and a bus inside a bus.
#[test]
fn sizes_reach_through_forwarded_and_nested_ports() {
    check_output(
        r#"
interface bus_if #(int W = 8) (); logic [W-1:0] data; logic [W/2:1] be [3]; endinterface
interface pair_if #(int W = 8) (); bus_if #(W) lo (); bus_if #(2 * W) hi (); endinterface
module bridge (bus_if b);
  logic [$bits(b.data)-1:0] q; assign q = ~b.data;
  logic [$left(b.be, 2)-1:0] be; logic [$size(b.be)-1:0] n; logic [$bits(b.be)-1:0] all;
  initial #1 $display("CHECK %m %0d %0d %0d %0d %h", $bits(q), $bits(be), $bits(n), $bits(all), q);
endmodule
module mid (bus_if m); bridge u (.b(m)); endmodule
module both (pair_if p);
  if ($bits(p.lo.data) + 6 == $bits(p.hi.data)) begin : g initial #1 $display("CHECK %m %0d", $bits(p.hi.data)); end
  else begin : g initial #1 $display("CHECK %m bad"); end
endmodule
module top;
  bus_if #(12) one (); bus_if #(20) two [1:0] (); pair_if #(6) pair ();
  mid a (one); mid b (two[1]); both c (pair); bridge d (pair.hi);
  initial begin one.data = 12'h123; two[1].data = 20'h45678; pair.hi.data = 12'h9ab; end
endmodule
"#,
        "\
top.a.u 12 6 3 18 edc
top.b.u 20 10 3 30 ba987
top.c.g 12
top.d 12 6 3 18 654",
    );
}

/// §11.2.1: a size that is only known at run time cannot choose a generate
/// block; it read as 0 there.
#[test]
fn a_run_time_size_in_a_generate_condition_is_an_error() {
    let src = |body: &str| {
        format!(
            "interface q_if (); int q[$]; endinterface
module dut (q_if b);
  {body}
endmodule
module top; q_if i (); dut u (i); endmodule"
        )
    };
    let e = match simulate(&src("if ($size(b.q) == 0) begin : g logic x; end"), 10) {
        Err(e) => e,
        Ok(_) => panic!("accepted a dynamic size in a generate condition"),
    };
    assert!(e.contains("$size of a member of interface port 'b'"), "{e}");
    check_output(
        &src("initial begin b.q = '{1, 2, 3}; $display(\"CHECK %0d\", $size(b.q)); end"),
        "3",
    );
}

/// §13.3, §13.4, §23.9: the arguments, results and variables of a subroutine
/// have the sizes of its instance (a table of addresses lost all but one bit),
/// and a block's own variable hides the interface port.
#[test]
fn sizes_reach_into_subroutines_and_blocks() {
    check_output(
        r#"
interface axi_if #(parameter int AW = 32) (); logic [AW-1:0] addr; endinterface
module bfm (axi_if s);
  typedef struct packed { logic [2:0] addr; } own_t;
  int kept;
  task automatic remember(int n, ref logic [$bits(s.addr)-1:0] seen [4], input logic [$bits(s.addr)-1:0] a);
    logic [$bits(s.addr)-1:0] last = seen[n];
    seen[n] = a; kept = $bits(last);
  endtask
  function automatic logic [$bits(s.addr)-1:0] next(logic [$bits(s.addr)-1:0] a); return a + 'h11; endfunction
  initial begin : run
    automatic logic [$bits(s.addr)-1:0] seen [4] = '{default: '1};
    #1 remember(2, seen, next(s.addr));
    begin : inner
      automatic own_t s = '1;
      $display("CHECK %m %h %h %0d own=%0d", seen[1], seen[2], kept, $bits(s.addr));
    end
  end
endmodule
module top;
  axi_if #(48) wide (); axi_if #(12) narrow ();
  bfm a (wide); bfm b (narrow);
  initial begin wide.addr = 48'hfedc_ba98_7654; narrow.addr = 12'habc; end
endmodule
"#,
        "\
top.a.run.inner ffffffffffff fedcba987665 48 own=3
top.b.run.inner fff acd 12 own=3",
    );
}

/// §20.6.2, §26.3: `$bits` of a package's constant sizes the arguments of the
/// package's own subroutines and the variables of a module that imports it,
/// whether or not the top module does.
#[test]
fn package_constants_have_their_size_everywhere() {
    check_output(
        r#"
package part_pkg;
  localparam logic [39:0] Default = 40'h12_3456_789a;
  function automatic logic [15:0] top_bytes(logic [$bits(Default)/8-1:0][7:0] data);
    return {data[4], data[3]};
  endfunction
endpackage
module leaf #(parameter int W = 1) (); logic [W-1:0] v; endmodule
module ctrl import part_pkg::*; ();
  logic [$bits(Default)/8-1:0][7:0] data;
  localparam int N = $bits(Default);
  int blocks = 0;
  leaf #(.W($bits(part_pkg::Default))) u_leaf ();
  assign data = Default;
  for (genvar i = 0; i < $bits(Default)/8; i++) begin : g_byte
    logic [$bits(part_pkg::Default)-1:0] whole;
    assign whole = Default >> (8 * i);
    initial #2 if (whole[7:0] == data[i]) blocks++;
  end
  initial #3 $display("CHECK %m %h %h %0d leaf=%0d blocks=%0d", data, top_bytes(data), N, $bits(u_leaf.v), blocks);
endmodule
module top; ctrl c (); endmodule
"#,
        "top.c 123456789a 1234 40 leaf=40 blocks=5",
    );
}

/// §20.7, §23.10: a parameter value that asks for the size of a variable of an
/// enumeration or a structure. `$size` of the enumeration gave 0, which made
/// the ports two bits wide.
#[test]
fn parameter_values_have_the_size_of_a_variable() {
    check_output(
        r#"
module sync #(parameter int unsigned WIDTH = 1) (input logic [WIDTH-1:0] d, output logic [WIDTH-1:0] q);
  assign q = d;
  initial #1 $display("CHECK %m %0d %h", WIDTH, q);
endmodule
module top;
  typedef enum logic [16:0] {Idle = 17'h1, Last = 17'h1_0000} state_e;
  typedef struct packed { state_e now; logic [2:0] n; } pair_t;
  state_e state = Last; pair_t pair = '1;
  logic [16:0] a, b; logic [19:0] c;
  sync #(.WIDTH($size(state))) u_size (.d(state), .q(a));
  sync #(.WIDTH($bits(state))) u_bits (.d(state), .q(b));
  sync #(.WIDTH($bits(pair))) u_pair (.d(pair), .q(c));
endmodule
"#,
        "\
top.u_bits 17 10000
top.u_pair 20 fffff
top.u_size 17 10000",
    );
}
