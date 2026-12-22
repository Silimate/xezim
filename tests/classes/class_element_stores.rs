//! IEEE 1800-2023 §7.4.5, §7.8.6, §7.10.1, §8.4, §8.11, §11.5.1: a store into
//! an element of a class array property, or into bits of one, reaches the
//! object whatever names it (`p`, `this.p`, `h.p`, `a.b.p`, `arr[i].p`,
//! `C::p`) and whatever writes it: a bit select, a concatenation (§11.4.12),
//! a mailbox (§15.4), `$sscanf` (§21.3.4.3) or a nonblocking assignment
//! (§10.4.2). Expected values are the reference simulator's, except for x and
//! z, unknown and out-of-range indices and nonblocking stores into a class
//! property, where they are the standard's.

use std::path::PathBuf;
use std::process::Command;

fn t_lines(src: &str) -> Vec<String> {
    xezim::simulate(src, 1000)
        .expect("simulate failed")
        .output
        .iter()
        .map(|o| o.message.clone())
        .filter(|m| m.starts_with("T|"))
        .collect()
}

/// The issue's shapes: a bit of an element through a handle or `this`.
#[test]
fn bit_store_reaches_the_element_through_any_receiver() {
    let src = r#"
class C;
  logic [15:0] f [4]; bit [7:0] d []; logic [7:0] q [$]; logic [7:0] a [int];
  logic [7:0] g [2][3];
  function new();
    foreach (f[i]) f[i] = 0;
    d = new[2]; q = {8'h0, 8'h0}; a[-5] = 0; foreach (g[i, j]) g[i][j] = 0;
  endfunction
  function void bare(int r, int b);
    f[r][b] = 1; d[r][b] = 1; q[r][b] = 1; a[-5][b] = 1; g[r][2][b] = 1;
  endfunction
  function void ths(int r, int b);
    this.f[r][b] = 1; this.d[r][b] = 1; this.q[r][b] = 1; this.a[-5][b] = 1;
    this.g[r][2][b] = 1;
  endfunction
  function void show(string t);
    $display("T|%s %h %h %h %h %h", t, f[1], d[1], q[1], a[-5], g[1][2]);
  endfunction
endclass
class D extends C;
  function void sup(int r, int b); super.f[r][b] = 1; this.q[r][b] = 1; endfunction
endclass
class N; C c; function new(); c = new; endfunction
  function void in(int r, int b); c.f[r][b] = 1; this.c.q[r][b] = 1; endfunction
endclass
module top;
  C s, ha [2]; N n; D e; int i = 1, b = 3;
  initial begin
    s = new; s.bare(1, 3); s.show("bare");
    s = new; s.ths(1, 3); s.show("this");
    s = new;
    s.f[1][3] = 1; s.d[i][b] = 1; s.q[1][3] = 1; s.a[-5][3] = 1; s.g[i][2][3] = 1;
    s.show("hand");
    n = new;
    n.c.f[1][3] = 1; n.c.d[1][3] = 1; n.c.q[i][b] = 1; n.c.a[-5][3] = 1; n.c.g[1][2][3] = 1;
    n.c.show("nest"); n.in(1, 0); n.c.show("in");
    ha[1] = new;
    ha[1].f[1][3] = 1; ha[i].d[1][3] = 1; ha[1].q[1][b] = 1; ha[1].a[-5][3] = 1;
    ha[1].g[1][2][3] = 1; ha[1].show("elem");
    e = new; e.sup(1, 2); e.f[1][15] = 1; e.show("inh");
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|bare 0008 08 08 08 08",
            "T|this 0008 08 08 08 08",
            "T|hand 0008 08 08 08 08",
            "T|nest 0008 08 08 08 08",
            "T|in 0009 08 09 08 08",
            "T|elem 0008 08 08 08 08",
            "T|inh 8004 00 04 00 00",
        ]
    );
}

