//! A block with more temporaries than a register number can name compiles to
//! its end: from a certain size on, its statements use the registers of the
//! finished ones again. The values are those of IEEE 1800-2023 §11.4 and
//! §13.4, with the locals of an inlined function kept (§13.3.1).

use std::process::Command;

/// Run `src` (top `top`) with `env`; return its `CHECK` lines and the reasons
/// why something was left to the interpreter.
fn run(src: &str, env: &[(&str, &str)]) -> (Vec<String>, String) {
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
    let pick = |mark: &str| {
        stdout
            .lines()
            .chain(stderr.lines())
            .filter(|l| l.starts_with(mark))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    (pick("CHECK "), pick("[FALLBACK]").join("\n"))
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
