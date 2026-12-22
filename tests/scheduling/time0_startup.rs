//! Declaration assignments of a `.v` file at time 0.
//!
//! In Verilog, a variable declaration assignment is an `initial` assignment
//! (IEEE 1364-2005 §6.2.1): `reg clk = 1'b0;` changes `clk` from x at time 0
//! and wakes the processes waiting on it. In SystemVerilog it sets the value
//! before time 0 with no event (IEEE 1800-2023 §6.8, §10.5). The reference
//! simulator applies the Verilog rule to a `.v` file unless `-sv` is given,
//! and Icarus Verilog applies it with `-g2005`; xezim always used the
//! SystemVerilog rule, so the clock of every Analog Devices HDL testbench
//! (`reg clk = 1'b0; always @(*) #10 clk <= ~clk;`) never started.
//!
//! Expected values agree with the reference simulator, and with Icarus
//! Verilog 13 except where noted.

use std::path::PathBuf;
use std::process::Command;

/// Runs `source` written to `file` with the xezim binary, which picks the
/// language from the file name as the reference simulator does.
fn run_file(case: &str, file: &str, source: &str, args: &[&str]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("time0_startup")
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file);
    std::fs::write(&path, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "t"])
        .args(args)
        .arg(&path)
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{text}");
    text
}

fn assert_lines(result: &str, want: &[&str]) {
    for line in want {
        assert!(
            result.lines().any(|l| l == *line),
            "no `{line}` in:\n{result}"
        );
    }
}

/// A clock and counters declared the Verilog way, and one waiter of each
/// kind on a declaration assignment. Icarus Verilog (`-g2005`) agrees on
/// the clocks but wakes only `@(a)` and `@(v)` at time 0, not the edges.
const DECL_INIT: &str = r#"`timescale 1ns/1ns
module t;
  reg c1 = 1'b0;
  reg c2 = 1'b0;
  reg c3 = 1'b0;
  reg a = 1'b0;
  reg b = 1'b1;
  reg [3:0] v = 4'd5;
  integer n1 = 0, n2 = 0, n3 = 0;
  time any_a, neg_a, pos_b, any_v;
  always @(*) #10 c1 <= ~c1;
  always @(c2) #10 c2 <= ~c2;
  always @(c3) #10 c3 = ~c3;
  always @(posedge c1) n1 = n1 + 1;
  always @(posedge c2) n2 = n2 + 1;
  always @(posedge c3) n3 = n3 + 1;
  always @(a) any_a = $time;
  always @(negedge a) neg_a = $time;
  always @(posedge b) pos_b = $time;
  always @(v) any_v = $time;
  initial begin
    #2000;
    $display("n1=%0d n2=%0d n3=%0d", n1, n2, n3);
    $display("any_a=%0d neg_a=%0d pos_b=%0d any_v=%0d", any_a, neg_a, pos_b, any_v);
    $finish;
  end
endmodule
"#;

/// IEEE 1364-2005 §6.2.1: in a `.v` file each declaration assignment is a
/// time-0 update, so the clocks start and every waiter wakes at time 0.
#[test]
fn verilog_declaration_assignment_is_a_time0_update() {
    let result = run_file("verilog", "t.v", DECL_INIT, &[]);
    assert_lines(
        &result,
        &["n1=100 n2=100 n3=1", "any_a=0 neg_a=0 pos_b=0 any_v=0"],
    );
}

/// IEEE 1800-2023 §6.8, §10.5: a SystemVerilog file, or a `.v` file with
/// `-sv`, sets the values before time 0: nothing wakes and no clock starts.
#[test]
fn systemverilog_declaration_assignment_is_not_an_event() {
    let want = ["n1=0 n2=0 n3=0", "any_a=x neg_a=x pos_b=x any_v=x"];
    assert_lines(&run_file("sv", "t.sv", DECL_INIT, &[]), &want);
    assert_lines(&run_file("v_with_sv", "t.v", DECL_INIT, &["-sv"]), &want);
}