/// §7.4.1, §7.2.1: the bit is the one the element's declared range labels.
#[test]
fn bit_store_follows_the_element_type() {
    let src = r#"
typedef enum logic [3:0] {A = 0, B = 9} en_t;
typedef struct packed { logic [3:0] hi; logic [1:0][3:0] lo; } st_t;
class C;
  logic [0:7] asc [2]; logic [15:8] off [2]; byte sg [2]; integer it [2];
  logic [99:0] w [2]; en_t en [2]; st_t st [2]; logic [3:0][7:0] mp [2]; bit [7:0] dn [3:1];
  function new();
    foreach (asc[i]) begin asc[i] = 0; off[i] = 0; sg[i] = 0; it[i] = 0; w[i] = 0;
      en[i] = A; st[i] = 0; mp[i] = 0; end
  endfunction
  task go();
    this.asc[1][0] = 1; this.asc[1][5:6] = '1; this.off[1][8] = 1; this.off[1][15] = 1;
    this.sg[1][7] = 1; this.it[1][31] = 1; this.w[1][99] = 1; this.w[1][70 +: 4] = 4'h9;
    this.en[1][3] = 1; this.en[1][0] = 1; this.st[1].hi[3] = 1; this.st[1].lo[1][0] = 1;
    this.mp[1][2] = 8'h5a; this.mp[1][3][7] = 1; this.dn[3][1] = 1; this.dn[1][0] = 1;
  endtask
endclass
module top;
  C c;
  initial begin
    c = new; c.go();
    $display("T|%h %h %0d %0d", c.asc[1], c.off[1], c.sg[1], c.it[1]);
    $display("T|%h %s %h %h", c.w[1], c.en[1].name(), c.st[1], c.mp[1]);
    $display("T|%h %h %h %h", c.dn[3], c.dn[2], c.dn[1], c.asc[0]);
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|86 81 -128 -2147483648",
            "T|8000002400000000000000000 B 810 805a0000",
            "T|02 00 01 00",
        ]
    );
}

/// §11.4.12: each element of a concatenation target takes its own width.
#[test]
fn concatenation_target_gives_each_element_its_width() {
    let src = r#"
class C;
  bit [3:0] p [3]; logic [7:0] q [$]; logic [11:0] a [string]; logic [1:0][3:0] m [2];
  function new(); q = {8'h0, 8'h0}; m[0] = 0; m[1] = 0; endfunction
  function void go(int r);
    {p[0], q[r]} = 12'ha5c; {this.p[r], this.a["k"]} = 16'h7123;
    {this.q[0][3], this.p[2][1:0], this.m[1][0]} = 7'b1_10_0110;
  endfunction
  function void show(string t);
    $display("T|%s %h %h %h %h %h %h %h", t, p[0], p[1], p[2], q[0], q[1], a["k"], m[1]);
  endfunction
endclass
module top;
  C c; C ha [2]; logic [2:0] x;
  initial begin
    c = new; c.go(1); c.show("in");
    {c.p[2], x, c.q[1]} = 15'h7bcd; c.show("hand"); $display("T|x %h", x);
    ha[1] = c; {ha[1].p[0], ha[1].m[1][1]} = 8'h3e; c.show("elem");
    {c.p[0], c.q[0]} <= 12'h9ab; #1 c.show("nba");
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|in a 7 2 08 5c 123 06",
            "T|hand a 7 f 08 cd 123 06",
            "T|x 3",
            "T|elem 3 7 f 08 cd 123 e6",
            "T|nba 9 7 f ab cd 123 e6",
        ]
    );
}

/// §15.4.5-§15.4.8, §21.3.4.3, §13.5: values handed back into an element.
#[test]
fn output_arguments_reach_the_element() {
    let src = r#"
class item; int id; function new(int i); id = i; endfunction endclass
class C;
  item it [3]; logic [15:0] f [3]; string s [2]; real r [2]; int n [int];
  mailbox #(item) mb = new; mailbox #(logic [15:0]) mf = new;
  mailbox #(string) ms = new; mailbox #(real) mr = new;
  task put(output logic [15:0] o); o = 16'hbeef; endtask
  task go(int k); item t; int rc;
    t = new(7); void'(mb.try_put(t)); void'(mb.try_get(it[k])); $display("T|try_get %b", it[k] == t);
    void'(mb.try_put(t)); void'(mb.try_peek(this.it[0])); mb.get(this.it[2]);
    $display("T|peek get %0d %0d", it[0].id, it[2].id);
    void'(mf.try_put(16'h1234)); mf.peek(this.f[k]); mf.get(f[0]); $display("T|vec %h %h", f[k], f[0]);
    void'(ms.try_put("a longer string")); void'(ms.try_get(this.s[k])); $display("T|str %s", s[k]);
    void'(mr.try_put(2.5)); mr.get(this.r[k]); $display("T|real %0.2f", r[k]);
    rc = $sscanf("55 ab word", "%d %h %s", n[5], this.f[2], this.s[0]);
    $display("T|scan %0d %0d %h %s", rc, n[5], f[2], s[0]);
    put(this.f[k]); $display("T|out %h", f[k]);
  endtask
