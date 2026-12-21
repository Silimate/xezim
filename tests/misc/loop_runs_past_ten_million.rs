//! §12.7: a `for`, `while` or `do-while` loop runs until its condition is
//! false. The interpreter stopped any such loop after 10,000,000 passes and
//! went on as if it had ended. Mocha's testbench zeroes its 128M-word DRAM
//! model in a loop bounded by `$size(tb.u_dram_wrapper.u_ext_mem.mem)`: the
//! loop stopped after 10M words, the capability-tag region at the top stayed
//! x, and the first tagged DRAM read failed `DataKnown_A`. `XEZIM_LOOP_LIMIT`
//! is now an opt-in guard, and one that trips ends the run with an error.

use std::process::Command;

use xezim::simulate;

fn out_of(sim: &xezim::compiler::Simulator) -> String {
    sim.output
        .iter()
        .map(|o| o.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// A `$size` of another instance's array keeps the loop in the interpreter.
#[test]
fn hierarchical_size_bound_runs_past_ten_million_passes() {
    const SRC: &str = r#"
module child;
  bit mem [10000100];
endmodule
module top;
  child c ();
  longint n;
  initial begin
    n = 0;
    for (int unsigned i = 0; i < $size(c.mem); i++) begin
      c.mem[i] = 1'b1;
      n++;
    end
    $display("N %0d last=%b", n, c.mem[10000099]);
  end
endmodule
"#;
    let out = out_of(&simulate(SRC, 10).expect("sim"));
    assert!(out.contains("N 10000100 last=1"), "{out}");
}

fn run_with_limit(src: &str, tag: &str, limit: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("xezim_loop_limit_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sv_path = dir.join(format!("{tag}.sv"));
    std::fs::write(&sv_path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .env("XEZIM_LOOP_LIMIT", limit)
        .arg("--no-cache")
        .arg("-s")
        .arg("top")
        .arg(sv_path.to_str().unwrap())
        .output()
        .expect("failed to run xezim");
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), s)
}

const GUARDED: &str = r#"
module child;
  bit mem [1000];
  bit big [1001];
endmodule
module top;
  child c ();
  int n, k;
  initial begin
    n = 0;
    for (int unsigned i = 0; i < $size(c.mem); i++) n++;
    $display("A done %0d", n);
    k = 0;
    LOOP
    $display("B done %0d", k);
  end
endmodule
"#;

#[test]
fn opt_in_guard_ends_the_run_with_an_error() {
    let cases = [
        (
            "for",
            "for (int unsigned i = 0; i < $size(c.big); i++) k++;",
        ),
        ("while", "while (k < $size(c.big)) k++;"),
        ("do-while", "do k++; while (k < $size(c.big));"),
    ];
    for (kind, lp) in cases {
        let src = GUARDED.replace("LOOP", lp);
        let (ok, out) = run_with_limit(&src, &kind.replace('-', "_"), "1000");
        assert!(
            out.contains("A done 1000"),
            "{kind}: a loop of exactly the limit ends\n{out}"
        );
        assert!(
            out.contains(&format!("a `{kind}` loop")) && out.contains("XEZIM_LOOP_LIMIT=1000"),
            "{kind}: names the loop and the limit\n{out}"
        );
        assert!(
            !out.contains("B done"),
            "{kind}: nothing runs after the cut loop\n{out}"
        );
        assert!(!ok, "{kind}: the run fails\n{out}");
    }
}
