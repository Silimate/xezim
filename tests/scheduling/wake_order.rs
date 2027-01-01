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
    assert_eq!(run(SAME_EVENT, None), run(SAME_EVENT, Some("lifo")));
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