endclass
module top;
  C c; mailbox #(logic [15:0]) mx = new; int rc;
  initial begin
    c = new; c.go(1);
    void'(mx.try_put(16'h4321)); mx.get(c.f[2]); rc = $sscanf("9", "%d", c.n[-1]);
    $display("T|hand %h %0d", c.f[2], c.n[-1]);
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|try_get 1",
            "T|peek get 7 7",
            "T|vec 1234 1234",
            "T|str a longer string",
            "T|real 2.50",
            "T|scan 3 55 00ab word",
            "T|out beef",
            "T|hand 4321 9",
        ]
    );
}

/// §7.4.6, §7.8.6, §11.5.1: a store through an unknown or out-of-range
/// element or bit index writes nothing and adds no associative entry; §7.10.1:
/// `$` is the last element. x and z bits are kept in a 4-state element only.
#[test]
fn invalid_index_writes_nothing() {
    let src = r#"
class C;
  logic [7:0] f [4]; logic [7:0] q [$]; logic [7:0] a [int]; bit [7:0] b [int]; integer ix;
  function new(); foreach (f[i]) f[i] = 0; q = {8'h0, 8'h0}; endfunction
  function void ths();
    this.f[ix][1] = 1; this.f[-1][1] = 1; this.f[4][1] = 1; this.f[1][ix] = 1; this.f[1][8] = 1;
    this.q[2][1] = 1; this.q[ix][1] = 1; this.a[ix][1] = 1; this.a[3][ix] = 1;
    {this.f[ix], this.f[4], this.f[2]} = 24'h123456; {this.a[ix], this.f[3]} = 16'h789a;
  endfunction
endclass
module top;
  C c; integer ix; int rc;
  function void show(string t);
    $display("T|%s %h %h %h %h %0d %h %h %0d %0d", t, c.f[0], c.f[1], c.f[2], c.f[3],
             c.q.size(), c.q[0], c.q[1], c.a.num(), c.b.num());
  endfunction
  initial begin
    c = new; c.ths(); show("this");
    c = new;
    c.f[ix][1] = 1; c.f[-1][1] = 1; c.f[4][1] = 1; c.f[1][ix] = 1; c.f[1][8] = 1; c.f[1][-1] = 1;
    c.q[2][1] = 1; c.q[ix][1] = 1; c.a[ix][1] = 1; c.a[3][ix] = 1; c.b[ix][0] = 1;
    {c.f[ix], c.f[4], c.f[2]} = 24'h123456; {c.a[ix], c.f[3]} = 16'h789a; show("hand");
    rc = $sscanf("11 22", "%h %h", c.a[ix], c.f[0]); show("scan");
    c.q[$][4] = 1; c.q[$-1][5] = 1; {c.q[2], c.f[3]} = 16'h1122; show("last"); $display("T|%h", c.q[2]);
    c.f[0][0] = 1'bx; c.f[0][1] = 1'bz; c.b[1][0] = 1'bx; c.b[1][7] = 1; c.a[1][2] = 1;
    $display("T|%b %b %b", c.f[0], c.b[1], c.a[1]);
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|this 00 00 56 9a 2 00 00 0 0",
            "T|hand 00 00 56 9a 2 00 00 0 0",
            "T|scan 22 00 56 9a 2 00 00 0 0",
            "T|last 22 00 56 22 3 20 10 0 0",
            "T|11",
            "T|001000zx 10000000 xxxxx1xx",
        ]
    );
}

/// §11.4.1, §11.4.2: an index, or a call naming the object, runs once and in
/// source order.
#[test]
fn index_and_receiver_run_once() {
    let src = r#"
class C; logic [7:0] f [4]; logic [7:0] q [$]; logic [7:0] d [][2];
  function new(); foreach (f[i]) f[i] = 0; q = {8'h0, 8'h0, 8'h0}; d = new[2]; endfunction
  function void go(); int i = 0;
    this.f[i++][i++] = 1; {this.f[i++], this.q[i - 1]} = 16'habcd;
    $display("T|this %0d %h %h %h", i, f[0], f[2], q[2]);
  endfunction
endclass
module top;
  C c; int n; string log; C ha [2]; mailbox #(logic [7:0]) mb = new;
  function automatic C get(); n++; return c; endfunction
  function automatic int nx(int k); log = {log, $sformatf("%0d ", k)}; return k; endfunction
  initial begin
    c = new; c.go(); c = new; ha[1] = c;
    ha[nx(1)].f[nx(3)][nx(5)] = 1; {c.f[nx(0)], c.q[nx(2)]} = 16'h1234;
    $display("T|%s%h %h %h", log, c.f[3], c.f[0], c.q[2]);
    get().f[1][6] = 1; $display("T|%0d %h", n, c.f[1]);
    n = 0; {get().f[2]} = 8'h77; $display("T|%0d %h", n, c.f[2]);
    void'(mb.try_put(8'h5a)); n = 0; mb.get(get().d[1][1]); $display("T|%0d %h", n, c.d[1][1]);
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|this 3 02 ab cd",
            "T|1 3 5 0 2 20 12 34",
            "T|1 40",
            "T|1 77",
            "T|1 5a",
        ]
    );
}

