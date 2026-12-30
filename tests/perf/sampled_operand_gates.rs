//! §16.9.3: a `$past` whose gate is closed or whose own clock did not tick
//! takes no sample at a tick of the assertion. A compiled boolean reads every
//! sampled-value function before it runs, also one the interpreter would not
//! get to (`en || $past(f(), 1, g)`), and must take such a `$past` from its
//! history alone: evaluating the operand for a current value that nothing
//! uses called `f` at every tick. The interpreter still evaluates the operand
//! where it gets to the call, and one thing depends on that: a sampled-value
//! function in a `with` clause or in the body of a function that the operand
//! calls has its history from the first evaluation on. Those booleans stay
//! with the interpreter.
//!
//! `$rose`, `$fell`, `$stable`, `$changed` and `$past(x, 0)` do use the
//! current value. At a tick where it is not on file, the interpreter
//! evaluates the boolean.
use super::sampled_operand_code::{
    MODES, assert_no_divergence, counter_of, design_dir, refused_of, run_in, t_lines,
};

/// Every mode by itself, with every evaluation checked and with nothing
/// compiled, and whether it compiles.
fn modes() -> impl Iterator<Item = (Vec<(&'static str, &'static str)>, bool)> {
    let more = [
        None,
        Some(("XEZIM_PURE_VERIFY", "1")),
        Some(("XEZIM_PURE_EXPRS", "0")),
    ];
    MODES.iter().flat_map(move |env| {
        more.into_iter().map(|m| {
            let compiles = m != Some(("XEZIM_PURE_EXPRS", "0"));
            (env.iter().copied().chain(m).collect(), compiles)
        })
    })
}

