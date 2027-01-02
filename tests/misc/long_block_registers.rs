//! A block with more temporaries than a register number can name compiles to
//! its end: its statements use the registers of the finished ones again. The
//! values are those of IEEE 1800-2023 §11.4 and
//! §13.4, with the locals of an inlined function kept (§13.3.1).

use std::process::Command;

/// Run `src` (top `top`) with `env`; return the lines of both outputs.
fn output(src: &str, env: &[(&str, &str)]) -> Vec<String> {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_long_block_{}_{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let path = dir.join("design.sv");
    std::fs::write(&path, src).expect("write design");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    cmd.args(["--simulate", "-s", "top", "--no-cache"])
        .arg(&path)
        .env("XEZIM_FALLBACK_SITES", "1");
    for v in [
        "XEZIM_COMPILE_METHODS",
        "XEZIM_METHOD_TIER",
        "XEZIM_TWO_STATE",
        "XEZIM_REG_REUSE_FROM",
    ] {
        cmd.env_remove(v);
    }
    let out = cmd.envs(env.iter().copied()).output().expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "simulation failed:\n{stdout}\n{stderr}"
    );
    let lines = stdout.lines().chain(stderr.lines());
    lines.map(str::to_string).collect()
}

fn pick(lines: &[String], mark: &str) -> Vec<String> {
    let marked = lines.iter().filter(|l| l.starts_with(mark));
    marked.cloned().collect()
}

/// Run `src` (top `top`) with `env`; return its `CHECK` lines and the reasons
/// why something was left to the interpreter.
fn run(src: &str, env: &[(&str, &str)]) -> (Vec<String>, String) {
    let lines = output(src, env);
    (
        pick(&lines, "CHECK "),
        pick(&lines, "[FALLBACK]").join("\n"),
    )
}

const MODES: [&[(&str, &str)]; 4] = [
    &[],
    &[("XEZIM_COMPILE_METHODS", "0")],
    &[("XEZIM_METHOD_TIER", "0")],
    &[("XEZIM_TWO_STATE", "0")],
];

const STATEMENTS: u32 = 6000;

/// The statements between the first and the last 96. They only use up
/// registers, and compile much faster than the inlined calls around them.
const FILLER: std::ops::Range<u32> = 96..STATEMENTS - 96;

/// One block of `STATEMENTS` statements: eight kinds at both ends, and
/// assignments to an array between them.
fn design() -> String {
    let mut body = String::new();
    for i in 0..STATEMENTS {
        let text = match i % 8 {
            _ if FILLER.contains(&i) => format!(
                "m[{}] = (m[{}] ^ (a + {i})) - (m[{}] & {});",
                i % 8,
                (i * 7 + 3) % 8,
                (i * 5 + 1) % 8,
                i * 13 + 7
            ),
            0 => format!("a = (a ^ (b + {i})) * 32'd{} + (b >> 3);", 2 * i + 1),
            1 => format!("b = mix(a, b + {i});"),
            2 => format!("m[a[2:0]] = (a + b) ^ (b << {});", i % 31),
            3 => "if ((a & 3) == 2) b = b + m[b[2:0]]; else a = a - (b | 1);".into(),
            4 => "b[a[4:3] * 8 +: 8] = 8'(a + (b >> 7));".into(),
            5 => format!("a = {{b[15:0], a[31:16]}} + sum({});", i % 7),
            6 => "case (b[1:0]) 0: a = a + 1; 1: a = a ^ b; default: b = b + (a >> 1); endcase"
                .into(),
            _ => "b = (a > b) ? a - b : b - a + 1;".into(),
        };
        body.push_str("    ");
        body.push_str(&text);
        body.push('\n');
    }
    format!(
        r#"module top;
  int unsigned a, b, m [0:7]; logic k;
  function automatic int unsigned mix(int unsigned x, int unsigned y);
    int unsigned t, u;
    t = x + (y << 2);
    u = t ^ (x >> 5);
    if (u[0]) t = t + u;
    return t + (u & y);
  endfunction
  function automatic int unsigned sum(int n);
    int unsigned s;
    s = 1;
    for (int j = 0; j < n; j++) s = s * 3 + j;
    return s;
  endfunction
  always @(k) begin
{body}  end
  initial begin
    a = 32'h1234_5678; b = 32'h9abc_def0;
    foreach (m[i]) m[i] = i;
    for (int n = 0; n < 3; n++) begin
      #1 k = n[0];
      #1 $display("CHECK %h %h %h", a, b, m[3]);
    end
    $finish;
  end
endmodule
"#
    )
}