/// §9.4.2, §9.4.3: the store wakes a process waiting on the element.
#[test]
fn stored_bit_wakes_a_waiting_process() {
    let src = r#"
class C; logic [7:0] f [4]; logic [7:0] q [$]; logic [7:0] a [int];
  function new(); foreach (f[i]) f[i] = 0; q = {8'h0, 8'h0}; a[1] = 0; endfunction
  task setq(); this.q[1][2] = 1; endtask
endclass
module top;
  C c;
  initial begin
    c = new;
    fork
      begin wait (c.f[1][3]); $display("T|f %0t", $time); end
      begin wait (c.q[1] == 4); $display("T|q %0t", $time); end
      begin wait (c.a[1][0]); $display("T|a %0t", $time); end
      begin wait (c.f[2] == 8'h5a); $display("T|cat %0t", $time); end
    join_none
    #1 c.f[1][3] = 1; #1 c.setq(); #1 c.a[1][0] = 1; #1 {c.f[2], c.f[3]} = 16'h5a00; #1 $finish;
  end
endmodule
"#;
    assert_eq!(t_lines(src), ["T|f 1", "T|q 2", "T|a 3", "T|cat 4"]);
}

/// §8.9, §8.25: static properties, and properties sized by a class parameter.
#[test]
fn static_and_parameterized_properties() {
    let src = r#"
class S; static logic [7:0] f [3]; static logic [7:0] q [$];
  static function void ini(); foreach (f[i]) f[i] = 0; q = {8'h0, 8'h0}; endfunction
  static function void st(); f[1][3] = 1; q[1][3] = 1; {f[0], q[0]} = 16'habcd; endfunction
  function void th(); this.f[1][4] = 1; this.q[1][4] = 1; {this.f[2], this.q[0]} = 16'h1234; endfunction
  static function void show(string t); $display("T|%s %h %h %h %h %h", t, f[0], f[1], f[2], q[0], q[1]); endfunction
endclass
class P #(int N = 8, type E = byte);
  logic [N-1:0] f [2]; E e [2]; static logic [N-1:0] sf [2]; static logic [N-1:0] sq [$];
  function new(); foreach (f[i]) begin f[i] = 0; e[i] = 0; sf[i] = 0; end sq = {0, 0}; endfunction
  function void go(); this.f[1][N-1] = 1; {this.f[0], sf[0]} = 64'h123456789a; this.sf[1][N-2] = 1;
    this.sq[1][1] = 1; this.e[1][2] = 1; {sq[0], this.e[0]} = 64'h13579b; endfunction
  function void show(string t);
    $display("T|%s %h %h %h %h %h %h %h %h", t, f[0], f[1], sf[0], sf[1], sq[0], sq[1], e[0], e[1]);
  endfunction
endclass
class X extends P #(20, shortint); endclass
module top;
  S s; P #() p8; P #(12, int) p12; P #(20, shortint) p20; X x;
  initial begin
    S::ini(); S::st(); S::show("static"); s = new; s.th(); S::show("this");
    S::f[1][0] = 1; S::q[1][0] = 1; {S::f[0], S::f[2]} = 16'h5566; S::show("scope");
    s.f[1][1] = 1; {s.f[0], s.q[1]} = 16'h7788; S::show("hand");
    p8 = new; p8.go(); p8.show("p8"); p12 = new; p12.go(); p12.show("p12"); p20 = new; x = new; x.go(); x.show("x");
    x.f[1][3] = 1; {x.f[0], p20.sf[0]} = 40'habcdef0123; p20.sf[1][3] = 1; x.show("xh"); p12.show("p12");
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|static ab 08 00 cd 08",
            "T|this ab 18 12 34 18",
            "T|scope 55 19 66 34 19",
            "T|hand 77 1b 66 34 88",
            "T|p8 78 80 9a 40 57 02 9b 04",
            "T|p12 567 800 89a 400 000 002 0013579b 00000004",
            "T|x 12345 80000 6789a 40000 00013 00002 579b 0004",
            "T|xh abcde 80008 f0123 40008 00013 00002 579b 0004",
            "T|p12 567 800 89a 400 000 002 0013579b 00000004",
        ]
    );
}

