//! §4.4.2.2, §10.3.3: zero-delay loops end at the settle limit. A loop of
//! zero-delay assignments, or of zero-delay gates or primitives, changes
//! its nets in every late round of the time slot. Once the rounds that
//! change a net again reach the settle limit, the run warns as a settle
//! does, naming the nets still changing and their drivers, stops updating
//! those nets in that slot and goes on: the other nets' updates, those
//! queued later in the slot included, still commit. The count covers the
//! rounds with no `#0` continuation resumed and no nonblocking assignment
//! committed between them, so a loop through those runs as it does with
//! no delay. A chain of zero-delay hops changes each net once and runs to
//! its end.
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Run `src` in the binary; fails if it does not finish within a minute.
fn run(name: &str, src: &str) -> (String, String) {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("xezim_zd_loop_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp directory");
    let sv = dir.join("t.sv");
    std::fs::write(&sv, src).expect("write source");
    let out_path = dir.join("out");
    let err_path = dir.join("err");
    let mut child = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--simulate", "--no-cache", "-s", "top"])
        .arg(&sv)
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
            let _ = std::fs::remove_dir_all(&dir);
            panic!("{name}: the run did not finish");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let out = std::fs::read_to_string(&out_path).unwrap_or_default();
    let err = std::fs::read_to_string(&err_path).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(status.success(), "{name}: {status}\n{out}\n{err}");
    (out, err)
}

fn t_lines(out: &str) -> Vec<&str> {
    out.lines().filter(|l| l.starts_with('T')).collect()
}

/// The loop warns once, naming its nets and the assignments driving them.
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