/// `--verilog-2005-initializers` is on by default, and `-sv` or `--sv` turns it off
/// wherever the two are given, an args file included.
#[test]
fn sv_turns_off_verilog_2005_initializers_in_any_order() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("time0_startup");
    std::fs::create_dir_all(&dir).unwrap();
    let opts = dir.join("sv.f");
    std::fs::write(&opts, "-sv\n").unwrap();
    let opts = opts.to_str().unwrap();
    let flag = "--verilog-2005-initializers";
    let v = ["n1=100 n2=100 n3=1", "any_a=0 neg_a=0 pos_b=0 any_v=0"];
    let sv = ["n1=0 n2=0 n3=0", "any_a=x neg_a=x pos_b=x any_v=x"];
    for (case, args, want) in [
        ("flag", &[flag][..], v),
        ("sv_first", &["-sv", flag][..], sv),
        ("sv_last", &[flag, "-sv"][..], sv),
        ("long_sv_first", &["--sv", flag][..], sv),
        ("long_sv_last", &[flag, "--sv"][..], sv),
        ("sv_in_file", &["-f", opts, flag][..], sv),
    ] {
        assert_lines(&run_file(case, "t.v", DECL_INIT, args), &want);
    }
}

/// The declaration assignments run before every `initial` block, which
/// sees their values, and an `initial` assignment to the same variable
/// lands after them.
#[test]
fn verilog_declaration_assignments_run_before_initial_blocks() {
    let src = r#"`timescale 1ns/1ns
module t;
  reg [7:0] a = 8'd5;
  initial $display("first a=%0d", a);
  initial a = 8'd7;
  initial #1 $display("final a=%0d", a);
endmodule
"#;
    assert_lines(
        &run_file("order", "t.v", src, &[]),
        &["first a=5", "final a=7"],
    );
}

/// Runtime declaration initializers in a Verilog module, at the top and in
/// an instance. Verilog requires a constant there (IEEE 1364-2005 §6.2.1),
/// and the reference simulator and Icarus Verilog reject this file as `.v`;
/// as `.sv` both print the SystemVerilog values below. xezim accepts it as
/// `.v` and runs each such initializer at time 0 with the module's other
/// declaration assignments, after their literal values: `r` reads `k`, `m`
/// keeps the value `$test$plusargs` gave it, and the `@(m)` and `@(r)`
/// blocks wake at time 0. (As SystemVerilog, those blocks stay asleep on the
/// reference simulator but wake in xezim, Silimate/xezim#385, so only the
/// values are checked there.)
const RUNTIME_INIT: &str = r#"`timescale 1ns/1ns
module c;
  reg m = $test$plusargs("MODE");
  time any_m;
  always @(m) any_m = $time;
  initial #1 begin $display("c.m=%b", m); $display("c.any_m=%0d", any_m); end
endmodule
module t;
  reg m = $test$plusargs("MODE");
  reg [7:0] k = 8'd5;
  integer r = k + $test$plusargs("MODE");
  integer seen_m, seen_r;
  time any_m, any_r;
  always @(m) any_m = $time;
  always @(r) any_r = $time;
  initial begin seen_m = m; seen_r = r; end
  c u();
  initial #1 begin
    $display("m=%b seen_m=%0d r=%0d seen_r=%0d", m, seen_m, r, seen_r);
    $display("any_m=%0d any_r=%0d", any_m, any_r);
    $finish;
  end
endmodule
"#;

const RUNTIME_INIT_V: [&str; 4] = [
    "m=1 seen_m=1 r=6 seen_r=6",
    "any_m=0 any_r=0",
    "c.m=1",
    "c.any_m=0",
];
const RUNTIME_INIT_SV: [&str; 2] = ["m=1 seen_m=1 r=6 seen_r=6", "c.m=1"];

