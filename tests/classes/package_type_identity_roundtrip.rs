//! IEEE 1800-2017 §6.22.1 / §8.25: declaration identity survives artifact loading.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!(
            "xezim-type-identity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        for (name, source) in files {
            std::fs::write(path.join(name), source).unwrap();
        }
        Self(path)
    }
    fn run(&self, args: &[&str]) -> Vec<String> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xezim"));
        command.args(args).arg("--error-exit").current_dir(&self.0);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("XEZIM_") {
                command.env_remove(name);
            }
        }
        let out = command.output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{args:?}\n{text}");
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| line.starts_with("T|"))
            .map(str::to_owned)
            .collect()
    }
    fn check_all_paths(&self, files: &[&str], expected: &[&str]) {
        let mut source = vec!["--no-cache", "-s", "top"];
        source.extend_from_slice(files);
        assert_eq!(self.run(&source), expected);
        for _ in 0..2 {
            let mut cached = vec!["--cache-dir", "cache", "-s", "top"];
            cached.extend_from_slice(files);
            assert_eq!(self.run(&cached), expected);
        }
        let mut compile = vec!["--compile", "--no-cache", "-s", "top", "-o", "design.xez"];
        compile.extend_from_slice(files);
        assert!(self.run(&compile).is_empty());
        assert!(Path::new(&self.0.join("design.xez")).is_file());
        assert_eq!(self.run(&["--simulate", "design.xez"]), expected);
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn imported_package_types_share_statics_on_cold_cache_and_artifact_paths() {
    Fixture::new(&[("input.sv", include_str!("package_scoped_type_args.sv"))]).check_all_paths(
        &["input.sv"],
        &[
            "T|enum|1",
            "T|enum_val|1",
            "T|struct|1",
            "T|vec|1",
            "T|class|1",
            "T|pclass|1",
            "T|pclass_other|0",
            "T|q_w|0",
        ],
    );
}

#[test]
fn identical_package_class_bodies_keep_distinct_declaration_identity() {
    let source = r#"
package p; class C; endclass class G#(int N=1); endclass endpackage
package q; class C; endclass class G#(int N=1); endclass endpackage
class db#(type T=int);
  static bit hit;
  static function void put();hit=1;endfunction
  static function bit has();return hit;endfunction
endclass
module top; initial begin
  db#(p::C)::put(); db#(p::G#(3))::put();
  $display("T|classes|%0d|%0d",db#(p::C)::has(),db#(q::C)::has());
  $display("T|generic|%0d|%0d|%0d",db#(p::G#(3))::has(),db#(q::G#(3))::has(),db#(p::G#(4))::has());
end endmodule
"#;
    Fixture::new(&[("input.sv", source)])
        .check_all_paths(&["input.sv"], &["T|classes|1|0", "T|generic|1|0|0"]);
}

#[test]
fn separate_enum_declarations_with_identical_file_offsets_do_not_share_statics() {
    // The enum AST, including byte spans, is identical in the two files.
    // They remain distinct nominal types; only real imported aliases match.
    let package = "package p; typedef enum int { A=0,B=1 } E; endpackage\n";
    let local = "           typedef enum int { A=0,B=1 } E;\n";
    assert_eq!(package.find("enum"), local.find("enum"));
    let top = format!(
        r#"{local}
class db#(type T=int);
 static bit hit;
 static function void put();hit=1;endfunction
 static function bit has();return hit;endfunction
endclass
module top; initial begin
 db#(p::E)::put();
 $display("T|nominal|%0d|%0d",db#(p::E)::has(),db#(E)::has());
end endmodule
"#
    );
    Fixture::new(&[("p.sv", package), ("local.sv", &top)])
        .check_all_paths(&["p.sv", "local.sv"], &["T|nominal|1|0"]);
}

/// §6.20.3, §8.25, §23.9: the packed ranges sized by `$bits` of a type of the
/// class have the size of each specialization in a compiled image too.
#[test]
fn class_type_ranges_survive_artifact_loading() {
    let src = include_str!("class_type_param_bits_range_scopes.sv");
    Fixture::new(&[("input.sv", src)]).check_all_paths(
        &["input.sv"],
        &[
            "T|pa, 12 fff 7fff",
            "T|pb, 12 1fff 3ffff",
            "T|pa, default f 7f",
            "T|pb, default 1f 3ff",
            "T|instance, 12 15 36 16 7fff fffffffff ffff",
            "T|instance, default 7 12 16 7f fff ffff",
            "T|instance, 12 17 60 16 1ffff fffffffffffffff ffff",
            "T|instance, default 9 20 16 1ff fffff ffff",
        ],
    );
}

/// §8.23, §27.4: and so have the genvars in the arguments of a class.
#[test]
fn genvar_class_arguments_survive_artifact_loading() {
    let src = include_str!("class_type_param_bits_outer_genvars.sv");
    Fixture::new(&[("input.sv", src)]).check_all_paths(
        &["input.sv"],
        &[
            "T|plain 8 ff",
            "T|sum 28 fffffff",
            "T|queue 8 ff",
            "T|row 8 ff",
            "T|plain 9 1ff",
            "T|sum 29 1fffffff",
            "T|queue 9 1ff",
            "T|row 9 1ff",
            "T|localparam 23 7fffff",
            "T|hidden 9 1ff",
            "T|hidden 9 1ff",
            "T|plain 8 ff",
            "T|sum 48 00ffffffffff",
            "T|queue 8 ff",
            "T|row 8 ff",
            "T|plain 9 1ff",
            "T|sum 49 000ffffffffff",
            "T|queue 9 1ff",
            "T|row 9 1ff",
            "T|localparam 23 7fffff",
            "T|hidden 9 1ff",
            "T|hidden 9 1ff",
            "T|both 5 1f",
            "T|call 5 1f",
            "T|first 1 1",
            "T|both 6 3f",
            "T|call 6 3f",
            "T|first 1 1",
            "T|both 9 1ff",
            "T|call 9 1ff",
            "T|first 2 3",
            "T|both 10 3ff",
            "T|call 10 3ff",
            "T|first 2 3",
            "T|down 6 3f",
            "T|down 5 1f",
            "T|down 4 f",
        ],
    );
}

/// §8.25, §26.3: two files with a class `cfg` at the same place, whose ranges
/// read another typedef at the same place.
#[test]
fn class_type_ranges_of_equal_places_in_two_files() {
    let file = |package: &str, used: &str| {
        format!(
            "package {package};
  class cfg #(int W = 4);
    typedef logic [W-1:0] a_t;
    typedef logic [W+0:0] b_t;
    logic [$bits({used})-1:0] p;
    function void go();
      p = '1;
      $display(\"T|{package} %0d %h\", W, p);
    endfunction
  endclass
endpackage
"
        )
    };
    let top = "module top;
  pa::cfg #(12) a;
  pb::cfg #(12) b;
  pa::cfg #() c;
  pb::cfg #() d;
  initial begin
    a = new;
    b = new;
    c = new;
    d = new;
    a.go();
    b.go();
    c.go();
    d.go();
  end
endmodule
";
    let (a, b) = (file("pa", "a_t"), file("pb", "b_t"));
    Fixture::new(&[("a.sv", &a), ("b.sv", &b), ("top.sv", top)]).check_all_paths(
        &["a.sv", "b.sv", "top.sv"],
        &["T|pa 12 fff", "T|pb 12 1fff", "T|pa 4 f", "T|pb 4 1f"],
    );
}

/// §6.23, §8.25: a constant sizes a class argument also where another file has a `typedef`
/// at its place. The size of the type of a variable (`type(v)`) cuts no value.
#[test]
fn class_type_range_beside_a_typedef_of_another_file() {
    let top = "package sizes;
  localparam signed [7:0] N = 9;
endpackage
class holder #(type T = logic [2:0]);
  T v;
  function int keeps(int n);
    logic [63:0] a;
    a = (64'd1 << n) - 64'd1;
    v = a;
    a = v;
    return $countones(a);
  endfunction
endclass
module top;
  logic [5:0] six;
  typedef type(six) six_t;
  class c;
    holder #(logic [sizes::N-1:0]) h = new;
    holder #(logic [$bits(six_t)-1:0]) t = new;
  endclass
  c x = new;
  initial $display(\"T|%0d %0d\", x.h.keeps(20), x.t.keeps(6));
endmodule
";
    let place = top.find("signed").unwrap();
    let other = format!("{:place$}typedef logic [3:0] other_t;\n", "");
    Fixture::new(&[("top.sv", top), ("other.sv", &other)])
        .check_all_paths(&["top.sv", "other.sv"], &["T|9 6"]);
}
