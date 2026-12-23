//! §20.7, §23.6: an array query of an unpacked array in another instance
//! (`$size(top.u.mem)`) is a constant of the design. The bytecode compiler
//! folded only a plain name, so a testbench loop that clears a memory of the
//! design (`for (int i = 0; i < $size(top.u.mem); i++) top.u.mem[i] = 0;`)
//! ran on the interpreter, some 60 times slower than with a literal bound.
//! Verilator 5.046 agrees on the values.

use std::process::Command;

/// The lines the design `src` prints with a `T|` prefix under the top modules
/// `tops`, and what the process-loop compiler reported.
fn run(tag: &str, tops: &[&str], src: &str) -> (Vec<String>, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("xezim_aqdn_{}_{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    let file = dir.join("t.sv");
    std::fs::write(&file, src).expect("write the design");
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .arg("--no-cache")
        .args(tops.iter().flat_map(|top| ["-s", *top]))
        .arg(&file)
        .env("XEZIM_PROC_LOOP_STATS", "1")
        .output()
        .expect("run xezim");
    let _ = std::fs::remove_dir_all(&dir);
    let lines = |bytes: &[u8], prefix: &str| -> Vec<String> {
        String::from_utf8_lossy(bytes)
            .lines()
            .filter(|l| l.starts_with(prefix))
            .map(str::to_string)
            .collect()
    };
    (lines(&out.stdout, "T|"), lines(&out.stderr, "[PROC-LOOP]"))
}

/// The loops compile: bounds named from the top module, from the enclosing
/// module, and in a generate block, with one top module and with two.
#[test]
fn loops_bounded_by_the_size_of_another_instances_array_compile() {
    let src = r#"
module ram #(parameter int D = 4) (); logic [7:0] mem [D]; endmodule
module mid #(parameter int D = 3) ();
  ram #(.D(D)) u ();
  initial begin
    for (int i = 0; i < $size(u.mem); i++) u.mem[i] = 8'(i + D);
    #1 $display("T|m %p", u.mem);
  end
endmodule
module top;
  ram #(.D(5)) u (); mid #(.D(2)) m ();
  if (1) begin : g
    ram #(.D(6)) v ();
    initial for (int i = $low(v.mem); i <= $high(v.mem); i++) v.mem[i] = 8'(i);
  end
  initial begin
    for (int i = 0; i < $size(top.u.mem); i++) top.u.mem[i] = 8'(2 * i);
    #2 $display("T|t %p", u.mem);
    $display("T|g %p", g.v.mem);
  end
endmodule
module other; int x; initial x = 1; endmodule
"#;
    for (tag, tops) in [("one", &["top"][..]), ("two", &["top", "other"][..])] {
        let (out, loops) = run(tag, tops, src);
        assert_eq!(
            out,
            [
                "T|m '{'h2, 'h3}",
                "T|t '{'h0, 'h2, 'h4, 'h6, 'h8}",
                "T|g '{'h0, 'h1, 'h2, 'h3, 'h4, 'h5}",
            ],
            "{tag}"
        );
        assert_eq!(loops.len(), 3, "{tag}: {loops:?}");
        assert!(
            loops.iter().all(|l| l.contains("compiled=true")),
            "{tag}: {loops:?}"
        );
    }
}

/// Every query, of ascending, descending, negative and multi-dimensional
/// ranges sized by the parameters of the instance that declares them.
#[test]
fn queries_of_another_instances_array_give_its_own_ranges() {
    let (out, _) = run(
        "ranges",
        &["top"],
        r#"
module leaf #(parameter int D = 6, W = 8) ();
  logic [W-1:0] mem [D]; logic [0:W-1] dsc [9:2]; logic [W-1:0] neg [-3:-1];
  logic [1:0][W-1:0] three [2][D][4:1]; logic [7:0] dyn []; logic [7:0] que [$];
  initial begin dyn = new[D + 3]; que = {8'd1, 8'd2, 8'd3}; end
endmodule
`define ALL(x) $size(x), $left(x), $right(x), $low(x), $high(x), $increment(x), $unpacked_dimensions(x)
module mid #(parameter int D = 3) (input int k);
  leaf #(.D(D), .W(4)) u ();
  int n, hi, c, f;
  assign n = $size(u.mem) + k;
  assign hi = $high(u.three, 2) + k;
  always_comb begin c = k; for (int i = 0; i < $size(u.mem); i++) c++; end
  function automatic int sum(int s); sum = 0; for (int i = 0; i < $size(u.mem); i++) sum += s; endfunction
  always_comb f = sum(2 + k);
  initial begin
    #1 $display("T|%0d mem %0d %0d %0d %0d %0d %0d %0d", D, `ALL(u.mem));
    $display("T|%0d dsc %0d %0d %0d %0d %0d %0d %0d", D, `ALL(u.dsc));
    $display("T|%0d neg %0d %0d %0d %0d %0d %0d %0d", D, `ALL(u.neg));
    $display("T|%0d dim %0d %0d %0d %0d %0d", D, $size(u.three, 2), $left(u.three, 3), $right(u.three, 3), $size(u.three, 4), $size(u.three, 5));
    $display("T|%0d run %0d %0d", D, $size(u.dyn), $size(u.que));
    $display("T|%0d use %0d %0d %0d %0d", D, n, hi, c, f);
  end
endmodule
module top;
  leaf #(.D(10)) u (); mid #(.D(7)) m1 (0);
  initial begin
    #2 $display("T|top %0d %0d %0d %0d", $size(u.mem), $size(top.u.mem), $size(m1.u.mem), $size(top.m1.u.mem));
  end
endmodule
"#,
    );
    assert_eq!(
        out,
        [
            "T|7 mem 7 0 6 0 6 -1 1",
            "T|7 dsc 8 9 2 2 9 1 1",
            "T|7 neg 3 -3 -1 -3 -1 -1 1",
            "T|7 dim 7 4 1 2 4",
            "T|7 run 10 3",
            "T|7 use 7 6 7 14",
            "T|top 10 10 7 7",
        ]
    );
}

/// §23.8: the first name of the dotted name is looked up from the inside
/// out. A variable, a handle or an interface port of that name is not the
/// instance of the same name further out.
#[test]
fn a_nearer_variable_or_port_hides_an_outer_instance() {
    let (out, _) = run(
        "hides",
        &["top"],
        r#"
interface ifc #(parameter int N = 4) (); logic [7:0] mem [N]; endinterface
module leaf #(parameter int D = 6) (); logic [7:0] mem [D]; endmodule
class K; logic [7:0] mem [3]; endclass
`define COUNT(x) n = 0; for (int i = 0; i < $size(x); i++) n++;
module inner;
  typedef struct { logic [7:0] mem [2]; } s_t;
  s_t a; K b = new; virtual ifc #(.N(8)) c; ifc #(.N(8)) ci (); leaf #(.D(9)) f ();
  int n;
  initial begin
    c = ci;
    #1 `COUNT(a.mem) $display("T|a %0d", n);
    `COUNT(b.mem) $display("T|b %0d", n);
    `COUNT(c.mem) $display("T|c %0d", n);
    `COUNT(f.mem) $display("T|f %0d", n);
    begin s_t d; `COUNT(d.mem) $display("T|d %0d", n); end
  end
endmodule
module port (ifc p, ifc q);
  int n;
  initial begin
    #2 `COUNT(p.mem) $display("T|p %0d", n);
    `COUNT(q.mem) $display("T|q %0d", n);
  end
endmodule
module top;
  leaf #(.D(11)) a (); leaf #(.D(12)) b (); leaf #(.D(13)) c (); leaf #(.D(14)) d (); leaf #(.D(15)) f ();
  inner i (); ifc #(.N(5)) p (); ifc #(.N(6)) q ();
  port x (.p(q), .q(p));
endmodule
"#,
    );
    assert_eq!(
        out,
        [
            "T|a 2", "T|b 3", "T|c 8", "T|f 9", "T|d 2", "T|p 6", "T|q 5"
        ]
    );
}

/// §23.9, §26.3: a variable of a block, of a process or of a package hides an
/// instance of the same name too, and only inside its own scope.
#[test]
fn a_local_or_package_variable_hides_an_outer_instance() {
    let src = r#"
package p;
  typedef struct { int mem [3]; int k; } st;
  st u, w;
  function automatic int pf(int x); return $size(u.mem) + x; endfunction
  function automatic int pg(int x);
    int s; s = x; for (int i = 0; i < $size(w.mem); i++) s += 1; return s;
  endfunction
endpackage
module child; int mem [8]; endmodule
module sub(input int n, output int o); assign o = p::pf(n) + 100 * p::pg(n); endmodule
module top;
  import p::st;
  logic clk = 0; child u (); child w (); int n = 0, o;
  sub s (.n(n), .o(o));
  int c1, c2, c3, c4, c5;
  always @(posedge clk) begin
    st u;
    n <= n + 1;
    c1 = 0; for (int i = 0; i < $size(u.mem); i++) c1 += 1;
    begin : inner st w; w.k = 1; c2 = $size(w.mem); end
    c3 = $size(w.mem);
  end
  initial begin
    static st u;
    #3 c4 = 0; for (int i = 0; i < $size(u.mem); i++) c4++;
    c5 = $high(u.mem);
  end
  initial begin
    repeat (4) begin #1 clk = 1; #1 clk = 0; end
    #1 $display("T|%0d %0d %0d %0d %0d %0d", o, c1, c2, c3, c4, c5);
    $display("T|%0d %0d", $size(u.mem), $size(top.u.mem));
  end
endmodule
module other; int x; initial x = 1; endmodule
"#;
    for (tag, tops) in [("hide1", &["top"][..]), ("hide2", &["top", "other"][..])] {
        let (out, _) = run(tag, tops, src);
        assert_eq!(out, ["T|707 3 3 8 3 2", "T|8 8"], "{tag}");
    }
}
