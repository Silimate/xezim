//! §20.6.2: `$bits` of a dynamically sized variable is the size of its
//! current value. A compiled statement sized a string by its storage
//! (1024 bits), directly and as a replication count; strings, queues and
//! dynamic arrays now stay in the interpreter, which reads the size.

fn run(src: &str) -> String {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "xezim_bits_run_time_{}_{}",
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

/// A string, a dynamic array and a queue that change size between reads, in
/// a sum and as a replication count.
#[test]
fn bits_of_dynamically_sized_variables_follow_their_size() {
    let text = run(DESIGN);
    let got: Vec<&str> = text
        .lines()
        .filter(|l| {
            l.split_once(": ")
                .is_some_and(|(n, _)| n.parse::<u32>().is_ok())
        })
        .collect();
    assert_eq!(
        got,
        [
            "0: 96 32 32 0000000f",
            "1: 161 17 65 00000003",
            "2: x x x 00000000"
        ],
        "{text}"
    );
}

const DESIGN: &str = r#"
module top;
  int dyn [];
  int q [$];
  string gs;
  logic [7:0] a;
  logic [31:0] r1, r2, r3, r4;
  always_comb begin
    r1 = $bits(dyn) + a;
    r2 = $bits(gs) + a;
    r3 = $bits(q) + a;
    r4 = {{($bits(gs) / 8){1'b1}}};
  end
  initial begin
    dyn = new[3]; gs = "abcd"; q.push_back(1); a = 0;
    #1 $display("0: %0d %0d %0d %h", r1, r2, r3, r4);
    dyn = new[5]; gs = "ab"; q.push_back(2); a = 1;
    #1 $display("1: %0d %0d %0d %h", r1, r2, r3, r4);
    dyn.delete(); gs = ""; q.delete(); a = 8'hx;
    #1 $display("2: %0d %0d %0d %h", r1, r2, r3, r4);
  end
endmodule
"#;
