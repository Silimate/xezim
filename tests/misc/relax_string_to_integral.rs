//! IEEE 1800-2023 §6.16: a string needs a cast to be assigned to an integral
//! variable. `--relax-string-to-integral` (or
//! `XEZIM_RELAX_STRING_TO_INTEGRAL=1`) takes the string's characters as the
//! value, as the cast does, with a warning. A string assigned to a `real`
//! stays an error.
use std::process::Command;

fn run(tag: &str, source: &str, args: &[&str], env: &[(&str, &str)]) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("xezim_str_int_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("repro.sv");
    std::fs::write(&path, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "-s", "t"])
        .args(args)
        .arg(&path)
        .env_remove("XEZIM_RELAX_STRING_TO_INTEGRAL")
        .envs(env.iter().copied())
        .output()
        .expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

/// An assignment, a nonblocking one, a truncated one, a formal and a return
/// value, each beside the cast.
const SOURCE: &str = r#"
module t;
  typedef bit [7:0][7:0] arg_t;
  string s;
  arg_t a;
  bit [63:0] b, n;
  logic [23:0] c;
  function automatic arg_t f(string x); return x; endfunction
  function automatic bit same(bit [63:0] p); return p == 64'(s); endfunction
  initial begin
    s = "hello";
    a = s; b = s; c = s; n <= s;
    #1;
    $display("R|%h %0s %h %h %h %h %b", a, a, b, c, n, f(s), same(s));
    $finish;
  end
endmodule
"#;

#[test]
fn a_string_without_a_cast_is_an_error_that_names_the_switch() {
    let (ok, text) = run("err", SOURCE, &[], &[]);
    assert!(!ok, "accepted:\n{text}");
    for want in ["'a'", "'b'", "'c'", "'n'", "the return value", "argument 'p'"] {
        let want = format!("cannot assign string to {want}");
        assert!(text.contains(&want), "missing {want:?}:\n{text}");
    }
    assert!(text.contains("--relax-string-to-integral"), "{text}");
}

#[test]
fn the_switch_takes_the_characters_with_a_warning() {
    for (args, env) in [
        (&["--relax-string-to-integral"][..], &[][..]),
        (&[][..], &[("XEZIM_RELAX_STRING_TO_INTEGRAL", "1")][..]),
    ] {
        let (ok, text) = run("relax", SOURCE, args, env);
        assert!(ok, "{args:?} {env:?}:\n{text}");
        let v = "00000068656c6c6f";
        assert!(
            text.contains(&format!("R|{v} hello {v} 6c6c6f {v} {v} 1")),
            "{args:?} {env:?}:\n{text}"
        );
        for want in ["'a'", "'b'", "'c'", "'n'", "the return value", "argument 'p'"] {
            let want = format!("string assigned to {want}");
            assert!(text.contains(&want), "missing {want:?}:\n{text}");
        }
        assert!(text.contains("[xezim][warning]"), "{text}");
    }
}

#[test]
fn a_string_assigned_to_a_real_stays_an_error() {
    let src = r#"
module t;
  string s; real r;
  initial begin s = "12"; r = s; $display("R|%f", r); $finish; end
endmodule
"#;
    let (ok, text) = run("real", src, &["--relax-string-to-integral"], &[]);
    assert!(!ok, "accepted:\n{text}");
    assert!(text.contains("cannot assign string to 'r' of type real"), "{text}");
    assert!(!text.contains("--relax-string-to-integral"), "{text}");
}
