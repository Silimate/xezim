//! §11.5.1, §11.6.1: the bounds of a part-select target are constant
//! expressions, and the target's width is the context of the right-hand side.
//! Where the bytecode compiler cannot fold them (a size or type cast, a
//! parameter wider than 64 bits) the statement runs in the interpreter; it
//! compiled against a 32-bit guess, filling 32 bits of `'1` and cutting a
//! wider right-hand side to 32 bits.

fn run_env(src: &str, env: &[(&str, &str)]) -> String {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_target_cast_widths_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let path = dir.join("design.sv");
    std::fs::write(&path, src).expect("write temporary design");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "top"])
        .arg(&path)
        .env("XEZIM_FALLBACK_SITES", "1")
        .envs(env.iter().copied())
        .output()
        .expect("run design");
    let _ = std::fs::remove_dir_all(&dir);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

fn lines_with<'t>(text: &'t str, prefix: &str) -> Vec<&'t str> {
    text.lines().filter(|l| l.starts_with(prefix)).collect()
}

/// `$clog2` beside a 70-bit parameter, a size cast and a typedef cast in the
/// bound of a target in an always_comb block, a continuous assignment, a
/// process loop and a class method. The values match Verilator 5.046, and
/// Icarus 13.0 for the z bits. A bound the compiler folds still compiles.
#[test]
fn unfolded_target_bounds_stay_in_the_interpreter() {
    for env in [
        &[][..],
        &[("XEZIM_TWO_STATE", "0")],
        &[("XEZIM_JIT", "1")],
        &[("XEZIM_COMPILE_METHODS", "0")],
    ] {
        let text = run_env(DESIGN_UNFOLDED_BOUNDS, env);
        assert_eq!(
            lines_with(&text, "0: ").concat(),
            "0: 000000000000000000000001ffffffff 000000000000000000000001ffffffff 00000000000000000000ba9876543210",
            "{env:?} {text}"
        );
        assert_eq!(
            lines_with(&text, "1: ").concat(),
            "1: 000000000000000000003fffffffffff 00000000000000000000009876543210 0000000000000000000000ffffffffff",
            "{env:?} {text}"
        );
        assert_eq!(
            lines_with(&text, "2: ").concat(),
            "2: zzzzzzzzzzzzzzzzzzzzba9876543210 zzzzzzzzzzzzzzzzzzzzzzzZffffffff 00000000000000000000ba9876543210",
            "{env:?} {text}"
        );
        let refused = text.matches("reason=lhs_range_unresolved").count();
        assert_eq!(refused, FALLBACKS_UNFOLDED, "{env:?} {text}");
    }
}

const FALLBACKS_UNFOLDED: usize = 4;

const DESIGN_UNFOLDED_BOUNDS: &str = r#"
module top;
  localparam logic [69:0] PW70 = 70'h20_0000_0000_0000_0005;
  localparam logic [32:0] P33 = 33'h1_0000_0005;
  typedef logic [5:0] u6_t;
  class C;
    static function logic [127:0] f(logic [127:0] s);
      logic [127:0] t;
      t = '0;
      t[12'(47):0] = s;
      return t;
    endfunction
  endclass
  logic [127:0] src = 128'h0123_4567_89ab_cdef_fedc_ba98_7654_3210;
  logic [127:0] w0, w1, w2, w3, w4, q, m;
  wire [127:0] c0, c1;
  always_comb begin
    w0 = '0; w0[$clog2(64'd1 << 40) - (PW70 >> 66):0] = '1;
    w1 = '0; w1[40 - (PW70 >> 66):0] = '1;
    w2 = '0; w2[12'(47):0] = src;
    w3 = '0; w3[u6_t'(P33) + 40:0] = '1;
    w4 = '0; w4[$clog2(256) + 31:0] = src;
  end
  assign c0[12'(47):0] = src;
  assign c1[40 - (PW70 >> 66):0] = '1;
  initial begin
    q = '0;
    for (int i = 0; i < 2; i++) q[12'(39):0] = '1;
    m = C::f(src);
    #1;
    $display("0: %h %h %h", w0, w1, w2);
    $display("1: %h %h %h", w3, w4, q);
    $display("2: %h %h %h", c0, c1, m);
  end
endmodule
"#;
