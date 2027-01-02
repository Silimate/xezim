//! #690: §13.4.3, §7.4.1, §10.9.2: a constant function may fill a packed array
//! of structures an element at a time (`m[i] = '{…}`), and has all of an array
//! that it is given: a parameter set from the call has the value that the call
//! has at run time. The filled array was all zeros, and only the first element
//! of a formal was there. Expected lines agree with Verilator 5.046 except in
//! the last two tests, which it can't build or evaluates without x and z:
//! there, slang 11 evaluates the constants to the expected values.

use xezim::simulate;

fn output(src: &str) -> Vec<String> {
    let sim = simulate(src, 1000).unwrap_or_else(|e| panic!("{e}\n{src}"));
    sim.output.iter().map(|o| o.message.clone()).collect()
}

/// Elements set from patterns with calls, a condition and a nested
/// concatenation, in a loop too, and the table read back by another function.
#[test]
fn a_table_filled_with_patterns() {
    let src = r#"
package p;
  localparam int unsigned N = 6;
  localparam int unsigned IW = 3;
  typedef enum logic [1:0] {OFF, SLOW, FAST = 3} mode_t;
  typedef struct packed {
    logic [IW-1:0] id;
    struct packed { mode_t mode; logic odd; } kind;
    logic [15:0] lo;
    logic [15:0] hi;
  } entry_t;
  function automatic int unsigned base(int unsigned k); return 16 * k + 4; endfunction
  function automatic entry_t [N-1:0] make();
    entry_t [N-1:0] t;
    t[0] = '{id: 7, kind: {SLOW, 1'b0}, lo: 0, hi: base(0) - 1};
    t[1] = '{id: 0, kind: {FAST, 1'b1}, lo: base(0), hi: base(1) - 1};
    for (int unsigned k = 0; k < N - 2; k++) begin
      t[2+k] = '{
        id: IW'(1 + k), kind: {OFF, 1'b0}, lo: base(k + 1),
        hi: (k == N - 3) ? (16'h200 - 1) : (base(k + 2) - 1)
      };
    end
    return t;
  endfunction
  localparam entry_t [N-1:0] TABLE = make();
  function automatic bit in_order();
    for (int i = 1; i < N; i++) if (TABLE[i].lo != TABLE[i-1].hi + 1) return 0;
    return 1;
  endfunction
endpackage
module top;
  import p::*;
  if (!p::in_order()) begin : g $error("a gap in the table"); end
  initial begin
    $display("%h", p::TABLE);
    $display("%h", p::make());
    for (int i = 0; i < 6; i++)
      $display("%0d %b %0d %0d", TABLE[i].id, TABLE[i].kind, TABLE[i].lo, TABLE[i].hi);
  end
endmodule
"#;
    assert_eq!(
        output(src),
        [
            "80011007fd80034004340009000cc8001400231c0010004fa00000003",
            "80011007fd80034004340009000cc8001400231c0010004fa00000003",
            "7 010 0 3",
            "0 111 4 19",
            "1 000 20 35",
            "2 000 36 51",
            "3 000 52 67",
            "4 000 68 511",
        ]
    );
}

/// §27.5: functions of an array that they are given size a parameter and
/// steer a generate `if`.
#[test]
fn an_array_given_to_a_function() {
    let src = r#"
package p;
  typedef struct packed { logic on; logic [7:0] lo; logic [7:0] hi; } span_t;
  typedef span_t [3:0] spans_t;
  function automatic int unsigned count(spans_t s);
    int unsigned n;
    n = 0;
    for (int unsigned i = 0; i < 4; i++) if (s[i].on) n += s[i].hi - s[i].lo + 1;
    return n;
  endfunction
  function automatic logic has(spans_t s, int unsigned x);
    logic r;
    r = 0;
    for (int unsigned i = 0; i < 4; i++) if (s[i].on && x >= s[i].lo && x <= s[i].hi) r = 1;
    return r;
  endfunction
endpackage
module m #(parameter p::spans_t S = '0) ();
  localparam int unsigned N = p::count(S);
  logic [11:0] in, now;
  for (genvar i = 0; i < 12; i++) begin : g
    if (p::has(S, i)) begin : yes assign in[i] = 1; end else begin : no assign in[i] = 0; end
  end
  initial begin
    for (int i = 0; i < 12; i++) now[i] = p::has(S, i);
    #1 $display("constant %0d %b, run time %0d %b", N, in, p::count(S), now);
  end
endmodule
module top;
  m #(.S('{'{1, 9, 10}, '{0, 0, 0}, '{1, 4, 6}, '{1, 0, 0}})) u ();
endmodule
"#;
    assert_eq!(
        output(src),
        ["constant 6 011001110001, run time 6 011001110001"]
    );
}