#[test]
fn verilog_runtime_initializers_run_with_the_declaration_assignments() {
    assert_lines(
        &run_file("runtime", "t.v", RUNTIME_INIT, &["+MODE"]),
        &RUNTIME_INIT_V,
    );
    assert_lines(
        &run_file("runtime_off", "t.v", RUNTIME_INIT, &[]),
        &[
            "m=0 seen_m=0 r=5 seen_r=5",
            "any_m=0 any_r=0",
            "c.m=0",
            "c.any_m=0",
        ],
    );
    assert_lines(
        &run_file("runtime_sv", "t.v", RUNTIME_INIT, &["-sv", "+MODE"]),
        &RUNTIME_INIT_SV,
    );
}

/// `--compile -o` keeps the language the design was compiled as: an
/// artifact of a `.v` file compiled with `-sv` runs it as SystemVerilog
/// without `-sv`, and one compiled without it runs the Verilog rule,
/// runtime initializers included (`r=6`: `r` still reads `k` after it is
/// assigned).
#[test]
fn a_compiled_artifact_keeps_the_language_choice() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("time0_startup")
        .join("artifact");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = env!("CARGO_BIN_EXE_xezim");
    let run = |cmd: &mut Command| {
        let out = cmd.output().unwrap();
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{text}");
        text
    };
    for (src, file) in [(DECL_INIT, "clk.v"), (RUNTIME_INIT, "rt.v")] {
        std::fs::write(dir.join(file), src).unwrap();
        for (model, extra) in [("v", &[][..]), ("sv", &["-sv"][..])] {
            let out = dir.join(format!("{}_{model}_model", &file[..file.len() - 2]));
            run(Command::new(bin)
                .args(["--no-cache", "--compile", "-s", "t"])
                .args(extra)
                .arg(dir.join(file))
                .arg("-o")
                .arg(&out));
            let text = run(Command::new(bin).arg(&out).arg("+MODE"));
            let want: &[&str] = match (file, model) {
                ("clk.v", "v") => &["n1=100 n2=100 n3=1", "any_a=0 neg_a=0 pos_b=0 any_v=0"],
                ("clk.v", _) => &["n1=0 n2=0 n3=0", "any_a=x neg_a=x pos_b=x any_v=x"],
                (_, "v") => &RUNTIME_INIT_V,
                _ => &RUNTIME_INIT_SV,
            };
            assert_lines(&text, want);
        }
    }
}

/// A Verilog declaration assignment happens at time 0, after the Preponed
/// region, so a concurrent assertion that samples the variable on a time-0
/// clock edge reads the x from before it (§16.5.1, IEEE 1364-2005 §6.2.1).
/// With `-sv` the declared value is there before time 0 and is the sample.
/// The reference simulator agrees with full debug visibility; its optimized
/// flow samples the declared values in the Verilog case too.
#[test]
fn a_time0_assertion_samples_the_x_before_a_verilog_declaration_assignment() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("time0_startup")
        .join("sampled");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("v.v"),
        "module v;\n  reg q = 1'b1;\n  reg [3:0] w = 4'd9;\nendmodule\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("t.sv"),
        r#"module t;
  logic clk = 1'b0;
  v u();
  initial clk = 1'b1;
  initial #1 clk = 1'b0;
  initial #2 clk = 1'b1;
  a_q: assert property (@(posedge clk) u.q) $display("%0t pass q", $time); else $display("%0t fail q", $time);
  a_w: assert property (@(posedge clk) u.w == 4'd9) $display("%0t pass w", $time); else $display("%0t fail w", $time);
  initial #3 $finish;
endmodule
"#,
    )
    .unwrap();
    let run = |extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
            .args(["--no-cache", "-s", "t"])
            .args(extra)
            .arg(dir.join("v.v"))
            .arg(dir.join("t.sv"))
            .output()
            .unwrap();
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        text
    };
    assert_lines(
        &run(&[]),
        &["0 fail q", "0 fail w", "2 pass q", "2 pass w"],
    );
    assert_lines(
        &run(&["-sv"]),
        &["0 pass q", "0 pass w", "2 pass q", "2 pass w"],
    );
}
