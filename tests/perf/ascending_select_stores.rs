//! §7.4.1, §11.5.1: a store through a bit-select or a constant part-select
//! of a vector declared with an ascending range (`logic [0:15] a`) names
//! labels counted from the most significant bit. Such stores used to stay
//! on the AST interpreter, so every continuous assign into a part of a
//! `[0:N]` vector was an AST entry (`contassign_ast`) and every procedural
//! store a statement fallback (`blocking_sel_base_maps`,
//! `nba_sel_base_maps`). The values below match Icarus Verilog, including
//! the stores outside the vector and through an x index, which write
//! nothing.

fn run(src: &str, env: (&str, &str)) -> String {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_ascending_stores_{}_{}",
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
        .env(env.0, env.1)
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

/// `name=<n>` from the `[PROF] entry_hist` line; 0 when the kind is absent.
fn entry_hist(text: &str, kind: &str) -> u64 {
    let line = text
        .lines()
        .find(|l| l.starts_with("[PROF] entry_hist"))
        .unwrap_or_else(|| panic!("missing entry_hist:\n{text}"));
    line.split_whitespace()
        .find_map(|tok| tok.strip_prefix(&format!("{kind}=")))
        .map(|n| n.parse().expect("count"))
        .unwrap_or(0)
}

/// Continuous assigns into constant bit-, part- and indexed part-selects
/// of ascending vectors, one starting at 0 and one at 3, beside the same
/// shapes on descending vectors. All of them compile.
#[test]
fn continuous_assigns_into_ascending_selects_compile() {
    let text = run(
        r#"
module top;
  logic [7:0] src = 8'hA5;
  wire [0:15] a;
  assign a[0:3] = src[7:4];
  assign a[4] = src[0];
  assign a[5 +: 3] = src[3:1];
  assign a[8:11] = 4'b1001;
  assign a[15 -: 4] = src[3:0];
  wire [3:10] b;
  assign b[3:6] = src[7:4];
  assign b[7] = src[1];
  assign b[8 +: 3] = 3'b011;
  wire [15:0] d;
  assign d[15:12] = src[7:4];
  assign d[11] = src[0];
  assign d[8 +: 3] = src[3:1];
  assign d[7:4] = 4'b1001;
  assign d[3 -: 4] = src[3:0];
  wire [10:3] e;
  assign e[10:7] = src[7:4];
  assign e[6] = src[1];
  assign e[3 +: 3] = 3'b011;
  wire [0:7] g;
  for (genvar k = 0; k < 8; k++) begin : gl
    assign g[k] = src[k];
  end
  wire [0:7] w [1:2];
  assign w[1] = 8'h0F;
  assign w[2] = src;
  int i = 4;
  logic [3:0] xi = 4'bx;
  initial begin
    #1 $display("a=%b b=%b d=%b e=%b g=%b", a, b, d, e, g);
    src = 8'h3C;
    #1 $display("a=%b b=%b d=%b e=%b g=%b", a, b, d, e, g);
    $display("w %b %b", w[1], w[2]);
    $display("rd %b %b %b %b %b", a[0:3], a[14:15], b[3], b[10], a[i]);
    i = 20;
    $display("oob %b %b %b", a[i], b[i], a[xi]);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    for want in [
        "a=1010101010010101 b=10100011 d=1010101010010101 e=10100011 g=10100101",
        "a=0011011010011100 b=00110011 d=0011011010011100 e=00110011 g=00111100",
        "w 00001111 00111100",
        "rd 0011 00 0 1 0",
        "oob x x x",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert_eq!(entry_hist(&text, "contassign_ast"), 0, "{text}");
    assert!(entry_hist(&text, "contassign_c") > 0, "{text}");
}

/// Blocking and nonblocking stores in compiled `always` blocks: constant,
/// run-time, out-of-range, x and negative indices, part-selects partly
/// outside the vector, and whole elements of an unpacked array of
/// ascending vectors. None of them falls back to the interpreter.
#[test]
fn procedural_stores_into_ascending_selects_compile() {
    let text = run(
        r#"
module top;
  logic clk = 0;
  int step = 0;
  logic [0:7] p = '0, n = '0;
  logic [2:9] r = '0;
  logic [7:0] s = '0;
  logic [0:3] arr [1:2];
  int i, j = 7, k = 12, i2 = 2;
  logic [3:0] xi = 4'bx;
  logic signed [2:0] si = -1;
  localparam int HI = 6;
  always @(posedge clk) begin
    case (step)
      0: begin
        p[0] = 1'b1;
        i = 2;
        p[i] = 1'b1;
        i = 9;
        p[i] = 1'b1;
        p[xi] = 1'b1;
        p[si] = 1'b1;
        p[HI +: 4] = 4'b1011;
        s[3] = 1'b1;
        arr[1] = 4'b0011;
        arr[i2] = 4'b1000;
      end
      1: begin
        p = '0;
        p[4:7] = 4'b1100;
        p[1 +: 2] = 2'b11;
        p[3 -: 1] = 1'b1;
        s[6:5] = 2'b11;
      end
      2: begin
        r[2] = 1'b1;
        r[9] = 1'b1;
        r[4:6] = 3'b101;
        i = 1;
        r[i] = 1'b1;
        i = 8;
        r[i] = 1'b1;
      end
    endcase
  end
  always @(posedge clk) begin
    if (step == 1) begin
      n[1] <= 1'b1;
      n[5:6] <= 2'b10;
      n[j] <= 1'b1;
      n[k] <= 1'b1;
      n[xi] <= 1'b1;
      arr[i2] <= 4'b0110;
    end
  end
  initial begin
    repeat (3) begin
      #1 clk = 1;
      #1 clk = 0;
      $display("step%0d p=%b r=%b n=%b s=%b arr=%b,%b", step, p, r, n, s, arr[1], arr[2]);
      step++;
    end
    $finish;
  end
endmodule
"#,
        ("XEZIM_FALLBACK_SITES", "1"),
    );
    for want in [
        "step0 p=10100010 r=00000000 n=00000000 s=00001000 arr=0011,1000",
        "step1 p=01111100 r=00000000 n=01000101 s=01101000 arr=0011,0110",
        "step2 p=01111100 r=10101011 n=01000101 s=01101000 arr=0011,0110",
    ] {
        assert!(text.lines().any(|l| l == want), "missing {want:?}:\n{text}");
    }
    assert!(!text.contains("_sel_base_maps"), "{text}");
    assert!(!text.contains("nba_range_base_maps"), "{text}");
}

/// A multidimensional packed vector with mixed directions keeps its
/// element-aware store, on ascending and descending dimensions alike.
#[test]
fn mixed_direction_packed_stores() {
    let text = run(
        r#"
module top;
  logic [0:1][3:0] m;
  logic [1:0][0:3] m2;
  wire [0:1][3:0] w;
  assign w[0] = 4'hA;
  assign w[1][2] = 1'b1;
  assign w[1][3] = 1'b0;
  assign w[1][1:0] = 2'b00;
  initial begin
    m = '0;
    m[0] = 4'hA;
    m[1][2] = 1'b1;
    m2 = '0;
    m2[1][0] = 1'b1;
    m2[0][1:2] = 2'b11;
    #1 $display("m=%b m2=%b w=%b", m, m2, w);
  end
endmodule
"#,
        ("XEZIM_PROFILE_TIMING", "1"),
    );
    assert!(
        text.lines()
            .any(|l| l == "m=10100100 m2=10000110 w=10100100"),
        "{text}"
    );
}
