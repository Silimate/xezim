//! §4.4.2.2, §10.3.3: zero-delay loops end at the settle limit. A loop of
//! zero-delay assignments, or of zero-delay gates or primitives, changes
//! its nets in every late round of the time slot. Once the rounds that
//! change a net again reach the settle limit, the run warns as a settle
//! does, naming the nets still changing and their drivers, stops updating
//! those on a cycle and goes on: the other nets' updates, those queued
//! later in the slot included, still commit. The updates that zero-delay
//! drivers queue count. An update that a process's write queues starts its
//! net's chain again, as a settle does with no delay, so a loop through a
//! process (an event or `wait` control, `#0`, a nonblocking assignment, a
//! `->>` trigger) runs as it does with no delay, up to 100 times the
//! settle limit of rounds in a slot. Past that every update counts. A
//! change that reaches a stopped net runs its drivers again, so a write
//! that ends the loop takes effect, after a restore from a checkpoint too;
//! past that bound, each net's change does so once in the slot. A chain of
//! zero-delay hops changes each net once and runs to its end.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A fresh directory for the runs of test `name`.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xezim_zd_loop_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp directory");
    dir
}

/// Run `t.sv` in `dir` with `args`; fails if it does not finish within a
/// minute.
fn run_in(dir: &Path, name: &str, args: &[&str]) -> (String, String) {
    let out_path = dir.join(format!("{name}.out"));
    let err_path = dir.join(format!("{name}.err"));
    let mut child = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--simulate", "--no-cache", "-s", "top", "t.sv"])
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::from(std::fs::File::create(&out_path).unwrap()))
        .stderr(Stdio::from(std::fs::File::create(&err_path).unwrap()))
        .spawn()
        .expect("run xezim");
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            let _ = std::fs::remove_dir_all(dir);
            panic!("{name}: the run did not finish");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let out = std::fs::read_to_string(&out_path).unwrap_or_default();
    let err = std::fs::read_to_string(&err_path).unwrap_or_default();
    assert!(status.success(), "{name}: {status}\n{out}\n{err}");
    (out, err)
}

/// Run `src` in the binary; fails if it does not finish within a minute.
fn run(name: &str, src: &str) -> (String, String) {
    let dir = temp_dir(name);
    std::fs::write(dir.join("t.sv"), src).expect("write source");
    let res = run_in(&dir, name, &[]);
    let _ = std::fs::remove_dir_all(&dir);
    res
}

fn t_lines(out: &str) -> Vec<&str> {
    out.lines().filter(|l| l.starts_with('T')).collect()
}

/// The loop warns, naming its nets and the assignments driving them.
fn assert_loop_warned(name: &str, err: &str, nets: &[&str]) {
    assert!(
        err.contains("settle limit hit"),
        "{name}: no settle-limit warning:\n{err}"
    );
    for n in nets {
        assert!(
            err.contains(&format!("         {n} = ")),
            "{name}: the warning does not name `{n}`:\n{err}"
        );
    }
    assert!(err.contains("driven by cont-assign at"), "{name}:\n{err}");
}

