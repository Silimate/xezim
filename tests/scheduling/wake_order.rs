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

/// `COUNTED` run with its double waits counted, and written out.
fn counted(order: &str) -> [Vec<String>; 2] {
    counted_and_written_out(COUNTED).map(|src| run(&src, Some(order)))
}

/// `src` with its double waits counted, and written out.
fn counted_and_written_out(src: &str) -> [String; 2] {
    [true, false].map(|repeat| {
        let mut src = src.to_string();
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
        src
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

/// §9.4.2.3, §14.13: the guard of `@(cb iff en)` is judged after the block
/// samples, later than `@(cb)` is seen. The digits are the processes in the
/// order they began to wait; EVENT is the clocking event or its clock edge,
/// SLOW one that comes with every second of them.
const CLOCKED: &str = r#"
module tb;
  bit clk, slow, en = 1, half;
  clocking cb @(posedge clk); endclocking
  clocking cs @(posedge slow); endclocking
  string first, last, counted, between, skipped, slower, killed, dropped;
  initial begin
    #1;
    fork
      forever begin @(EVENT iff en); first = {first, "1"}; end
      forever begin @(EVENT); first = {first, "2"}; end
      forever begin @(EVENT); last = {last, "1"}; end
      forever begin @(EVENT iff en); last = {last, "2"}; end
      forever begin TWICE(@(EVENT iff en)) counted = {counted, "1"}; end
      forever begin @(EVENT); counted = {counted, "2"}; end
      forever begin @(EVENT); between = {between, "1"}; end
      forever begin TWICE(@(EVENT iff en)) between = {between, "2"}; @(EVENT iff en); between = {between, "2"}; end
      forever begin @(EVENT); between = {between, "3"}; end
      forever begin @(EVENT iff en); between = {between, "4"}; end
      forever begin @(EVENT iff half); skipped = {skipped, "1"}; end
      forever begin @(EVENT); skipped = {skipped, "2"}; end
      forever begin @(EVENT iff en); skipped = {skipped, "3"}; end
      forever begin @(EVENT iff half); slower = {slower, "1"}; end
      forever begin @(SLOW); slower = {slower, "2"}; end
      begin
        fork forever begin @(EVENT); killed = {killed, "1"}; end join_none
        repeat (2) @(posedge clk);
        disable fork;
      end
      forever begin @(EVENT iff en); killed = {killed, "2"}; end
      forever begin @(EVENT); killed = {killed, "3"}; end
      forever begin @(EVENT); killed = {killed, "4"}; end
      begin
        fork forever begin @(EVENT iff en); dropped = {dropped, "1"}; end join_none
        repeat (2) @(posedge clk);
        disable fork;
      end
      forever begin @(EVENT iff en); dropped = {dropped, "2"}; end
      forever begin @(EVENT); dropped = {dropped, "3"}; end
    join_none
  end
  initial begin
    for (int i = 1; i <= 6; i++) begin
      half = i % 2 == 0;
      #5 clk = 1; slow = half;
      #5 clk = 0; slow = 0;
      first = {first, " "}; last = {last, " "}; counted = {counted, " "};
      between = {between, " "}; skipped = {skipped, " "}; slower = {slower, " "};
      killed = {killed, " "}; dropped = {dropped, " "};
    end
    $display("T| first %s", first);
    $display("T| last %s", last);
    $display("T| counted %s", counted);
    $display("T| between %s", between);
    $display("T| skipped %s", skipped);
    $display("T| slower %s", slower);
    $display("T| killed %s", killed);
    $display("T| dropped %s", dropped);
    $finish;
  end
endmodule
"#;

/// A guarded clocking event resumes its process in the place it has with the
/// clock edge itself, counted or not (§9.4.2.2), also after a false guard and
/// when a process before it was killed (§9.6.3) at that edge.
#[test]
fn fifo_keeps_the_place_of_a_guarded_clocking_wait() {
    let clocked = CLOCKED.replace("EVENT", "cb").replace("SLOW", "cs");
    let want = [
        "T| first 12 12 12 12 12 12 ",
        "T| last 12 12 12 12 12 12 ",
        "T| counted 2 12 2 12 2 12 ",
        "T| between 134 1234 1234 134 1234 1234 ",
        "T| skipped 23 123 23 123 23 123 ",
        "T| slower  12  12  12 ",
        "T| killed 1234 234 234 234 234 234 ",
        "T| dropped 123 23 23 23 23 23 ",
    ];
    for src in counted_and_written_out(&clocked) {
        assert_eq!(run(&src, Some("fifo")), want);
    }
    let edge = CLOCKED
        .replace("EVENT", "posedge clk")
        .replace("SLOW", "posedge slow");
    let [edge, _] = counted_and_written_out(&edge);
    assert_eq!(run(&edge, Some("fifo"))[..6], want[..6]);
}

/// §9.4.2.3, §9.7: the guard of process 3 calls a function that kills another
/// process at the third event, before or after that one's guard is judged. The
/// rest keep their order.
#[test]
fn fifo_keeps_the_order_when_a_guard_kills_a_process() {
    let src = r#"
module tb;
  bit clk;
  int n;
  string s;
  process p[6];
  clocking cb @(posedge clk); endclocking
  function bit kill_one();
    if (n == 3) p[KILLED].kill();
    return 1;
  endfunction
  initial begin
    #1;
    fork
      begin p[1] = process::self(); forever begin @(cb iff n > 0); s = {s, "1"}; end end
      begin p[2] = process::self(); forever begin @(cb); s = {s, "2"}; end end
      forever begin @(cb iff kill_one()); s = {s, "3"}; end
      begin p[4] = process::self(); forever begin @(cb); s = {s, "4"}; end end
      begin p[5] = process::self(); forever begin @(cb iff n > 0); s = {s, "5"}; end end
    join_none
  end
  initial begin
    repeat (5) begin n++; #5 clk = 1; #5 clk = 0; s = {s, " "}; end
    $display("T| %s", s);
    $finish;
  end
endmodule
"#;
    for (killed, rest) in [("1", "2345"), ("2", "1345"), ("4", "1235"), ("5", "1234")] {
        let got = run(&src.replace("KILLED", killed), Some("fifo"));
        assert_eq!(got, [format!("T| 12345 12345 {rest} {rest} {rest} ")]);
    }
}

/// Under `lifo` the guarded ones follow the others, in order.
#[test]
fn lifo_resumes_guarded_clocking_waits_last() {
    let clocked = CLOCKED.replace("EVENT", "cb").replace("SLOW", "cs");
    for src in counted_and_written_out(&clocked) {
        let got = run(&src, Some("lifo"));
        assert_eq!(got[0], "T| first 21 21 21 21 21 21 ");
        assert_eq!(got[1], "T| last 12 12 12 12 12 12 ");
        assert_eq!(got[2], "T| counted 2 21 2 21 2 21 ");
    }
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
