//! §11.5.1, §23.3.3: a child that reads one bit of an input port wired to a
//! concatenation reads that bit's net only. Inlining substitutes the
//! connection, so each `assign #d o[k] = i_clk` below, with `i_clk` wired to
//! `i_ph[j]` and `i_ph` to `{p7, ..., p0}`, reaches the simulator as
//! `{p7, ..., p0}[j]`. Read whole, the concatenation woke all 32 assignments
//! on every phase change and evaluated each of its eight operands; spelled
//! as `pj`, a change wakes the four assignments that read it.

use std::path::PathBuf;
use std::process::Command;

fn xezim_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_xezim"))
}

fn metric(output: &str, key: &str) -> u64 {
    let start = output
        .find(key)
        .unwrap_or_else(|| panic!("missing metric {key:?} in:\n{output}"))
        + key.len();
    output[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("invalid metric {key:?} in:\n{output}"))
}

#[test]
fn phase_change_wakes_only_the_assignments_of_its_bit() {
    let dir = std::env::temp_dir().join(format!("xezim_concat_port_bit_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp directory");
    let source = dir.join("concat_port_bit.sv");
    // 1000 phase changes, each of one of the eight nets.
    std::fs::write(
        &source,
        r#"`timescale 1ps/1ps
module gen(input i_clk, input real d, output [3:0] o);
  assign #(0 * d) o[0] = i_clk;
  assign #(1 * d) o[1] = i_clk;
  assign #(2 * d) o[2] = i_clk;
  assign #(3 * d) o[3] = i_clk;
endmodule
module mix(input [7:0] i_ph, input real d, output [31:0] o);
  for (genvar j = 0; j < 8; j++) begin : g
    gen c (.i_clk(i_ph[j]), .d(d), .o(o[4*j+3:4*j]));
  end
endmodule
module top;
  logic [7:0] ph = 0;
  real d = 10.0;
  logic p0, p1, p2, p3, p4, p5, p6, p7;
  wire [31:0] o;
  assign {p7, p6, p5, p4, p3, p2, p1, p0} = ph;
  mix m (.i_ph({p7, p6, p5, p4, p3, p2, p1, p0}), .d(d), .o(o));
  int bad = 0;
  initial begin
    repeat (1000) begin
      #100 ph = {ph[6:0], ~ph[7]};
      #50 for (int j = 0; j < 8; j++) if (o[4*j +: 4] !== {4{ph[j]}}) bad++;
    end
    $display("ph=%h o=%h bad=%0d", ph, o, bad);
    $finish;
  end
endmodule
"#,
    )
    .expect("write test source");
    let result = Command::new(xezim_bin())
        // `--profile`: the `[PROF] entry_evals` counter read below.
        .args(["--simulate", "--profile", "--no-cache", "-s", "top"])
        .arg(&source)
        .output()
        .expect("run xezim");
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(result.status.success(), "xezim failed:\n{output}");
    // Every bit of `o` follows its phase; 1000 shifts of the twisted ring
    // (a period of 16) leave it at 8 ones.
    assert!(
        output.contains("ph=ff o=ffffffff bad=0"),
        "wrong values:\n{output}"
    );
    // A change now evaluates about six entries, the split of `ph` and the
    // four assignments of its bit among them. Read whole, the concatenation
    // woke all 32 assignments: about 37,000 evaluations.
    let evals = metric(&output, "entry_evals=");
    assert!(
        evals < 12_000,
        "{evals} entry evaluations for 1000 phase changes:\n{output}"
    );
}
