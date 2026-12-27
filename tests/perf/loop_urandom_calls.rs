//! §18.13.1, §18.13.2, §18.14.1: a process loop whose assignment takes the
//! whole of a `$urandom` or `$urandom_range` call with plain arguments as
//! its right side compiles: the call runs in the interpreter, in the same
//! process, so it draws the numbers the interpreted loop drew, from the same
//! generator. One and two arguments, bounds given high to low, names,
//! expressions and the loop's own variable as arguments, an x argument, a
//! nonblocking store, `process::get_randstate`, `set_randstate` and
//! `srandom`, a class object's own generator and a second process all keep
//! their numbers. A seed argument, and a call that is an operand, a branch
//! of a conditional, an index, a case selector or a condition keep the loop
//! on the interpreter, whose order of draws a compiled operand need not
//! keep. So does an argument with a hierarchical name, which can reach a
//! block variable the loop holds in a register (§6.21, §23.6).
//!
//! Every expected line holds in every mode and was the same before these
//! loops compiled.
use std::path::PathBuf;
use std::process::Command;

const CALLS: &str = r#"
`timescale 1ns/1ps
class gen;
  int v[8];
  function void fill();
    for (int i = 0; i < 8; i++) v[i] = $urandom_range(99, 10);
  endfunction
endclass
module top;
  int unsigned a [0:15];
  int unsigned b [0:15];
  logic [7:0] nb [0:7];
  int unsigned m [0:15];
  int unsigned acc = 0, tern = 0, sel = 0;
  logic [7:0] lo = 5, hi = 9, xv = 'x;
  int k3 = 3;
  logic clk = 0;
  logic [3:0] r [0:3];
  string st;
  function automatic int unsigned fold(input int n);
    int unsigned h = 0;
    for (int i = 0; i < n; i++) h = h * 31 + a[i];
    return h;
  endfunction
  initial begin
    process p;
    gen g;
    for (int i = 0; i < 16; i++) a[i] = $urandom_range(30, 10);
    $display("T two %0d", fold(16));
    for (int i = 0; i < 16; i++) a[i] = $urandom_range(12);
    $display("T one %0d", fold(16));
    for (int i = 0; i < 16; i++) a[i] = $urandom_range(3, 40);
    $display("T swapped %0d", fold(16));
    for (int i = 0; i < 16; i++) a[i] = $urandom;
    $display("T none %0d", fold(16));
    for (int i = 0; i < 16; i++) a[i] = $urandom();
    $display("T empty %0d", fold(16));
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(hi, lo);
    $display("T names %0d", fold(8));
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(hi + k3, lo - 1);
    $display("T exprs %0d", fold(8));
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(i, 0);
    $display("T local %0d", fold(8));
    for (int i = 0; i < 4; i++) a[i] = $urandom_range(xv, 2);
    $display("T xarg %0d", fold(4));
    for (int i = 0; i < 4; i++) a[i] = $urandom(i + 11);
    $display("T seed %0d", fold(4));
    for (int i = 0; i < 8; i++) nb[i] <= $urandom_range(200);
    #1 $display("T nba %0d %0d %0d", nb[0], nb[3], nb[7]);
    for (int i = 0; i < 8; i++) acc = acc * 7 + $urandom_range(12);
    for (int i = 0; i < 8; i++) tern = tern * 3 + ((i & 1) ? $urandom_range(9) : 0);
    for (int i = 0; i < 8; i++) m[$urandom_range(15)] = i;
    for (int i = 0; i < 8; i++)
      case ($urandom_range(2))
        0: sel = sel * 3;
        1: sel = sel * 3 + 1;
        default: sel = sel * 3 + 2;
      endcase
    for (int i = 0; i < 8; i++) if ($urandom_range(1) && $urandom_range(1)) acc++;
    $display("T operand %0d tern %0d m %0d %0d sel %0d", acc, tern, m[3], m[9], sel);
    p = process::self();
    st = p.get_randstate();
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(1000);
    $display("T r1 %0d", fold(8));
    p.set_randstate(st);
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(1000);
    $display("T r2 %0d", fold(8));
    p.srandom(77);
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(1000);
    $display("T s77 %0d", fold(8));
    g = new;
    g.srandom(5);
    g.fill();
    for (int i = 0; i < 8; i++) a[i] = $urandom_range(1000);
    $display("T cls %0d %0d %0d", g.v[0], g.v[7], fold(8));
    repeat (3) @(posedge clk);
    #1 $display("T always %0d %0d %0d %0d", r[0], r[1], r[2], r[3]);
    $finish;
  end
  initial begin
    int unsigned h;
    h = 0;
    #2;
    for (int i = 0; i < 16; i++) b[i] = $urandom_range(7, 1);
    for (int i = 0; i < 16; i++) h = h * 3 + b[i];
    $display("T second %0d", h);
  end
  initial forever #5 clk = ~clk;
  always @(posedge clk)
    for (int i = 0; i < 4; i++) r[i] <= $urandom_range(15);
endmodule
"#;

const CALLS_EXPECTED: [&str; 18] = [
    "T two 2639059834",
    "T one 2080927329",
    "T swapped 3244849276",
    "T none 2491603953",
    "T empty 2840357380",
    "T names 4006996319",
    "T exprs 1425475357",
    "T local 28718715",
    "T xarg 33",
    "T seed 1636517634",
    "T nba 89 110 23",
    "T operand 1591230 tern 1489 m 0 0 sel 2854",
    "T r1 3065294304",
    "T r2 3065294304",
    "T s77 3113974188",
    "T cls 69 34 3604130027",
    "T second 135728511",
    "T always 14 5 15 3",
];

/// `$urandom_range` given the loop's block variable by its one-part name
/// and by a hierarchical name, in an instance and in the top module: equal
/// bounds draw that value.
const PATHS: &str = r#"
`timescale 1ns/1ps
module m;
  int a [0:3];
  initial begin : b
    int s;
    s = 0;
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(b.s, b.s); end
    $display("T %m path %0d %0d %0d %0d", a[0], a[1], a[2], a[3]);
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(s, s); end
    $display("T %m name %0d %0d %0d %0d", a[0], a[1], a[2], a[3]);
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(b.s + 1, s + 1); end
    $display("T %m mixed %0d %0d", a[0], a[3]);
  end