/// §7.4.5, §8.11: a whole element below a dynamic, queue or associative
/// dimension, stored through `this` or an element of an array of handles.
#[test]
fn whole_element_of_a_nested_collection() {
    let src = r#"
class C; logic [7:0] d [][2]; logic [7:0] q [int][$]; logic [7:0] t [][2][2]; string s [][2];
  function new(); d = new[2]; t = new[2]; s = new[2]; repeat (2) q[1].push_back(0);
    foreach (d[i, j]) d[i][j] = 8'h0; endfunction
  function void go();
    this.d[1][1] = 8'h5a; this.d[0][1][3] = 1; this.q[1][1] = 8'ha5; this.q[7][0] = 8'h77;
    this.t[1][0][1] = 8'h3c; this.s[1][0] = "str";
  endfunction
  function void show(string l);
    $display("T|%s %h %h %h %h %h", l, d[1][1], d[0][1], q[1][1], q[7][0], t[1][0][1]);
    $display("T|read %h %h %h", this.d[1][1], this.q[1][1], this.t[1][0][1]);
  endfunction
endclass
module top;
  C c; C ha [2];
  initial begin
    c = new; c.go(); c.show("this");
    ha[1] = new; ha[1].d[1][1] = 8'h5a; ha[1].d[0][1][3] = 1; ha[1].q[1][1] = 8'ha5;
    ha[1].q[7][0] = 8'h77; ha[1].t[1][0][1] = 8'h3c; ha[1].show("elem");
    $display("T|read %h %h %h", ha[1].d[1][1], ha[1].q[1][1], ha[1].t[1][0][1]);
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|this 5a 08 a5 77 3c",
            "T|read 5a a5 3c",
            "T|elem 5a 08 a5 77 3c",
            "T|read 5a a5 3c",
            "T|read 5a a5 3c",
        ]
    );
}

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A compiled method body and the interpreter store the same bits.
#[test]
fn compiled_methods_agree_with_the_interpreter() {
    let src = r#"
class C; logic [7:0] f [4]; logic [7:0] q [$]; logic [7:0] a [int]; logic [7:0] v; logic [7:0] g [2][2];
  function new(); foreach (f[i]) f[i] = 0; q = {8'h0, 8'h0}; foreach (g[i, j]) g[i][j] = 0; endfunction
  function void bits(int r); this.f[r][2] = 1; f[r][3] = 1; this.q[r][r] = 1; this.a[r][0] = 1; this.g[r][0][7] = 1; endfunction
  function void cat(int r); {this.f[0], f[2], v} = 24'h123456; {q[0], this.g[r][1]} = 16'h789a; endfunction
endclass
module top;
  C c;
  initial begin
    c = new; c.a[1] = 0;
    for (int k = 0; k < 1500; k++) begin c.f[1] = 0; c.bits(1); c.cat(1); end
    $display("T|%h %h %h %h %h", c.f[0], c.f[1], c.f[2], c.q[0], c.q[1]);
    $display("T|%h %h %h %h", c.a[1], c.v, c.g[1][0], c.g[1][1]);
  end
endmodule
"#;
    let dir = Dir(std::env::temp_dir().join(format!("xezim-class-elem-{}", std::process::id())));
    std::fs::create_dir_all(&dir.0).unwrap();
    let file = dir.0.join("design.sv");
    std::fs::write(&file, src).unwrap();
    for (key, value) in [
        ("XEZIM_COMPILE_METHODS", "0"),
        ("XEZIM_COMPILE_METHODS", "1"),
        ("XEZIM_JIT", "1"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_xezim"))
            .env(key, value)
            .env("XEZIM_FALLBACK_SITES", "1")
            .args(["--simulate", "--no-cache", "-s", "top"])
            .arg(&file)
            .output()
            .expect("run xezim");
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let got: Vec<&str> = log.lines().filter(|l| l.starts_with("T|")).collect();
        assert_eq!(
            got,
            ["T|12 0c 34 78 02", "T|01 56 80 9a"],
            "{key}={value}:\n{log}"
        );
        assert_eq!(
            log.contains("runs-compiled scope=C.bits"),
            (key, value) != ("XEZIM_COMPILE_METHODS", "0"),
            "{key}={value}:\n{log}"
        );
    }
}