/// The same statements on `u32`.
fn expected() -> Vec<String> {
    let (mut a, mut b) = (0x1234_5678u32, 0x9abc_def0u32);
    let mut m: [u32; 8] = std::array::from_fn(|i| i as u32);
    let mut lines = Vec::new();
    for _ in 0..3 {
        for i in 0..STATEMENTS {
            match i % 8 {
                _ if FILLER.contains(&i) => {
                    let (x, y) = (m[(i * 7 + 3) as usize % 8], m[(i * 5 + 1) as usize % 8]);
                    m[i as usize % 8] = (x ^ a.wrapping_add(i)).wrapping_sub(y & (i * 13 + 7));
                }
                0 => {
                    a = (a ^ b.wrapping_add(i))
                        .wrapping_mul(2 * i + 1)
                        .wrapping_add(b >> 3)
                }
                1 => {
                    let (x, y) = (a, b.wrapping_add(i));
                    let mut t = x.wrapping_add(y << 2);
                    let u = t ^ (x >> 5);
                    if u & 1 == 1 {
                        t = t.wrapping_add(u);
                    }
                    b = t.wrapping_add(u & y);
                }
                2 => m[(a & 7) as usize] = a.wrapping_add(b) ^ (b << (i % 31)),
                3 if a & 3 == 2 => b = b.wrapping_add(m[(b & 7) as usize]),
                3 => a = a.wrapping_sub(b | 1),
                4 => {
                    let at = (a >> 3 & 3) * 8;
                    let byte = a.wrapping_add(b >> 7) & 0xff;
                    b = b & !(0xff << at) | byte << at;
                }
                5 => {
                    let mut s = 1u32;
                    for j in 0..i % 7 {
                        s = s.wrapping_mul(3).wrapping_add(j);
                    }
                    a = (b << 16 | a >> 16).wrapping_add(s);
                }
                6 => match b & 3 {
                    0 => a = a.wrapping_add(1),
                    1 => a ^= b,
                    _ => b = b.wrapping_add(a >> 1),
                },
                _ if a > b => b = a - b,
                _ => b = (b - a).wrapping_add(1),
            }
        }
        lines.push(format!("CHECK {a:08x} {b:08x} {:08x}", m[3]));
    }
    lines
}

#[test]
fn a_long_block_compiles_to_its_end() {
    let (src, expected) = (design(), expected());
    for env in MODES {
        let (checks, sites) = run(&src, env);
        assert_eq!(checks, expected, "{env:?}");
        assert!(!sites.contains("register_limit"), "{env:?}:\n{sites}");
    }
}

/// The block does need more registers than there are, and the values don't
/// depend on where their reuse starts.
#[test]
fn the_start_of_register_reuse_changes_no_value() {
    let (src, expected) = (design(), expected());
    for from in ["0", "100", "70000"] {
        let (checks, sites) = run(&src, &[("XEZIM_REG_REUSE_FROM", from)]);
        assert_eq!(checks, expected, "from {from}");
        assert_eq!(
            sites.contains("register_limit"),
            from == "70000",
            "from {from}:\n{sites}"
        );
    }
}

/// Functions that read a local straight after its store. With registers used
/// again, the value is then copied, chosen or raised to a power into the very
/// register that it came from.
const SIGNED_LOCALS: [(&str, &str, &str); 7] = [
    (
        "int",
        "two_state",
        "byte a [2]; a[1] = v; return same(a[1]);",
    ),
    (
        "int",
        "four_state",
        "logic signed [7:0] a [2]; a[1] = v; return same(a[1]);",
    ),
    (
        "bit [31:0]",
        "enumeration",
        "few a [2]; int c; a[1] = few'(v[3:0]); c = a[1]; return {c[15:0], 15'b0, a[1] < 0};",
    ),
    (
        "int",
        "constant",
        "logic signed [7:0] a [2]; int c; a[1] = -8'sd5; c = a[1]; return c ^ v;",
    ),
    (
        "bit [99:0]",
        "wide",
        "logic signed [79:0] a [2]; a[1] = {v, 72'h0}; return same_wide(a[1]);",
    ),
    (
        "int",
        "choice",
        "byte a [2], b [2]; b[1] = 0; a[1] = v ^ 8'h04; return same(v[0] ? a[1] : b[1]);",
    ),
    (
        "int",
        "power",
        "logic signed [7:0] a [2], e, m; e = 5; m = 1; a[1] = byte'(3); \
         return ((a[1] ** e) < m) ? 32'(v) : 32'd9;",
    ),
];

