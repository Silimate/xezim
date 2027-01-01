//! §4.5, §9.4.2: a process that waits in a `foreach` over several dimensions
//! runs the scheduler on its own stack. The processes that the same event woke
//! and the regions of that time slot keep their places all the same.
use xezim::simulate;

/// The `T|` lines, sorted: §4.7 leaves the order of processes open.
fn run(src: &str) -> Vec<String> {
    let sim = simulate(src, 100).expect("simulate");
    let mut out: Vec<String> = sim
        .output
        .iter()
        .map(|o| o.message.trim_end().to_string())
        .filter(|l| l.starts_with("T|"))
        .collect();
    out.sort();
    out
}

/// §4.4.2.2, §9.4.2: the loop does not hold up the others that the same event
/// woke, whether they began to wait before or after it.
#[test]
fn the_others_resume_in_their_time_slot() {
    let got = run(r#"
module tb;
  bit go;
  int m[2][2];
  initial begin @(posedge go); #1 $display("T| first %0t", $time); end
  initial begin @(posedge go); foreach (m[i, j]) #2; $display("T| loop %0t", $time); end
  initial begin @(posedge go); $display("T| now %0t", $time); end
  initial begin @(posedge go); #1 $display("T| last %0t", $time); end
  initial begin #10 go = 1; #30 $finish; end
endmodule
"#);
    assert_eq!(
        got,
        ["T| first 11", "T| last 11", "T| loop 18", "T| now 10"]
    );
}

/// §4.5: the others read `q` before the non-blocking update of that edge.
#[test]
fn the_others_come_before_the_updates() {
    let got = run(r#"
module tb;
  bit clk;
  int q, m[2][2];
  always @(posedge clk) q <= q + 1;
  initial begin @(posedge clk); $display("T| first %0d at %0t", q, $time); end
  initial begin @(posedge clk); foreach (m[i, j]) #1; $display("T| loop %0d at %0t", q, $time); end
  initial begin @(posedge clk); $display("T| last %0d at %0t", q, $time); end
  initial begin #5 clk = 1; #20 $finish; end
endmodule
"#);
    assert_eq!(got, ["T| first 0 at 5", "T| last 0 at 5", "T| loop 1 at 9"]);
}

/// §4.5: an edge that one of these processes makes with a blocking write is
/// seen before its non-blocking update, on the written signal, on nets one and
/// two steps behind it and on a named event (§15.5.2), and by a process that
/// goes on after a `#0` or a `wait` (§9.7.4). `W` stands before the loop, after
/// it, and in the loop's own process.
#[test]
fn an_edge_comes_before_the_updates() {
    for (before, own, after) in [("W", "", ""), ("", "W", ""), ("", "", "W")] {
        let src = r#"
module tb;
  bit clk, c0, d;
  int m[2][2];
  bit q0, q1, q2, q3, q4, q5;
  event ev;
  wire c1, c2;
  assign c1 = c0;
  assign c2 = c1 & clk;
  always @(posedge c0) q0 <= d;
  always @(posedge c1) q1 <= d;
  always @(posedge c2) q2 <= d;
  always @(ev) q3 <= d;
  initial begin @(posedge c0); #0 q4 = d; end
  initial begin wait (c0); q5 = d; end
  initial begin @(posedge clk); BEFORE end
  initial begin @(posedge clk); OWN foreach (m[i, j]) #1; end
  initial begin @(posedge clk); AFTER end
  initial begin #5 clk = 1; #20 $display("T| %b %b", {q0, q1, q2, q3, q4, q5}, d); $finish; end
endmodule
"#
        .replace("BEFORE", before)
        .replace("OWN", own)
        .replace("AFTER", after)
        .replace("W", "c0 = 1; -> ev; d <= 1;");
        assert_eq!(run(&src), ["T| 000000 1"], "{before}|{own}|{after}");
    }
}

/// §4.4.2.2, §4.4.2.3, §4.5: the same when a delay or a `#0` brought the
/// processes together, in the Active region or after an edge.
#[test]
fn a_delay_or_a_zero_delay_keeps_the_time_slot_too() {
    for wait in ["#5;", "#5 #0;", "@(posedge clk); #0;"] {
        let src = r#"
module tb;
  bit clk, c0;
  int q, p, m[2][2];
  always @(posedge c0) p <= q;
  initial begin WAIT q <= 1; end
  initial begin WAIT $display("T| first %0d %0t", q, $time); end
  initial begin WAIT c0 = 1; foreach (m[i, j]) #1; $display("T| loop %0d %0t", q, $time); end
  initial begin WAIT $display("T| last %0d %0t", q, $time); end
  initial begin #3 clk = 1; #17 $display("T| p %0d", p); $finish; end
endmodule
"#
        .replace("WAIT", wait);
        let t = if wait.starts_with('@') { 3 } else { 5 };
        let want = [
            format!("T| first 0 {t}"),
            format!("T| last 0 {t}"),
            format!("T| loop 1 {}", t + 4),
            "T| p 0".to_string(),
        ];
        assert_eq!(run(&src), want, "{wait}");
    }
}

/// §4.5, §9.7.4: a process that a `wait` frees makes an edge, then a
/// non-blocking update; the edge comes first, whether an edge or a loop that
/// has ended made the condition true.
#[test]
fn a_freed_process_makes_its_edge_before_its_update() {
    for free in ["", "foreach (m[i, j]) #1;", "repeat (4) #1;"] {
        let src = r#"
module tb;
  bit clk, x, c0, d, q;
  int m[2][2];
  always @(posedge c0) q <= d;
  initial begin wait (x); c0 = 1; d <= 1; end
  initial begin @(posedge clk); FREE x = 1; end
  initial begin #5 clk = 1; #20 $display("T| %b %b", q, d); $finish; end
endmodule
"#
        .replace("FREE", free);
        assert_eq!(run(&src), ["T| 0 1"], "{free}");
    }
}

/// §4.4.2.3, §9.4.2: a `#0` lets the Active region end, so both edges of a
/// pulse over a `#0` are seen, on the signal and on a net behind it, whether an
/// edge, a `#0` or a `wait` let the process go on.
#[test]
fn a_pulse_over_a_zero_delay_is_seen() {
    let free = "initial begin @(posedge clk); x = 1; end";
    for (start, other) in [
        ("@(posedge clk);", ""),
        ("@(posedge clk); #0;", ""),
        ("wait (x);", free),
        ("wait (x); #0;", free),
        ("wait (x); d <= 1;", free),
        (
            "wait (x);",
            "initial begin @(posedge clk); foreach (m[i, j]) #1; x = 1; end",
        ),
        (
            "wait (x);",
            "initial begin @(posedge clk); x = 1; foreach (m[i, j]) #1; end",
        ),
    ] {
        let src = r#"
module tb;
  bit clk, x, c, d;
  int r, f, w, m[2][2];
  wire n;
  assign n = c;
  always @(posedge c) r++;
  always @(negedge c) f++;
  always @(posedge n) w++;
  initial begin START c = 1; #0; c = 0; end
  OTHER
  initial begin #5 clk = 1; #20 $display("T| %0d %0d %0d", r, f, w); $finish; end
endmodule
"#
        .replace("START", start)
        .replace("OTHER", other);
        assert_eq!(run(&src), ["T| 1 1 1"], "{start} {other}");
    }
}

/// §4.5, §10.3.3: the edge of a net with a delay, and the edge that a process
/// makes which such a net frees from a `wait` (§9.7.4), come before the
/// non-blocking updates of that time, while a loop waits as well.
#[test]
fn a_delayed_net_makes_its_edge_before_the_updates() {
    for body in [
        "initial begin wait (x); c0 = 1; d <= 1; end always @(posedge c0) q <= d;",
        "initial begin wait (x); #0; c0 = 1; d <= 1; end always @(posedge c0) q <= d;",
        "initial begin wait (x); c0 = 1; d <= 1; end always @(posedge n) q <= d;",
        "initial d <= #8 1; always @(posedge x) q <= d;",
        "initial d <= #8 1; initial begin @(posedge x); #0; q = d; end",
        "initial d <= #8 1; initial begin wait (x); q = d; end",
    ] {
        for other in ["foreach (m[i, j]) #10;", "repeat (4) #10;"] {
            let src = r#"
module tb;
  bit a, c0, d, q;
  int m[2][2];
  wire x, n;
  assign #5 x = a;
  assign n = c0;
  BODY
  initial OTHER
  initial begin #3 a = 1; #45 $display("T| %b %b", q, d); $finish; end
endmodule
"#
            .replace("BODY", body)
            .replace("OTHER", other);
            assert_eq!(run(&src), ["T| 0 1"], "{body} {other}");
        }
    }
}
