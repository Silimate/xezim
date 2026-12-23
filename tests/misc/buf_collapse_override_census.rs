//! §10.6.2, §23.3.3.2: a `force` of an input port names the port's net. A
//! variable connected to the port keeps its own value, and so does every
//! other reader of the variable. The buffer pass folds the port's copy of
//! the variable (`assign i.u.d = i.s`) into the variable unless a force or
//! release names the port. Its census of those names left out the `initial`
//! blocks of instances below the top, program blocks, and the action blocks
//! of assertions and `wait_order`: a force from any of them reached the
//! variable too (aionhw/xezim#2485).

use std::process::Command;

fn run(src: &str, tops: &[&str]) -> String {
    // Unique per call: these tests run as parallel threads of ONE process.
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_buf_collapse_census_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tb.sv");
    std::fs::write(&path, src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    cmd.arg("--simulate").env("XEZIM_DEBUG", "1");
    for t in tops {
        cmd.args(["-s", t]);
    }
    let out = cmd
        .args([path.to_str().unwrap(), "--no-cache"])
        .output()
        .expect("run xezim");
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&dir);
    text
}

fn lines(text: &str) -> String {
    let v: Vec<&str> = text.lines().filter(|l| l.starts_with("T|")).collect();
    v.join(" ")
}

fn check(src: &str, tops: &[&str], want: &str) {
    let text = run(src, tops);
    assert_eq!(lines(&text), want, "{text}");
}

/// The force in an `initial` block of the instance (the issue's shape).
#[test]
fn port_force_initial() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 force u.d[3:2] = 2'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in an `always` block.
#[test]
fn port_force_always() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 go = 1;
  always @(posedge go) force u.d[3:2] = 2'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a task of the module.
#[test]
fn port_force_task() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  task tk(); force u.d[3:2] = 2'h0; endtask
  initial #1 tk();
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a task of another instance, called by a hierarchical name.
#[test]
fn port_force_task_of_another_instance() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 top.h.tk();
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module helper; task tk(); force top.i.u.d[3:2] = 2'h0; endtask endmodule
module top; t i(); helper h(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a class method.
#[test]
fn port_force_class_method() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  class C; task f(); force top.i.u.d[3:2] = 2'h0; endtask endclass
  C c;
  initial begin c = new; #1 c.f(); end
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a program's `initial` block.
#[test]
fn port_force_program() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  p pp();
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
program p; initial begin #1 force top.i.u.d[3:2] = 2'h0; #5; end endprogram
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in an assertion's action block, in an `initial` block.
#[test]
fn port_force_assertion_action_in_initial() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 assert (1) force u.d[3:2] = 2'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in an assertion's action block, in an `always` block.
#[test]
fn port_force_assertion_action_in_always() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 go = 1;
  always @(posedge go) assert (1) force u.d[3:2] = 2'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a generate loop's `initial` block.
#[test]
fn port_force_generate_loop() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  for (genvar g = 0; g < 1; g++) begin : gl
    initial #1 force u.d[3:2] = 2'h0;
  end
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force in a `fork`.
#[test]
fn port_force_fork() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 fork force u.d[3:2] = 2'h0; join
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// A procedural `assign` of the variable: the unforced port follows it.
#[test]
fn port_force_procedural_assign_of_the_variable() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 assign s = 8'h3d;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 3d 3d 3d",
    );
}

/// The force in a `wait_order` action block of the top.
#[test]
fn port_force_wait_order_action() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);

  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); event e1, e2;
  initial begin #1 ->e1; #1 ->e2; end
  initial wait_order(e1, e2) force i.u.d[3:2] = 2'h0;
endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force names the port downward, from the top.
#[test]
fn port_force_from_the_top() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);

  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); initial #1 force i.u.d[3:2] = 2'h0; endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force names the port from the root (`top.i.u.d`).
#[test]
fn port_force_absolute_name() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 force top.i.u.d[3:2] = 2'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The force names the port from another top.
#[test]
fn port_force_from_another_top() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);

  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
module top2; initial #1 force top.i.u.d[3:2] = 2'h0; endmodule
"#,
        &["top", "top2"],
        "T|1 7f 73 73",
    );
}

/// The port is a part of a concatenation the force targets.
#[test]
fn port_force_concatenation_part() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 force {u.d[3:2], o} = 4'h0;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 73 73",
    );
}

/// The whole port is forced.
#[test]
fn port_force_whole_port() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial #1 force u.d = 8'h33;
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 33 33",
    );
}

/// The whole port is forced and released: it follows the variable again.
#[test]
fn port_force_whole_port_released() {
    check(
        r#"typedef struct packed { logic [3:0] x; logic [3:0] y; } s_t;
module ls(input s_t d, output [7:0] q); assign q = d; endmodule
module t; s_t s = 8'h7f; wire [7:0] q; logic [1:0] o; logic go = 0; ls u(s, q);
  initial begin #1 force u.d = 8'h33; #1 release u.d; end
  initial #3 $display("T|1 %h %h %h", s, u.d, q);
endmodule
module top; t i(); endmodule
"#,
        &["top"],
        "T|1 7f 7f 7f",
    );
}

/// The issue's design: the forced port reads 33, the variable keeps dc.
#[test]
fn issue_whole_force() {
    check(
        r#"module lf(input logic [7:0] d); endmodule
module t0; logic [7:0] s = 8'hdc; lf u(s);
  initial begin #1 force u.d = 8'h33; #1 $display("T|1 %h %h", s, u.d); end
endmodule
module top; t0 i(); endmodule
"#,
        &["top"],
        "T|1 dc 33",
    );
}

/// The buffer pass still folds a port that no override names: of the two
/// port copies below that it can fold, `assign i.u1.d = i.s1` stays (a
/// force names `u1.d`) and `assign i.q = i.u2.q`, the output's, goes.
#[test]
fn an_unforced_port_still_collapses() {
    let text = run(
        r#"module lf(input logic [7:0] d); endmodule
module lg(input logic [7:0] e, output [7:0] q); assign q = ~e; endmodule
module t; logic [7:0] s1 = 8'h11, s2 = 8'h22; wire [7:0] q; lf u1(s1); lg u2(s2, q);
  initial begin #1 force u1.d = 8'h33; #1 $display("T|1 %h %h %h %h", s1, u1.d, s2, q); end
endmodule
module top; t i(); endmodule
"#,
        &["top"],
    );
    assert_eq!(lines(&text), "T|1 11 33 22 dd", "{text}");
    assert!(
        text.contains("[BUF-COLLAPSE] 1 identity buffer nets collapsed"),
        "{text}"
    );
}
