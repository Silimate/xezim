//! §4.7: processes that one event wakes may resume in any order; §9.4.2 and
//! §15.5.2 only say which ones wake. `XEZIM_WAKE_ORDER` picks the order:
//! `fifo` resumes them as they began to wait, `lifo` the last one first.
use std::process::{Command, Output};

fn start(src: &str, order: Option<&str>) -> Output {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_wake_order_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let file = dir.join("t.sv");
    std::fs::write(&file, src).expect("write design");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    cmd.args(["--no-cache", "-s", "tb"]).arg(&file);
    match order {
        Some(o) => cmd.env("XEZIM_WAKE_ORDER", o),
        None => cmd.env_remove("XEZIM_WAKE_ORDER"),
    };
    let out = cmd.output().expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// The `T|` lines of a run that must succeed.
fn run(src: &str, order: Option<&str>) -> Vec<String> {
    let out = start(src, order);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "simulation failed:\n{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text.lines()
        .filter(|l| l.starts_with("T|"))
        .map(str::to_string)
        .collect()
}

/// Three processes wait for the same event four times: an edge, a change, a
/// named event, a net, a guarded edge and an edge behind a virtual interface.
/// One digit per resumption; 1, 2 and 3 are the processes in starting order.
/// In `joined`, process 1 begins to wait one edge after process 2.
const SAME_EVENT: &str = r#"
`timescale 1ns/1ns
interface ifc (input bit clk); endinterface
module tb;
  bit clk;
  int v;
  event ev;
  wire w;
  assign w = clk;
  ifc bus (clk);
  longint edges, changes, events, nets, guarded, methods, joined;
  class monitor;
    virtual ifc vif;
    int id;
    task run();
      forever begin
        @(posedge vif.clk);
        methods = methods * 10 + id;
      end
    endtask
  endclass
  monitor m[3];
  for (genvar g = 1; g <= 3; g++) begin : p
    initial forever begin @(posedge clk); edges = edges * 10 + g; end
    initial forever begin @(v); changes = changes * 10 + g; end
    initial forever begin @(ev); events = events * 10 + g; end
    initial forever begin @(posedge w); nets = nets * 10 + g; end
    initial forever begin @(posedge clk iff v >= 0); guarded = guarded * 10 + g; end
  end
  initial foreach (m[i]) begin
    m[i] = new;
    m[i].vif = bus;
    m[i].id = i + 1;
    fork
      automatic int k = i;
      m[k].run();
    join_none
  end
  initial begin
    #12;
    forever begin @(posedge clk); joined = joined * 10 + 1; end
  end
  initial forever begin @(posedge clk); joined = joined * 10 + 2; end
  initial begin
    repeat (4) begin
      #5 clk = 1; v++; -> ev;
      #5 clk = 0;
    end
    $display("T| edges %0d", edges);
    $display("T| changes %0d", changes);
    $display("T| events %0d", events);
    $display("T| nets %0d", nets);
    $display("T| guarded %0d", guarded);
    $display("T| methods %0d", methods);
    $display("T| joined %0d", joined);
    $finish;
  end
endmodule
"#;

const KINDS: [&str; 6] = ["edges", "changes", "events", "nets", "guarded", "methods"];

/// First come, first served: the order is the same each time, and a process
/// that joins later resumes after the others (§4.7 allows any order).
#[test]
fn fifo_keeps_the_order_of_processes_waiting_for_the_same_event() {
    let mut want: Vec<String> = KINDS
        .iter()
        .map(|k| format!("T| {k} 123123123123"))
        .collect();
    want.push("T| joined 2212121".to_string());
    assert_eq!(run(SAME_EVENT, Some("fifo")), want);
}

/// Last come, first served: the order turns around each time (§4.7).
#[test]
fn lifo_resumes_the_last_waiter_first() {
    let mut want: Vec<String> = KINDS
        .iter()
        .map(|k| format!("T| {k} 321123321123"))
        .collect();
    want.push("T| joined 2122112".to_string());
    assert_eq!(run(SAME_EVENT, Some("lifo")), want);
}

/// Without the variable the order is the default one.
#[test]
fn default_order() {
    assert_eq!(run(SAME_EVENT, None), run(SAME_EVENT, Some("fifo")));
}

/// §4.4, §10.3: the update of a continuous assignment is an event of its own,
/// so the waiters of `n` resume after those of `clk`, in either order.
/// Processes that wait for a net at once are armed before the time-0 settle;
/// they are no exception.
#[test]
fn waiters_of_a_driven_net_follow_those_of_its_source() {
    for delay in ["", "#1"] {
        let src = r#"
module tb;
  bit clk;
  wire n;
  assign n = clk;
  initial begin DELAY @(posedge n); $display("T| n1"); end
  initial begin DELAY @(posedge clk); $display("T| c1"); end
  initial begin DELAY @(posedge n); $display("T| n2"); end
  initial begin DELAY @(posedge clk); $display("T| c2"); end
  initial #2 clk = 1;
endmodule
"#
        .replace("DELAY", delay);
        let order = |o| run(&src, Some(o)).join(" ").replace("T| ", "");
        assert_eq!(order("fifo"), "c1 c2 n1 n2", "delay {delay:?}");
        assert_eq!(order("lifo"), "c2 c1 n2 n1", "delay {delay:?}");
    }
}

/// §4.4.2.2, §4.5: a process that waits in a `foreach` over two dimensions runs
/// the scheduler on its own stack. In either order the others resume in their
/// time slot, and the edge of `c0` comes before the update of `d`.
#[test]
fn a_waiting_loop_keeps_the_time_slot_in_both_orders() {
    let src = r#"
module tb;
  bit clk, c0, d, q;
  int n, m[2][2];
  always @(posedge clk) n <= n + 1;
  always @(posedge c0) q <= d;
  initial begin @(posedge clk); $display("T| first %0d at %0t", n, $time); end
  initial begin @(posedge clk); foreach (m[i, j]) #1; $display("T| loop %0d at %0t", n, $time); end
  initial begin @(posedge clk); $display("T| last %0d at %0t", n, $time); c0 = 1; d <= 1; end
  initial begin #5 clk = 1; #20 $display("T| q %b", q); $finish; end
endmodule
"#;
    for order in ["fifo", "lifo"] {
        let mut got = run(src, Some(order));
        got.sort();
        let want = [
            "T| first 0 at 5",
            "T| last 0 at 5",
            "T| loop 1 at 9",
            "T| q 0",
        ];
        assert_eq!(got, want, "{order}");
    }
}

/// §9.4.2.2, §9.4.5: `repeat (2) @(e);` waits twice, like `@(e); @(e);`, so a
/// process in it keeps its place among the waiters of `e` under `fifo`, and so
/// does one whose guard (§9.4.2.3) was false. Process 2 counts, 1 and 3 do not.
const COUNTED: &str = r#"
interface ifc (input bit clk); endinterface
program prg (input bit clk);
  initial fork
    forever begin @(posedge clk); tb.programs = {tb.programs, "1"}; end
    forever begin TWICE(@(posedge clk)) tb.programs = {tb.programs, "2"}; @(posedge clk); tb.programs = {tb.programs, "2"}; end
    forever begin @(posedge clk); tb.programs = {tb.programs, "3"}; end
  join
endprogram
module tb;
  bit clk, en, x, y;
  event ev;
  wire w;
  assign w = clk;
  ifc bus (clk);
  prg pr (clk);
  clocking cb @(posedge clk); endclocking
  string edges, events, nets, guarded, methods, programs, delayed, clocked;
  class monitor;
    virtual ifc vif;
    task plain(string id);
      forever begin @(posedge vif.clk); methods = {methods, id}; end
    endtask
    task counted(string id);
      forever begin
        TWICE(@(posedge vif.clk)) methods = {methods, id};
        @(posedge vif.clk); methods = {methods, id};
      end
    endtask
  endclass
  monitor m = new;
  initial begin
    m.vif = bus;
    #1;
    fork
      forever begin @(posedge clk); edges = {edges, "1"}; end
      forever begin TWICE(@(posedge clk)) edges = {edges, "2"}; @(posedge clk); edges = {edges, "2"}; end
      forever begin @(posedge clk); edges = {edges, "3"}; end
      forever begin @(ev); events = {events, "1"}; end
      forever begin TWICE(@(ev)) events = {events, "2"}; @(ev); events = {events, "2"}; end
      forever begin @(ev); events = {events, "3"}; end
      forever begin @(posedge w); nets = {nets, "1"}; end
      forever begin TWICE(@(posedge w)) nets = {nets, "2"}; @(posedge w); nets = {nets, "2"}; end
      forever begin @(posedge w); nets = {nets, "3"}; end
      forever begin @(posedge clk); guarded = {guarded, "1"}; end
      forever begin TWICE(@(posedge clk iff en)) guarded = {guarded, "2"}; end
      forever begin @(posedge clk); guarded = {guarded, "3"}; end
      forever begin @(posedge clk); delayed = {delayed, "1"}; end
      forever begin ASSIGN(x = @(posedge clk)) delayed = {delayed, "2"}; @(posedge clk); delayed = {delayed, "2"}; end
      forever begin @(posedge clk); delayed = {delayed, "3"}; end
      forever begin @(cb); clocked = {clocked, "1"}; end
      forever begin ASSIGN(y = @(cb)) clocked = {clocked, "2"}; @(cb); clocked = {clocked, "2"}; end
      forever begin @(cb); clocked = {clocked, "3"}; end
      m.plain("1");
      m.counted("2");
      m.plain("3");
    join_none
  end
  always @(negedge clk) begin
    edges = {edges, " "}; events = {events, " "}; nets = {nets, " "};
    guarded = {guarded, " "}; methods = {methods, " "}; programs = {programs, " "};
    delayed = {delayed, " "}; clocked = {clocked, " "};
  end
  initial begin
    for (int i = 1; i <= 6; i++) begin
      en = i != 2;
      #5 clk = 1; -> ev;
      #5 clk = 0;
    end
    #1;
    $display("T| edges %s", edges);
    $display("T| events %s", events);
    $display("T| nets %s", nets);
    $display("T| methods %s", methods);
    $display("T| programs %s", programs);
    $display("T| delayed %s", delayed);
    $display("T| clocked %s", clocked);
    $display("T| guarded %s", guarded);
    $finish;
  end
endmodule
"#;

/// `COUNTED` with its double waits counted, and written out.
fn counted(order: &str) -> [Vec<String>; 2] {
    [true, false].map(|repeat| {
        let mut src = COUNTED.to_string();
        for marker in ["TWICE(", "ASSIGN("] {
            while let Some(at) = src.find(marker) {
                let len = src[at..].find(")) ").expect("end of the marker") + 1;
                let arg = &src[at + marker.len()..at + len];
                let wait = &arg[arg.find('@').expect("an event")..];
                let text = match arg.split_once(" = ") {
                    Some((lhs, _)) if repeat => format!("{lhs} = repeat (2) {wait} 1;"),
                    _ if repeat => format!("repeat (2) {wait};"),
                    _ => format!("{wait}; {wait};"),
                };
                src.replace_range(at..at + len + 1, &text);
            }
        }
        run(&src, Some(order))
    })
}

/// The lines of `COUNTED` whose waits have no guard.
const UNGUARDED: [&str; 6] = ["edges", "events", "nets", "methods", "programs", "delayed"];

#[test]
fn fifo_keeps_the_place_of_a_counted_wait() {
    let [repeated, written_out] = counted("fifo");
    assert_eq!(repeated, written_out);
    for (line, kind) in repeated.iter().zip(UNGUARDED.iter().chain(&["clocked"])) {
        assert_eq!(*line, format!("T| {kind} 13 123 123 13 123 123 "));
    }
    // The guard is false on the second edge: the others wait again, it does not.
    assert_eq!(repeated[7], "T| guarded 13 13 213 13 213 13 ");
}

/// Under `lifo` a counted wait keeps the place it took at its start.
#[test]
fn lifo_leaves_a_counted_wait_in_its_place() {
    let [repeated, _] = counted("lifo");
    for (line, kind) in repeated.iter().zip(UNGUARDED) {
        assert_eq!(*line, format!("T| {kind} 31 132 231 13 312 213 "));
    }
    // Clocking events resume their waiters in order (§14.13) whatever is chosen.
    assert_eq!(repeated[6], "T| clocked 13 213 213 13 213 213 ");
    assert_eq!(repeated[7], "T| guarded 31 13 312 13 312 13 ");
}

/// §4.5, §9.4.2, §23.3.3: a process whose first statement waits for an input
/// port is armed before the time-0 settle. Its place on the first edge is the
/// one it has on all others: the waiters of an interface's port come last.
#[test]
fn a_port_waiter_has_the_same_place_on_the_first_edge() {
    let src = r#"
interface ifc (input bit clk);
  initial begin @(posedge clk); tb.s = {tb.s, "I"}; forever begin @(posedge clk); tb.s = {tb.s, "I"}; end end
endinterface
module child (input bit clk);
  initial begin @(posedge clk); tb.s = {tb.s, "C"}; forever begin @(posedge clk); tb.s = {tb.s, "C"}; end end
endmodule
module tb;
  bit clk;
  string s;
  ifc bus (clk);
  child u (clk);
  initial begin @(posedge clk); s = {s, "T"}; forever begin @(posedge clk); s = {s, "T"}; end end
  initial begin
    repeat (4) begin #5 clk = 1; #5 clk = 0; s = {s, " "}; end
    $display("T| %s", s);
    $finish;
  end
endmodule
"#;
    assert_eq!(run(src, Some("fifo")), ["T| CTI CTI CTI CTI "]);
}

/// Any other value is an error, and nothing runs.
#[test]
fn unknown_order_is_an_error() {
    let out = start(
        "module tb; initial $display(\"T| ran\"); endmodule",
        Some("random"),
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).lines().last(),
        Some("Error: XEZIM_WAKE_ORDER=random: want fifo or lifo")
    );
    assert!(!String::from_utf8_lossy(&out.stdout).contains("T|"));
}