#[test]
fn a_zero_delay_oscillator_stops_at_the_settle_limit() {
    let (out, err) = run(
        "osc",
        r#"
`timescale 1ns/1ns
module top;
  logic e = 0; wire a, b;
  assign #(0, 0) a = e ? ~a : 1'b0;
  assign #(0, 0) b = a;
  initial begin
    #1 $display("T %b %b", a, b);
    #1 e = 1;
    #1 $display("T after");
    e = 0;
    #1 $display("T %b %b", a, b);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T 0 0", "T after", "T 0 0"], "{out}");
    assert_loop_warned("osc", &err, &["a", "b"]);
}

#[test]
fn a_ring_of_two_zero_delay_nets_stops_at_the_settle_limit() {
    let (out, err) = run(
        "ring2",
        r#"
`timescale 1ns/1ns
module top;
  logic en = 0; wire a, b;
  assign #(0, 0) a = en & ~b;
  assign #(0, 0) b = a;
  initial begin
    #1 en = 1;
    #1 $display("T%0t after", $time);
    en = 0;
    #1 $display("T%0t a=%b b=%b", $time, a, b);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T2 after", "T3 a=0 b=0"], "{out}");
    assert_loop_warned("ring2", &err, &["a", "b"]);
}

#[test]
fn a_ring_of_zero_delay_gates_stops_at_the_settle_limit() {
    let (out, err) = run(
        "ring_gate",
        r#"
`timescale 1ns/1ns
module top;
  logic en = 0; wire a, b;
  nand #(0, 0) g1 (a, en, b);
  buf #(0, 0) g2 (b, a);
  initial begin
    #1 en = 1;
    #1 $display("T%0t after", $time);
    en = 0;
    #1 $display("T%0t a=%b b=%b", $time, a, b);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T2 after", "T3 a=1 b=1"], "{out}");
    assert_loop_warned("ring_gate", &err, &["a", "b"]);
}

#[test]
fn a_ring_through_a_zero_delay_udp_stops_at_the_settle_limit() {
    let (out, err) = run(
        "ring_udp",
        r#"
`timescale 1ns/1ns
primitive inv (o, i);
  output o; input i;
  table 0 : 1; 1 : 0; endtable
endprimitive
module top;
  logic en = 0; wire a, b, c;
  and #(0, 0) g1 (a, en, c);
  inv #(0, 0) u1 (b, a);
  buf #(0, 0) g2 (c, b);
  initial begin
    #1 en = 1;
    #1 $display("T%0t after", $time);
    en = 0;
    #1 $display("T%0t a=%b b=%b c=%b", $time, a, b, c);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T2 after", "T3 a=0 b=1 c=1"], "{out}");
    assert_loop_warned("ring_udp", &err, &["a", "c"]);
}

/// A flop whose clock is a zero-delay function of its own output: each
/// clock edge it raises flips the clock back.
#[test]
fn a_flop_clocking_itself_through_a_zero_delay_stops_at_the_settle_limit() {
    let (out, err) = run(
        "ckb",
        r#"
`timescale 1ns/1ns
module top;
  logic en = 0, q = 0; wire ck; int n = 0;
  assign #(0, 0) ck = en & ~q;
  always @(posedge ck) begin q = 1; n++; end
  always @(negedge ck) q = 0;
  initial begin
    #1 en = 1;
    #1 $display("T ckb %0d", n > 0);
    en = 0;
    #1 $display("T ckb %b %b", ck, q);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T ckb 1", "T ckb 0 0"], "{out}");
    assert_loop_warned("ckb", &err, &["ck"]);
}

/// 3000 zero-delay hops, more than the settle limit's rounds: each net
/// changes once, so the chain runs to its end without a warning.
#[test]
fn a_long_zero_delay_chain_runs_to_its_end() {
    let (out, err) = run(
        "chain",
        r#"
`timescale 1ns/1ns
module hop(input logic a, output wire y); assign #(0, 0) y = a; endmodule
module top;
  logic s = 0; wire [3000:0] c; assign c[0] = s;
  hop h[2999:0] (.a(c[2999:0]), .y(c[3000:1]));
  initial begin
    #1 s = 1;
    #1 $display("T chain %b %b", c[3000], &c);
    s = 0;
    #1 $display("T chain %b %b", c[3000], |c);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T chain 1 1", "T chain 0 0"], "{out}");
    assert!(!err.contains("settle limit"), "{err}");
}

/// The nets a loop does not drive keep changing after the loop stops at
/// the settle limit: an update queued later in the slot, after the
/// nonblocking assignments commit, and the update it causes.
#[test]
fn a_zero_delay_loop_stops_only_its_own_nets() {
    let (out, err) = run(
        "others",
        r#"
`timescale 1ns/1ns
module top;
  logic e = 0, ck = 0; logic [7:0] d = 1, q = 0; wire a; wire [7:0] y, z, qy, qz;
  assign #(0, 0) a = e ? ~a : 1'b0;
  assign #(0, 0) y = d;
  assign #(0, 0) z = y + 1;
  assign #(0, 0) qy = q;
  assign #(0, 0) qz = qy + 1;
  always @(posedge ck) q <= d;
  initial begin
    #1 $display("T y=%0d z=%0d qy=%0d qz=%0d", y, z, qy, qz);
    d = 9; ck = 1; e = 1;
    #1 $display("T y=%0d z=%0d q=%0d qy=%0d qz=%0d", y, z, q, qy, qz);
    ck = 0;
    #1 e = 0;
    #1 $display("T y=%0d z=%0d q=%0d qy=%0d qz=%0d a=%b", y, z, q, qy, qz, a);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        t_lines(&out),
        [
            "T y=1 z=2 qy=0 qz=1",
            "T y=9 z=10 q=9 qy=9 qz=10",
            "T y=9 z=10 q=9 qy=9 qz=10 a=0"
        ],
        "{out}"
    );
    assert_loop_warned("others", &err, &["a"]);
}

/// A test loop changes zero-delay nets many more times in one slot than
/// the settle limit, waiting with `#0` after each change: the nets follow
/// every change, with no warning.
#[test]
fn a_long_loop_waiting_with_zero_delays_is_followed_to_its_end() {
    let (out, err) = run(
        "waits",
        r#"
`timescale 1ns/1ns
module top;
  logic [15:0] x = 0; wire [15:0] y, w; wire p; int bad = 0;
  assign #(0, 0) y = x;
  assign #(0, 0) w = y + 1;
  assign #(0, 0) p = ^x;
  initial begin
    #1;
    for (int k = 1; k <= 1500; k++) begin
      x = k; #0; #0;
      if (y !== x || w !== x + 16'd1 || p !== ^x) bad++;
    end
    $display("T x=%0d y=%0d w=%0d bad=%0d", x, y, w, bad);
    x = 7;
    #1 $display("T x=%0d y=%0d w=%0d p=%b", x, y, w, p);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        t_lines(&out),
        ["T x=1500 y=1500 w=1501 bad=0", "T x=7 y=7 w=8 p=1"],
        "{out}"
    );
    assert!(!err.contains("settle limit"), "{err}");
}

/// A clock through a zero-delay copy, toggled 2400 times in one slot with
/// `#0` waits: every rising edge runs the flop, and its zero-delay output
/// and the process reading it follow.
#[test]
fn a_clock_toggled_with_zero_delay_waits_clocks_every_edge() {
    let (out, err) = run(
        "clock",
        r#"
`timescale 1ns/1ns
module top;
  logic ck = 0; logic [15:0] n = 0, m = 0; wire g; wire [15:0] y; int c = 0;
  assign #(0, 0) g = ck;
  assign #(0, 0) y = n;
  always @(posedge g) begin n <= n + 1; c++; end
  always @(y) m = y;
  initial begin
    #1;
    for (int k = 0; k < 1200; k++) begin ck = 1; #0; #0; ck = 0; #0; #0; end
    $display("T n=%0d c=%0d", n, c);
    #1 $display("T n=%0d y=%0d m=%0d g=%b", n, y, m, g);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        t_lines(&out),
        ["T n=0 c=1200", "T n=1 y=1 m=1 g=0"],
        "{out}"
    );
    assert!(!err.contains("settle limit"), "{err}");
}

/// A relay of nonblocking assignments through a zero-delay net, longer
/// than the settle limit, runs to its end in its slot as it does with no
/// delay.
#[test]
fn a_nonblocking_relay_through_a_zero_delay_runs_to_its_end() {
    let (out, err) = run(
        "relay",
        r#"
`timescale 1ns/1ns
module top;
  logic [15:0] q = 0; wire [15:0] y; int c = 0;
  assign #(0, 0) y = q;
  always @(y) if (y != 0 && y < 3000) begin c++; q <= y + 1; end
  initial begin
    #1 q = 1;
    #1 $display("T c=%0d q=%0d y=%0d", c, q, y);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T c=2999 q=3000 y=3000"], "{out}");
    assert!(!err.contains("settle limit"), "{err}");
}

/// Test loops that wait on zero-delay nets with event and `wait` controls,
/// one through two hops, and a relay of `->>` triggers, each longer than
/// the settle limit, follow every change, with no warning. A zero-delay
/// net's first value comes at time 0 after the processes wait on it, so it
/// is an event (`y3` from x to 0); the relay leaves that one out.
#[test]
fn a_long_loop_waiting_on_zero_delay_nets_is_followed_to_its_end() {
    let (out, err) = run(
        "events",
        r#"
`timescale 1ns/1ns
module top;
  logic [15:0] x1 = 0, x2 = 0, x3 = 0; wire [15:0] y1, y2, w2, y3; int bad = 0, c = 0;
  event ev;
  assign #(0, 0) y1 = x1;
  assign #(0, 0) y2 = x2;
  assign #(0, 0) w2 = y2 + 1;
  assign #(0, 0) y3 = x3;
  initial forever begin
    @(y3);
    if (y3 != 0 && y3 < 3000) begin c++; ->> ev; @(ev); x3 = y3 + 1; end
  end
  initial begin
    #1;
    for (int k = 1; k <= 1500; k++) begin x1 = k; @(y1); if (y1 !== x1) bad++; end
    for (int k = 1; k <= 1500; k++) begin x2 = k; wait (w2 == k + 1); end
    $display("T y1=%0d y2=%0d w2=%0d bad=%0d", y1, y2, w2, bad);
  end
  initial begin
    #1 x3 = 1;
    #1 $display("T c=%0d y3=%0d", c, y3);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        t_lines(&out),
        ["T y1=1500 y2=1500 w2=1501 bad=0", "T c=2999 y3=3000"],
        "{out}"
    );
    assert!(!err.contains("settle limit"), "{err}");
}

/// An oscillator wakes a process whose write another zero-delay net
/// copies: the oscillator still stops at the settle limit, and the copy
/// follows the process.
#[test]
fn an_oscillator_stops_beside_the_process_it_wakes() {
    let (out, err) = run(
        "woken",
        r#"
`timescale 1ns/1ns
module top;
  logic e = 0; wire a; int cnt = 0; wire [31:0] cc;
  assign #(0, 0) a = e ? ~a : 1'b0;
  assign #(0, 0) cc = cnt;
  always @(a) cnt++;
  initial begin
    #1 e = 1;
    #1 e = 0;
    #1 $display("T %0d %0d a=%b", cnt > 0, cc == cnt, a);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T 1 1 a=0"], "{out}");
    assert_loop_warned("woken", &err, &["a"]);
}

/// Processes that the oscillator wakes write a net the oscillator reads:
/// after a `#0`, by a nonblocking assignment, or after an event control.
/// Each write starts the oscillator again, until the slot's late rounds
/// pass 100 times the settle limit: the writes then start it once more at
/// most, and the run goes on.
#[test]
fn an_oscillator_a_process_starts_again_stays_stopped() {
    let event = "initial forever begin @(a); #0; t = ~t; k++; end";
    for (name, process) in [
        ("again_delay", "always @(a) #0 begin t = ~t; k++; end"),
        ("again_nba", "always @(a) begin t <= ~t; k++; end"),
        ("again_event", event),
    ] {
        let src = format!(
            r#"
`timescale 1ns/1ns
module top;
  bit e = 0, t = 0, z = 0; wire a; int k = 0;
  assign #(0, 0) a = e ? ~a ^ (t & z) : 1'b0;
  {process}
  initial begin
    #2 e = 1;
    #1 e = 0;
    #1 $display("T %0d a=%b", k > 0, a);
    $finish;
  end
endmodule
"#
        );
        let (out, err) = run(name, &src);
        assert_eq!(t_lines(&out), ["T 1 a=0"], "{name}: {out}");
        assert_loop_warned(name, &err, &["a"]);
    }
}

/// A write that ends the oscillation in the slot that stopped it, after a
/// process the oscillator wakes has started it again, takes effect, by a
/// blocking or a nonblocking assignment, and a zero-delay copy of the
/// oscillator follows it. So does a ring of two stopped nets and a copy of
/// the ring.
#[test]
fn a_write_that_ends_a_stopped_oscillation_takes_effect() {
    let one = |end: &str| {
        format!(
            r#"
`timescale 1ns/1ns
module top;
  bit c = 0, e = 0, t = 0, z = 0; wire a, b; int k = 0;
  assign #(0, 0) a = e ? ~a ^ (t & z) : c;
  assign #(0, 0) b = a;
  always @(a) #0 begin t = ~t; k++; end
  initial begin
    #2 e = 1;
    repeat (20) #0;
    {end}
    repeat (20) #0;
    $display("T %0d a=%b b=%b", k > 0, a, b);
    #1 $display("T a=%b b=%b", a, b);
    $finish;
  end
endmodule
"#
        )
    };
    let ring = |process: &str, end: &str| {
        format!(
            r#"
`timescale 1ns/1ns
module top;
  bit c = 0, e = 0, t = 0, z = 0; wire a, b, d;
  assign #(0, 0) a = e ? ~b ^ (t & z) : c;
  assign #(0, 0) b = a;
  assign #(0, 0) d = b;
  {process}
  initial begin
    #2 e = 1;
    repeat (20) #0;
    {end}
    repeat (20) #0;
    $display("T a=%b b=%b d=%b", a, b, d);
    #1 $display("T a=%b b=%b d=%b", a, b, d);
    $finish;
  end
endmodule
"#
        )
    };
    let again = "always @(b) #0 t = ~t;";
    // A nonblocking write commits after the `#0` waits: the slot's display
    // comes once it has.
    let (zero, zero_nba) = ("e = 0;", "e <= 0; @(e);");
    let (high, high_nba) = ("c = 1; e = 0;", "c <= 1; e <= 0; @(e);");
    let low = ["T 1 a=0 b=0", "T a=0 b=0"];
    let one_high = ["T 1 a=1 b=1", "T a=1 b=1"];
    let ring_high = ["T a=1 b=1 d=1"; 2];
    for (name, src, want) in [
        ("end_zero", one(zero), low),
        ("end_zero_nba", one(zero_nba), low),
        ("end_one", one(high), one_high),
        ("end_one_nba", one(high_nba), one_high),
        ("end_ring", ring("", high), ring_high),
        ("end_ring_nba", ring("", high_nba), ring_high),
        ("end_ring_again", ring(again, high), ring_high),
        ("end_ring_again_nba", ring(again, high_nba), ring_high),
    ] {
        let (out, err) = run(name, &src);
        assert_eq!(t_lines(&out), want, "{name}: {out}");
        assert!(err.contains("settle limit"), "{name}: no warning:\n{err}");
    }
}

/// A write that ends a stopped ring of two zero-delay nets but leaves the
/// ring's first net as it is: the second net and a copy of the ring follow
/// it, by a blocking or a nonblocking assignment, in the slot and after it.
#[test]
fn a_write_that_leaves_a_stopped_rings_first_net_as_it_is_ends_the_ring() {
    for (name, end) in [("ring_low", "e = 0;"), ("ring_low_nba", "e <= 0; @(e);")] {
        let src = format!(
            r#"
`timescale 1ns/1ns
module top;
  bit e = 0; wire a, b, d;
  assign #(0, 0) a = e & ~b;
  assign #(0, 0) b = a;
  assign #(0, 0) d = b;
  initial begin
    #1 e = 1;
    repeat (4) #0;
    {end}
    repeat (20) #0;
    $display("T a=%b b=%b d=%b", a, b, d);
    #1 $display("T a=%b b=%b d=%b", a, b, d);
    $finish;
  end
endmodule
"#
        );
        let (out, err) = run(name, &src);
        assert_eq!(t_lines(&out), ["T a=0 b=0 d=0"; 2], "{name}: {out}");
        assert_loop_warned(name, &err, &["a", "b"]);
    }
}

/// A serial loader clocks 256 bytes through a zero-delay net in one slot,
/// and a loop then toggles another zero-delay net 6000 times waiting on
/// it: both run to their ends in the slot, though the nets' values repeat.
#[test]
fn long_loops_through_toggled_zero_delay_nets_run_to_their_ends() {
    let (out, err) = run(
        "loader",
        r#"
`timescale 1ns/1ns
module top;
  bit s = 0, sd = 0, c = 0; wire sc, d; logic [7:0] mem [0:255]; logic [7:0] sh;
  int bits = 0, n = 0;
  assign #(0, 0) sc = s;
  assign #(0, 0) d = c;
  always @(posedge sc) begin sh = {sh[6:0], sd}; bits++; end
  task send(input logic [7:0] v);
    for (int k = 7; k >= 0; k--) begin sd = v[k]; s = 1; @(posedge sc); s = 0; @(negedge sc); end
  endtask
  initial begin
    #1;
    for (int j = 0; j < 256; j++) begin send(8'(j * 37)); mem[j] = sh; end
    for (int i = 0; i < 6000; i++) begin c = ~c; @(d); n++; end
  end
  initial begin
    #2 $display("T bits=%0d mem=%h %h n=%0d d=%b", bits, mem[1], mem[255], n, d);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(t_lines(&out), ["T bits=2048 mem=25 db n=6000 d=0"], "{out}");
    assert!(!err.contains("settle limit"), "{err}");
}

/// An oscillator that the process it wakes starts again runs only its own
/// driver again: an `always_comb` and an `always_latch` reading the
/// oscillator's inputs run when those change, and only then.
#[test]
fn an_oscillator_started_again_runs_only_its_own_driver() {
    let (out, err) = run(
        "comb_runs",
        r#"
`timescale 1ns/1ns
module top;
  bit e = 0, t = 0, z = 0; wire a; int k = 0, nc = 0, nl = 0; logic y, yl;
  assign #(0, 0) a = e ? ~a ^ (t & z) : 1'b0;
  always @(a) #0 begin t = ~t; k++; end
  function automatic void hit(); nc++; endfunction
  always_comb begin y = e; hit(); end
  always_latch if (e) begin yl = z; nl++; end
  initial begin
    #1 e = 1;
    #1 $display("T comb=%0d latch=%0d k=%0d", nc, nl, k > 0);
    e = 0;
    #1 $display("T comb=%0d latch=%0d a=%b", nc, nl, a);
    $finish;
  end
endmodule
"#,
    );
    assert_eq!(
        t_lines(&out),
        ["T comb=2 latch=1 k=1", "T comb=3 latch=1 a=0"],
        "{out}"
    );
    assert_loop_warned("comb_runs", &err, &["a"]);
}

/// A run restored from a checkpoint saved while a ring of zero-delay nets
/// is stopped apart from its drivers ends the ring as the run straight
/// through does, once a write reaches it.
#[test]
fn a_restored_run_ends_a_ring_stopped_before_its_checkpoint() {
    let dir = temp_dir("restore");
    std::fs::write(
        dir.join("t.sv"),
        r#"
`timescale 1ns/1ns
module top;
  bit e = 0; wire a, b, d;
  assign #(0, 0) a = e & ~b;
  assign #(0, 0) b = a;
  assign #(0, 0) d = b;
  initial begin
    #3 e = 1;
    #4 e = 0;
    #1 $display("T8 a=%b b=%b d=%b", a, b, d);
    #5 $display("T13 a=%b b=%b d=%b", a, b, d);
    $finish;
  end
endmodule
"#,
    )
    .expect("write source");
    let want = ["T8 a=0 b=0 d=0", "T13 a=0 b=0 d=0"];
    for at in ["4ns", "6ns"] {
        let (out, err) = run_in(&dir, "save", &["--save-at", &format!("{at},ck")]);
        assert_eq!(t_lines(&out), want, "{at}: {out}");
        assert_loop_warned("save", &err, &["a", "b"]);
        let (out, _) = run_in(&dir, "restore", &["--restore", "ck"]);
        assert_eq!(t_lines(&out), want, "restored at {at}: {out}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A write that ends the oscillation after the slot's late rounds have
/// passed 100 times the settle limit takes effect at once, though the
/// loop's own writes no longer start it again. With no such write the loop
/// stays stopped in the slots after, until a change reaches it.
#[test]
fn a_write_after_the_slots_rounds_saturate_takes_effect() {
    for end in ["c = 0; e = 0;", "c = 1; e = 0;", ""] {
        let name = format!("late_end_{}", end.len());
        let dir = temp_dir(&name);
        std::fs::write(
            dir.join("t.sv"),
            format!(
                r#"
`timescale 1ns/1ns
module top;
  bit c = 0, e = 0, t = 0, z = 0; wire a, b; int n = 0;
  assign #(0, 0) a = e ? ~a ^ (t & z) : c;
  assign #(0, 0) b = a;
  always @(a) #0 t = ~t;
  always @(a) if ($time > 1) n++;
  initial #2 z = 0;
  initial begin
    #1 e = 1;
    for (int i = 0; i < 4000; i++) begin t = ~t; #0; end
    {end}
    repeat (20) #0;
    $display("T a=%b b=%b", a, b);
    #2 $display("T a=%b b=%b n=%0d", a, b, n);
    $finish;
  end
endmodule
"#
            ),
        )
        .expect("write source");
        let (out, err) = run_in(&dir, &name, &["--settle-limit", "20"]);
        let _ = std::fs::remove_dir_all(&dir);
        let ends: &[char] = match end {
            "c = 0; e = 0;" => &['0'],
            "c = 1; e = 0;" => &['1'],
            _ => &['0', '1'],
        };
        let wants: Vec<Vec<String>> = ends
            .iter()
            .map(|v| vec![format!("T a={v} b={v}"), format!("T a={v} b={v} n=0")])
            .collect();
        let lines: Vec<String> = t_lines(&out).into_iter().map(String::from).collect();
        assert!(wants.contains(&lines), "{name}: {out}");
        assert_loop_warned(&name, &err, &["a"]);
    }
}