/// Calls that the elaborator leaves to the run time: one that writes a member
/// of an element, a pattern for a formal that is an array of structures, and
/// a type that a class's parameter sizes.
#[test]
fn calls_left_to_the_run_time() {
    let src = r#"
class C #(int P = 5);
  typedef logic [P-1:0] v_t;
  typedef struct packed { logic b; v_t a; } s_t;
  static function automatic int f(int n);
    s_t [2:1] m;
    m = '0;
    m[1].b = n > 2;
    m[2].a = n;
    return m;
  endfunction
endclass
module top;
  typedef struct packed { logic v; logic [7:0] a; } r_t;
  typedef r_t [2:0] map_t;
  int three = 3;
  function automatic int g(map_t m, int n);
    m[1].a = n;
    return m;
  endfunction
  localparam int A = g('{'{1, 3}, '{0, 4}, '{1, 5}}, 3);
  localparam int B = g('{default: '0}, 3);
  localparam int K = C#(6)::f(3);
  initial begin
    $display("constant %h %h %h", A, B, K);
    $display(
      "run time %h %h %h", g('{'{1, 3}, '{0, 4}, '{1, 5}}, three),
      g('{default: '0}, three), C#(6)::f(three));
  end
endmodule
"#;
    assert_eq!(
        output(src),
        [
            "constant 040c0705 00000600 000001c0",
            "run time 040c0705 00000600 000001c0",
        ]
    );
}

/// §6.11.2, §7.2.1: x and z are 0 in a two-state variable and in a two-state
/// member that is written or read, also beside an array of structures.
#[test]
fn x_and_z_in_two_state_bits() {
    let src = r#"
package p;
  typedef struct packed { bit [7:0] a; } r_t;
  typedef r_t [2:0] rs_t;
  typedef struct packed { bit [3:0] b; logic [3:0] l; } q_t;
  typedef q_t [2:0] qs_t;
  function automatic bit f(rs_t m, int n); return m[n-1] === 8'h00; endfunction
  function automatic bit g(int n); rs_t m; m = 'x; return m[n-2] === 8'h00; endfunction
  function automatic bit h(int n); rs_t m; m = '1; m[n-2] = '{a: 'z}; return m === 24'hff00ff; endfunction
  function automatic bit i(int n); rs_t m; m = '1; m[n-2] = 8'bzx1; return m === 24'hff01ff; endfunction
  function automatic bit j(int n); rs_t m; bit [3:0] v; m = '0; v = 4'b1x0z; return v === n + 5; endfunction
  function automatic bit k(qs_t m, int n); return m[n-1] === 8'h0x; endfunction
  function automatic bit l(int n); qs_t m; m = '1; m[1] = '{b: 'x, l: 'x}; return m[n-2] === 8'h0x; endfunction
  function automatic bit r(int n); qs_t m; m = 'x; return {m[n-2], m[n-2].b} === 12'hxx0; endfunction
endpackage
module top;
  import p::*;
  int three = 3;
  localparam bit [7:0] V = {
    f('{'{a: 'x}, '{a: 1}, '{a: 2}}, 3), g(3), h(3), i(3), j(3),
    k('{'{b: 'x, l: 'x}, 8'h11, 8'h22}, 3), l(3), r(3)
  };
  initial begin
    $display("constant %b", V);
    $display(
      "run time %b%b%b%b%b%b%b%b", f('{'{a: 'x}, '{a: 1}, '{a: 2}}, three), g(three), h(three),
      i(three), j(three), k('{'{b: 'x, l: 'x}, 8'h11, 8'h22}, three), l(three), r(three));
  end
endmodule
"#;
    assert_eq!(output(src), ["constant 11111111", "run time 11111111"]);
}