/// One block for each of the functions, behind `filler` statements.
fn signed_locals(filler: u32) -> String {
    let (mut functions, mut blocks, mut shows) = (String::new(), String::new(), String::new());
    for (ty, name, body) in SIGNED_LOCALS {
        functions += &format!(
            "  function automatic {ty} {name}(input logic [7:0] v);\n    {body}\n  endfunction\n"
        );
        blocks +=
            &format!("  {ty} r_{name}; int s_{name};\n  always_comb begin\n    s_{name} = v;\n");
        for i in 0..filler {
            blocks += &format!("    s_{name} = (s_{name} ^ {}) + v;\n", i * 77 + 3);
        }
        blocks += &format!("    r_{name} = {name}(v);\n  end\n");
        shows += &format!("    $display(\"CHECK {name} %h\", r_{name});\n");
    }
    format!(
        r#"module top;
  typedef enum bit signed [1:0] {{M2 = -2, M1 = -1, Z0 = 0, P1 = 1}} few;
  logic [7:0] v;
  function automatic int same(input int x); return x; endfunction
  function automatic bit signed [99:0] same_wide(input bit signed [99:0] x);
    return x;
  endfunction
{functions}{blocks}  task show(input logic [7:0] x);
    v = x; #1;
{shows}  endtask
  initial begin show(8'h81); show(8'h7e); show(8'hff); $finish; end
endmodule
"#
    )
}

/// IEEE 1800-2023 §10.7 and §11.8.1: a signed value is sign-extended, also
/// when its register is the one that the next statement writes. 3 ** 5 is -13
/// in eight signed bits (§11.6.1), so the comparison holds.
#[test]
fn a_value_keeps_its_sign_in_a_register_used_again() {
    let expected = [
        "CHECK two_state ffffff81",
        "CHECK four_state ffffff81",
        "CHECK enumeration 00010000",
        "CHECK constant ffffff7a",
        "CHECK wide fffff81000000000000000000",
        "CHECK choice ffffff85",
        "CHECK power 00000081",
        "CHECK two_state 0000007e",
        "CHECK four_state 0000007e",
        "CHECK enumeration fffe0001",
        "CHECK constant ffffff85",
        "CHECK wide 000007e000000000000000000",
        "CHECK choice 00000000",
        "CHECK power 0000007e",
        "CHECK two_state ffffffff",
        "CHECK four_state ffffffff",
        "CHECK enumeration ffff0001",
        "CHECK constant ffffff04",
        "CHECK wide fffffff000000000000000000",
        "CHECK choice fffffffb",
        "CHECK power 000000ff",
    ];
    let (short, long) = (signed_locals(0), signed_locals(500));
    for env in MODES {
        for (src, from) in [(&short, "0"), (&long, "1024")] {
            let env = [env, &[("XEZIM_REG_REUSE_FROM", from)]].concat();
            assert_eq!(run(src, &env).0, expected, "{env:?}");
        }
    }
}

/// IEEE 1800-2023 §10.3.2 and §13.4: a long function called from a continuous
/// assignment is inlined into an expression, outside of any block, and its
/// statements compile one after the other.
#[test]
fn a_long_function_in_a_continuous_assignment_keeps_its_value() {
    let (mut body, mut expected) = (String::new(), Vec::new());
    for i in 0..400u32 {
        body += &format!(
            "    t = (t ^ 32'd{}) + ((a >> {}) & 32'd{});\n",
            i * 77 + 3,
            i % 31,
            i * 13 + 7
        );
    }
    for a in [0x1234_5678u32, 0x9abc_def0] {
        let value = |n: u32| {
            (0..400u32).fold(n, |t, i| {
                (t ^ (i * 77 + 3)).wrapping_add((a >> (i % 31)) & (i * 13 + 7))
            })
        };
        expected.push(format!("CHECK {:08x} {:08x}", value(1), value(2)));
    }
    let src = format!(
        r#"module top;
  logic [31:0] x; wire [31:0] y, z;
  function automatic logic [31:0] long(logic [31:0] a, int n);
    logic [31:0] t;
    t = n;
{body}    return t;
  endfunction
  assign y = long(x, 1);
  assign z = long(x, 2);
  initial begin
    x = 32'h1234_5678; #1 $display("CHECK %h %h", y, z);
    x = 32'h9abc_def0; #1 $display("CHECK %h %h", y, z);
    $finish;
  end
endmodule
"#
    );
    for env in MODES {
        let (checks, sites) = run(&src, env);
        assert_eq!(checks, expected, "{env:?}");
        assert!(sites.is_empty(), "{env:?}:\n{sites}");
    }
}

/// The first statements of every long block of `shortcuts`.
const COUNTERS: u32 = 300;

/// Eight clocked blocks that each select by a value and read and write single
/// elements of arrays, and one that releases a variable in a loop,
/// each behind statements that take more than 1,024 registers.
fn shortcuts() -> String {
    let counters = |by: &str| {
        (0..COUNTERS).fold(String::new(), |s, k| {
            s + &format!("    p[{k}] {by} p[{k}] + 32'd{};\n", k + 1)
        })
    };
    format!(
        r#"module top;
  bit clk = 0;
  logic [7:0] selector = 0, seed = 0;
  logic [15:0] cnt = 0, q [0:7];
  initial foreach (q[i]) q[i] = 0;
  always @(posedge clk) cnt <= cnt + 16'd3;
  for (genvar i = 0; i < 8; i++) begin : lane
    logic [31:0] p [0:{last}];
    logic [15:0] r = 0;
    logic [7:0] d;
    initial foreach (p[j]) p[j] = 0;
    always @(posedge clk) q[i] <= cnt ^ 16'(i * 37);
    always @(posedge clk) begin
{nonblocking}    if (q[i][0]) r <= q[i]; else r <= r + 16'd1;
    if (selector == 8'd1) d <= seed + i + 1;
    else if (selector === 8'd2) d <= seed + i + 2;
    else case (selector)
      3: d <= seed + i + 3;
      4: d <= seed + i + 4;
      default: d <= seed + i;
    endcase
    end
  end
  bit [31:0] p [0:{last}];
  bit [7:0] sum = 0;
  bit [1:0] k = 0;
  int j;
  always @(posedge clk) begin
{blocking}    j = 0;
    while (j <= k) begin
      release sum;
      j = j + 1;
      sum = sum + 8'(j);
    end
    k = k + 2'd1;
  end
  initial begin
    for (int n = 0; n < 8; n++) begin
      selector = 8'(n); seed = 8'(32 + n * 17);
      #5 clk = 1; #5 clk = 0;
      $display("CHECK %h %h %h %h %h %h",
        lane[0].r, lane[7].r, lane[1].d, lane[6].d, sum, lane[3].p[{last}] + p[9]);
    end
    $finish;
  end
endmodule
"#,
        last = COUNTERS - 1,
        nonblocking = counters("<="),
        blocking = counters("="),
    )
}

/// What `shortcuts` prints, worked out on Rust integers: nonblocking
/// assignments read the values from before the clock edge (§10.4.2).
fn shortcuts_expected() -> Vec<String> {
    let (mut cnt, mut q, mut r, mut sum) = (0u16, [0u16; 8], [0u16; 8], 0u8);
    (0..8u32)
        .map(|n| {
            for i in 0..8 {
                r[i] = if q[i] & 1 == 1 { q[i] } else { r[i] + 1 };
                q[i] = cnt ^ (i as u16 * 37);
            }
            cnt += 3;
            let add = if (1..=4).contains(&n) { n } else { 0 };
            let d = |i: u32| (32 + n * 17 + i + add) as u8;
            sum += (1..=(n % 4 + 1) as u8).sum::<u8>();
            let p = (n + 1) * (COUNTERS + 10);
            format!(
                "CHECK {:04x} {:04x} {:02x} {:02x} {sum:02x} {p:08x}",
                r[0],
                r[7],
                d(1),
                d(6)
            )
        })
        .collect()
}

/// A long block that has registers enough keeps every shortcut: as many clocked
/// blocks are merged, as many elements wake them (§9.4.2), and as many runs are
/// two-state ones as when no block uses a register again.
#[test]
fn a_block_with_registers_enough_keeps_its_shortcuts() {
    let (src, expected) = (shortcuts(), shortcuts_expected());
    let counts = |env: &[(&str, &str)]| {
        let census = [
            ("XEZIM_VERBOSE", "1"),
            ("XEZIM_EVENT_EDGE_CENSUS", "1"),
            ("XEZIM_PROFILE_TIMING", "1"),
        ];
        let lines = output(&src, &[env, &census].concat());
        assert_eq!(pick(&lines, "CHECK "), expected, "{env:?}");
        [
            "[EDGE-MERGE] merged ",
            "element inputs=",
            "two_state_evals=",
        ]
        .map(|key| {
            let found = lines.iter().find_map(|l| l.split(key).nth(1));
            let digits = found.unwrap_or_else(|| panic!("no `{key}`:\n{}", lines.join("\n")));
            let end = digits.find(|c: char| !c.is_ascii_digit());
            digits[..end.unwrap_or(digits.len())].to_string()
        })
    };
    assert_eq!(counts(&[]), counts(&[("XEZIM_REG_REUSE_FROM", "70000")]));
    for env in MODES {
        assert_eq!(run(&src, env).0, expected, "{env:?}");
    }
}