/// Calls of the function in the operand of a `$past` that `en` keeps the
/// interpreter from: with its gate closed, open, open at every third tick and
/// open late, and with none; and in a `$rose`.
const CALLS: &str = "`timescale 1ps/1ps
module top;
  logic clk = 0;
  initial forever #5 clk = ~clk;
  logic en = 1, on = 1, g = 0, late = 0;
  int cyc = 0, n [6];
  function automatic bit f(int k); n[k]++; return 1; endfunction
  always @(negedge clk) begin
    cyc <= cyc + 1; g <= cyc % 3 == 1; late <= cyc >= 11;
  end
  a0: assert property (@(posedge clk) en || $past(f(0), 1, 1'b0));
  a1: assert property (@(posedge clk) en || $past(f(1), 1, on));
  a2: assert property (@(posedge clk) en || $past(f(2), 1, g));
  a3: assert property (@(posedge clk) en || $past(f(3), 2, late));
  a4: assert property (@(posedge clk) en || $past(f(4)));
  a5: assert property (@(posedge clk) en || $rose(f(5)));
  initial #203 begin
    foreach (n[i]) $display(\"T %0d calls %0d\", i, n[i]);
    $finish;
  end
endmodule
";

/// Two calls for the default value as the assertion is registered, and one
/// for each sample taken.
const CALLS_EXPECTED: [&str; 6] = [
    "T 0 calls 2",
    "T 1 calls 22",
    "T 2 calls 8",
    "T 3 calls 10",
    "T 4 calls 22",
    "T 5 calls 22",
];

/// `CALL` for `en` to keep the interpreter from, with its function's calls
/// counted. `slow` has three edges.
const ONE_CALL: &str = "`timescale 1ps/1ps
module top;
  logic clk = 0, slow = 0, x = 0, en = 1;
  initial forever #5 clk = ~clk;
  int cyc = 0, n = 0;
  function automatic bit f(bit v); n++; return v; endfunction
  always @(negedge clk) begin
    cyc <= cyc + 1; x <= ~x;
    if (cyc % 4 == 2) slow <= ~slow;
  end
  sequence s; @(posedge clk) x ##1 !x; endsequence
  a0: assert property (@(posedge clk) en || CALL);
  initial #203 begin $display(\"T calls %0d\", n); $finish; end
endmodule
";

/// Functions that need the current value of their operand at ticks where it
/// is not on file, and their operand's evaluations: with a clock of its own
/// or a closed gate the watch took no sample, and `triggered` counts by its
/// value after the sampler ran (§16.13.6), so it is sampled twice a tick.
const NOT_ON_FILE: [(&str, u64); 8] = [
    ("$rose(f(1), @(posedge slow))", 5),
    ("$fell(f(1), @(posedge slow))", 5),
    ("$stable(f(1), @(posedge slow))", 5),
    ("$changed(f(1), @(posedge slow))", 5),
    ("$past(f(1), 0, , @(posedge slow))", 5),
    ("$past(f(1), 0, 1'b0)", 2),
    ("$past(f(s.triggered), 0)", 42),
    ("$rose(f(s.triggered))", 42),
];

/// The operand's evaluations in `ONE_CALL` are `calls` in every mode, and the
/// interpreter evaluates the compiled boolean at `no_sample` of its ticks.
/// `tag` names the test's directory.
fn assert_calls(tag: &str, call: &str, calls: u64, no_sample: u64) {
    let dir = design_dir(tag, &ONE_CALL.replace("CALL", call));
    for (env, compiles) in modes() {
        let text = run_in(&dir, &env, &[]);
        let what = format!("{call} {env:?}:\n{text}");
        assert_eq!(t_lines(&text), [format!("T calls {calls}")], "{what}");
        assert_no_divergence(&text, &what);
        if compiles {
            // Two more booleans are the sequence's.
            assert_eq!(counter_of(&text, "sva_leaf", "compiled="), 3, "{what}");
            let left = refused_of(&text, "sva_leaf");
            let evals = left.iter().find(|r| r.0 == "no_sample").map_or(0, |r| r.2);
            assert_eq!(evals, no_sample, "{what}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Where a function needs a current value that is not on file, the
/// interpreter evaluates the boolean at that tick (`no_sample`), and gets to
/// the operand or not as it does with nothing compiled.
#[test]
fn a_current_value_not_on_file_is_left_to_the_interpreter() {
    for (call, calls) in NOT_ON_FILE {
        assert_calls("gate_live", call, calls, 20);
    }
}

/// `$past` of an earlier tick needs no current value (§16.9.3).
#[test]
fn a_past_of_an_earlier_tick_is_always_on_file() {
    assert_calls("gate_past", "$past(f(1), 1, , @(posedge slow))", 5, 0);
    assert_calls("gate_past", "$past(f(s.triggered), 1)", 42, 0);
}

/// The operand of `$past` is evaluated where its watch takes a sample, and at
/// no other tick, in every mode.
#[test]
fn a_closed_gate_leaves_the_operand_alone() {
    let dir = design_dir("gate_calls", CALLS);
    for (env, compiles) in modes() {
        let text = run_in(&dir, &env, &[]);
        assert_eq!(t_lines(&text), CALLS_EXPECTED, "{env:?}:\n{text}");
        assert_no_divergence(&text, &format!("{env:?}"));
        let compiled = counter_of(&text, "sva_leaf", "compiled=");
        let want = if compiles { 6 } else { 0 };
        assert_eq!(compiled, want, "{env:?}:\n{text}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Gated `$past` against histories kept in registers: with samples from the
/// first tick on (`p0`), with none at any tick (`p1`), with some at every
/// third tick (`p2`), and with none until the gate opens late (`p3` to `p7`:
/// one and two ticks back, of a function, signed, and of another gated
/// `$past`). `p8` goes back no tick and reads the operand's current value;
/// `p9` has a clock of its own. In `p10` and `p11` the operand calls a
/// function that reads `$past`, or has a `with` clause that does. They get to
/// it from `sel` on, or once `q` has an element, and that history is as old
/// when the gate opens because the interpreter evaluates the operand before.
const VALUES: &str = "`timescale 1ps/1ps
module top;
  logic clk = 0, slow = 0;
  initial forever #5 clk = ~clk;
  default clocking cb @(posedge clk); endclocking
  logic on = 1, off = 0, g = 0, late = 0, sel = 0;
  logic [7:0] a = 8'h35, b = 8'h0b;
  logic signed [7:0] s = -8'sd9;
  int q [$];
  int cyc = 0, pc [16], fc [16];
  always @(negedge clk) begin
    cyc <= cyc + 1; a <= a * 5 + 1; b <= {b[6:0], b[7] ^ b[3]}; s <= s * 3 + 8'sd1;
    g <= cyc % 3 == 1; late <= cyc >= 11; sel <= cyc >= 5;
    if (cyc % 4 == 2) slow <= ~slow;
    if (cyc == 5) q.push_back(1);
  end
  function automatic logic [7:0] sum(); return a ^ b; endfunction
  function automatic logic [7:0] was(); if (sel) return $past(a, 3); return 8'h55; endfunction
  // The histories in registers, from each operand's first value.
  logic [7:0] on1 = 8'h35 + 8'h0b, g1 = 8'h35 + 8'h0b, late1 = 8'h35 + 8'h0b, late2 = 8'h35 + 8'h0b;
  logic [7:0] f1 = 8'h35 ^ 8'h0b, w1 = 8'h55, a1 = 8'h35, a2 = 8'h35, a3 = 8'h35, n1 = 8'h35, in1 = 8'h35, c1 = 8'h35;
  logic signed [7:0] s1 = -8'sd9;
  int q1 = 0;
  always @(posedge clk) begin
    a1 <= a; a2 <= a1; a3 <= a2; on1 <= a + b;
    if (g) begin g1 <= a + b; in1 <= a; end
    if (late) begin
      late1 <= a + b; late2 <= late1; f1 <= a ^ b; s1 <= s; n1 <= in1;
      w1 <= sel ? a3 : 8'h55; q1 <= q.size() != 0 ? a1 : 0;
    end
  end
  // `slow` rises as `a` changes: `a1` is `a` before that time step.
  always @(posedge slow) c1 <= a1;
  p0: assert property (@(posedge clk) $past(8'(a + b), 1, on) === on1) pc[0]++; else fc[0]++;
  p1: assert property (@(posedge clk) $past(8'(a + b), 1, off) === 8'h40) pc[1]++; else fc[1]++;
  p2: assert property (@(posedge clk) $past(8'(a + b), 1, g) === g1) pc[2]++; else fc[2]++;
  p3: assert property (@(posedge clk) $past(8'(a + b), 1, late) === late1) pc[3]++; else fc[3]++;
  p4: assert property (@(posedge clk) $past(8'(a + b), 2, late) === late2) pc[4]++; else fc[4]++;
  p5: assert property (@(posedge clk) $past(sum(), 1, late) === f1) pc[5]++; else fc[5]++;
  p6: assert property (@(posedge clk) $past(s, 1, late) + 16'sd0 === 16'(s1)) pc[6]++; else fc[6]++;
  p7: assert property (@(posedge clk) $past($past(a, 1, g), 1, late) === n1) pc[7]++; else fc[7]++;
  p8: assert property (@(posedge clk) $past(8'(a + b), 0, g) === 8'(a + b)) pc[8]++; else fc[8]++;
  p9: assert property (@(posedge clk) $past(a, 1, , @(posedge slow)) === c1) pc[9]++; else fc[9]++;
  p10: assert property (@(posedge clk) $past(was(), 1, late) === w1) pc[10]++; else fc[10]++;
  p11: assert property (@(posedge clk) $past(int'(q.sum() with (int'($past(a)))), 1, late) === q1) pc[11]++; else fc[11]++;
  initial #203 begin
    for (int i = 0; i < 12; i++) $display(\"T %0d pass %0d fail %0d\", i, pc[i], fc[i]);
    $finish;
  end
endmodule
";

/// The lines of `VALUES` when every row holds at each of its 20 ticks.
fn every_row_holds() -> Vec<String> {
    let mut rows: Vec<String> = (0..12).map(|k| format!("T {k} pass 20 fail 0")).collect();
    rows.sort_unstable();
    rows
}

/// The booleans of `p10` and `p11` stay with the interpreter, and so does
/// `p5`'s: an operand that does not compile may call the function that reads
/// `$past`. The other nine compile, and `p8`, which needs the current value,
/// goes to the interpreter at the 14 ticks where its gate is closed.
fn assert_left_to_the_interpreter(text: &str) {
    assert_eq!(counter_of(text, "sva_leaf", "compiled="), 9, "{text}");
    let left = refused_of(text, "sva_leaf");
    let want = [("no_sample", 0, 14), ("sampled_value", 3, 60)];
    let want = want.map(|(why, n, evals)| (why.to_string(), n, evals));
    assert_eq!(left, want, "{text}");
}

/// Every `$past` has the value its registers hold, compiled, checked against
/// the interpreter at every evaluation, and interpreted.
#[test]
fn a_gated_past_reads_its_history() {
    let dir = design_dir("gate_values", VALUES);
    for (env, compiles) in modes() {
        let text = run_in(&dir, &env, &[]);
        assert_eq!(t_lines(&text), every_row_holds(), "{env:?}:\n{text}");
        assert_no_divergence(&text, &format!("{env:?}"));
        if compiles {
            assert_left_to_the_interpreter(&text);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same where the function of `p10` is a class method (§8.10).
#[test]
fn a_method_that_reads_past_stays_with_the_interpreter() {
    let design = VALUES
        .replace("$past(was()", "$past(k::was()")
        .replace(
            "function automatic logic [7:0] was()",
            "class k; static function logic [7:0] was()",
        )
        .replace(
            "return 8'h55; endfunction",
            "return 8'h55; endfunction endclass",
        );
    assert_eq!(design.matches("k::was()").count(), 1);
    let dir = design_dir("gate_method", &design);
    let text = run_in(&dir, &[], &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(t_lines(&text), every_row_holds(), "{text}");
    assert_left_to_the_interpreter(&text);
}