endmodule
module top;
  m u1 ();
  m u2 ();
  int a [0:3];
  initial begin : tb
    int s;
    s = 0;
    #1;
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(tb.s, tb.s); end
    $display("T top block %0d %0d", a[0], a[3]);
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(top.tb.s, tb.s); end
    $display("T top rooted %0d %0d", a[0], a[3]);
    for (int k = 0; k < 4; k++) begin s = s + 10; a[k] = $urandom_range(s, s); end
    $display("T top name %0d %0d", a[0], a[3]);
  end
endmodule
"#;

const PATHS_EXPECTED: [&str; 9] = [
    "T top.u1.b path 10 20 30 40",
    "T top.u1.b name 50 60 70 80",
    "T top.u1.b mixed 91 121",
    "T top.u2.b path 10 20 30 40",
    "T top.u2.b name 50 60 70 80",
    "T top.u2.b mixed 91 121",
    "T top block 10 40",
    "T top rooted 50 80",
    "T top name 90 120",
];

/// The modes every expected line holds in.
const MODES: [&[(&str, &str)]; 5] = [
    &[],
    &[("XEZIM_COMPILE_METHODS", "0")],
    &[("XEZIM_TWO_STATE", "0")],
    &[("XEZIM_JIT", "1")],
    &[("XEZIM_JIT", "1"), ("XEZIM_TWO_STATE", "0")],
];

/// Simulate `design` with `env` set; its stdout and stderr.
fn run(design: &str, tag: &str, env: &[(&str, &str)]) -> String {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("xezim_loop_urandom_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    std::fs::write(dir.join("design.sv"), design).expect("write design");
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .current_dir(&dir)
        .args(["--simulate", "-s", "top", "design.sv", "--no-cache"])
        .env("XEZIM_PROC_LOOP_STATS", "1")
        .envs(env.iter().copied())
        .output()
        .expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "simulation failed:\n{text}");
    text
}

/// The `[PROC-LOOP]` lines of `text` that contain `what`.
fn loops(text: &str, what: &str) -> usize {
    text.lines()
        .filter(|l| l.starts_with("[PROC-LOOP]") && l.contains(what))
        .count()
}

/// Sixteen of the 22 loops compile and draw the same numbers; the six with
/// a seed argument or a call in another position do not. Before, every
/// loop with a call stayed on the interpreter (`SystemCall_other`).
#[test]
fn loops_assigning_random_numbers_compile_and_keep_their_draws() {
    for env in MODES {
        let text = run(CALLS, "calls", env);
        let t: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(t, CALLS_EXPECTED, "{env:?}:\n{text}");
        assert_eq!(loops(&text, "compiled=true"), 16, "{env:?}:\n{text}");
        assert_eq!(
            loops(&text, "reason=SystemCall_other"),
            6,
            "{env:?}:\n{text}"
        );
    }
}

/// The loops whose call names the block variable by a hierarchical name
/// stay on the interpreter and draw its current value; the loops that name
/// it by its one-part name compile. Before, every loop compiled, and the
/// call read the variable's cell, which the loop updates only where it
/// ends: `0 0 0 0` for `b.s` in an instance, `0 0` for `tb.s` and `40 40`
/// for `top.tb.s` in the top module.
#[test]
fn a_hierarchical_argument_keeps_the_loop_interpreted() {
    for env in MODES {
        let text = run(PATHS, "paths", env);
        let t: Vec<&str> = text.lines().filter(|l| l.starts_with("T ")).collect();
        assert_eq!(t, PATHS_EXPECTED, "{env:?}:\n{text}");
        assert_eq!(loops(&text, "compiled=true"), 3, "{env:?}:\n{text}");
        assert_eq!(
            loops(&text, "reason=SystemCall_other"),
            6,
            "{env:?}:\n{text}"
        );
    }
}
