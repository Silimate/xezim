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

/// §8.9, §8.13, §8.25: a class that extends one specialization shares its static
/// arrays, whichever object, method or class name reaches them.
#[test]
fn derived_class_shares_the_static_array_it_inherits() {
    let src = r#"
class P #(int W = 8);
  static logic [W-1:0] s [3]; static logic [W-1:0] m [2][2];
  function void set(int i, int v); s[i] = v; m[1][i % 2] = v; endfunction
  function void ths(int i, int v); this.s[i] = v; this.m[0][i % 2][3:0] = v; endfunction
  static function void sset(int i, int v); s[i] = v; m[0][i % 2] = v; endfunction
  function int get(int i); return s[i]; endfunction
endclass
class E extends P;
  function void eset(int i, int v); s[i] = v; this.m[1][i % 2] = v; super.s[0][0] = 1; endfunction
  function int eget(int i); return s[i]; endfunction
endclass
class F extends P #(12);
  function void fset(int i, int v); s[i] = v; this.m[1][i % 2] = v; super.s[0][11] = 1;
    endfunction
endclass
class F2 extends F; endclass
module top;
  P h = new, h2 = new; E e = new, e2 = new, ea [2]; F f = new; F2 f2 = new; P #(12) g = new;
  initial begin
    ea[1] = e2;
    h.s[0] = 5; h.m[1][0] = 9;
    $display("T|h %h %h %h %h %h", h2.s[0], e.s[0], e2.s[0], ea[1].s[0], e.m[1][0]);
    e.s[1] = 6; e.m[0][1] = 'h1a; ea[1].s[2][5] = 1;
    $display("T|e %h %h %h %h", h.s[1], e2.s[1], h.m[0][1], h.s[2][5]);
    h.set(2, 7); $display("T|set %h %0d %0d %h", e.s[2], e.get(2), e.eget(2), e.m[1][0]);
    e.set(0, 'h108); $display("T|eset %h %0d %h", h.s[0], h.get(0), h.m[1][0]);
    e.ths(1, 'h33); $display("T|ths %h %0d %h", h.s[1], h.get(1), h.m[0][1]);
    e.eset(2, 'h1c4); $display("T|own %h %h %h", h.s[2], h.m[1][0], h.s[0]);
    P#()::s[1] = 'h21; E::s[2] = 'h22; P#(8)::m[0][0] = 'h23; E::m[1][1] = 'h24;
    $display("T|cls %h %h %h %h", e.s[1], h.s[2], e.m[0][0], h.m[1][1]);
    $display("T|rd %h %h %h %h", P#(8)::s[1], E::s[1], P#()::m[1][1], E::m[0][0]);
    E::sset(0, 'h77); $display("T|sset %h %h %h", h.s[0], e.s[0], P#()::m[0][0]);
    f.m[0][0] = 0; f.s[0] = 'h1345; f.m[0][1] = 'h1678; $display("T|f %h %h %h", g.s[0], f2.s[0],
      g.m[0][1]);
    g.s[1] = 'habc; f2.s[1][11:8] = 5; $display("T|g %h %h %h", f.s[1], g.s[1], P#(12)::s[1]);
    f.set(2, 'h1def); f2.fset(1, 'h1321); f.ths(2, 'h2f);
    $display("T|fm %h %h %h %h %h", g.s[0], g.s[1], g.s[2], g.m[0][0], g.m[1][1]);
    {f.s[0], e.s[0]} = 20'habcde; $display("T|cc %h %h", g.s[0], h.s[0]);
    f.s[0] += 'h600; e.s[0]++; $display("T|op %h %h", g.s[0], h.s[0]);
    {P#(12)::s[2], h.s[1]} = 20'h9a87b; $display("T|sp %h %h", f.s[2], e.s[1]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|h 05 05 05 05 09",
            "T|e 06 06 1a 1",
            "T|set 07 7 7 07",
            "T|eset 08 8 08",
            "T|ths 33 51 13",
            "T|own c4 c4 09",
            "T|cls 21 22 23 24",
            "T|rd 21 21 24 23",
            "T|sset 77 77 77",
            "T|f 345 345 678",
            "T|g 5bc 5bc 5bc",
            "T|fm b45 321 02f 00f 321",
            "T|cc abc de",
            "T|op 0bc df",
            "T|sp 9a8 7b",
        ]
    );
}

/// §8.13, §8.25: the same below several levels of inheritance, and for a base
/// from a package whose specialization no object names.
#[test]
fn static_array_of_a_deeper_base_is_shared() {
    let src = r#"
class B #(int N = 2, type T = byte);
  static T a [N]; static int k [3]; static logic [N-1:0] z [2][2][2];
  function void w(int i, T v); a[i] = v; k[i]++; endfunction
endclass
class L extends B #(5, shortint); endclass
class L2 extends L;
  static function int sr(int i); return a[i]; endfunction
  static function void sw(int i, int v); a[i] = v; endfunction
endclass
class R #(int Y = 9) extends L; function void rw(int i, int v); a[i] = v; endfunction endclass
package pk;
  class PB #(int W = 4); static bit [W-1:0] t [2]; endclass
  class PE extends PB #(10); endclass
endpackage
module top;
  import pk::*;
  L l = new; L2 l2 = new; R #(1) r = new; R #(2) r2 = new; B #(5, shortint) b = new; B b0 = new;
  PE pe = new; PB #(10) pb = new; int sum = 0;
  initial begin
    foreach (l.a[i]) b.a[i] = 0; foreach (l.k[i]) l.k[i] = 0; foreach (b0.k[i]) b0.k[i] = 0;
    l.a[4] = -5; $display("T|a %0d %0d %0d %0d", l2.a[4], r.a[4], r2.a[4], b.a[4]);
    l2.w(2, 70000); r.rw(3, 33); L2::sw(1, 9);
    $display("T|b %0d %0d %0d %0d", b.a[2], l.a[3], L2::sr(3), r2.a[1]);
    $display("T|k %0d %0d %0d", b.k[2], l2.k[2], b0.k[2]);
    r2.z[1][0][1] = 'h7a; $display("T|z %h %h", l.z[1][0][1], b.z[1][0][1]);
    $display("T|s %0d %0d", $size(l.a), $size(b0.a));
    foreach (l2.a[i]) sum += l2.a[i];
    l.a[5] = 1; l.a[-1] = 1; $display("T|f %0d %0d %0d", sum, b.a[0], b.a[4]);
    pe.t[1] = 'h1fff; $display("T|p %h %h", pb.t[1], pe.t[1]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|a -5 -5 -5 -5",
            "T|b 4464 33 33 9",
            "T|k 1 1 0",
            "T|z 1a 1a",
            "T|s 5 2",
            "T|f 4501 0 -5",
            "T|p 3ff 3ff",
        ]
    );
}

/// §8.9, §23.9: a class declared in a module has its statics per instance
/// (values from the standard: the reference simulator cannot build this).
#[test]
fn module_class_static_array_is_per_instance() {
    let src = r#"
module sub #(int ID = 0, int N = 4);
  class P #(int W = 6); static logic [W-1:0] v [2]; endclass
  class E extends P #(9); endclass
  class F extends P #(N); endclass
  E e; P #(9) p; F f; P #(N) g;
  initial begin
    E::v[1] = 16'hfffe;
    #(ID) e = new; p = new; f = new; g = new; e.v[0] = 100 + ID; p.v[1] -= ID;
    f.v[0] = 16'hffff; g.v[1] = 16'hfffe;
    #10 $display("T|%0d %0d %0d %0d %0d", ID, e.v[0], p.v[0], e.v[1], p.v[1]);
    $display("T|%0d %b %b", ID, g.v[0], f.v[1]);
  end
endmodule
module top; sub #(1, 5) s1(); sub #(2, 11) s2(); endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|1 101 101 509 509",
            "T|1 11111 11110",
            "T|2 102 102 508 508",
            "T|2 11111111111 11111111110",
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

/// §10.7, §6.3.1: a whole element below a dynamic dimension takes the declared
/// width, sign and state count; a string, real or handle keeps its value.
#[test]
fn element_of_a_nested_collection_takes_its_type() {
    let src = r#"
typedef struct packed { logic [3:0] a; logic [3:0] b; } st_t;
class I; int v = 3; endclass
class C #(type T = logic [7:0]);
  logic [7:0] d [][2]; logic signed [6:0] h [][2]; bit [3:0] b [][2]; st_t p [][2];
  logic [3:0] e [][2][2]; byte g [][2][2]; T t [][2];
  real r [][2]; I i [][2]; string ns [][2][2]; real nr [][2][2];
  function new();
    d = new[2]; h = new[2]; b = new[2]; p = new[2]; e = new[2]; g = new[2]; t = new[2];
    r = new[2]; i = new[2]; ns = new[2]; nr = new[2];
  endfunction
  function void bare(); d[0][1] = 16'h1234; h[0][1] = 16'h12f4; b[0][1] = 6'b11xx11;
    p[1][0] = 12'habc;
    e[1][0][1] = 8'h5a; g[1][1][0] = 12'h1fe; t[1][1] = 24'h123456; endfunction
  function void ths(); this.d[0][1] = 16'h1234; this.h[0][1] = 16'h12f4; this.b[0][1] = 6'b11xx11;
    this.p[1][0] = 12'habc; this.e[1][0][1] = 8'h5a; this.g[1][1][0] = 12'h1fe;
    this.t[1][1] = 24'h123456; endfunction
  function void keep(string x, real y, I z); this.r[1][1] = y; this.i[1][1] = z;
    this.ns[1][0][1] = x; this.nr[1][0][1] = y; endfunction
  function void show(string x); $display("T|%s %h %h %b %h %h %h %h | %0d %0d %0d", x, d[0][1],
    h[0][1],
    b[0][1], p[1][0], e[1][0][1], g[1][1][0], t[1][1], h[0][1], h[0][1] + 1, g[1][1][0]);
      endfunction
endclass
module top;
  C c, a [2]; C #(logic [15:0]) w; I o; int k = 1;
  initial begin
    c = new; c.bare(); c.show("bare"); c = new; c.ths(); c.show("this");
    c = new; c.d[0][1] = 16'h1234; c.h[0][1] = 16'h12f4; c.b[0][1] = 6'b11xx11;
      c.p[k][0] = 12'habc;
    c.e[1][0][k] = 8'h5a; c.g[1][1][0] = 12'h1fe; c.t[1][1] = 24'h123456; c.show("hand");
    c = new; a[1] = c; a[1].d[0][1] = 16'h1234; a[1].h[0][1] = 16'h12f4; a[k].b[0][1] = 6'b11xx11;
    a[1].p[1][0] = 12'habc; a[k].e[1][0][1] = 8'h5a; a[1].g[1][1][0] = 12'h1fe;
    a[1].t[1][1] = 24'h123456; c.show("arr");
    w = new; w.ths(); $display("T|w %h", w.t[1][1]); w.t[1][1] = 24'habcdef; $display("T|w %h",
      w.t[1][1]);
    c.h[1][1] = -3; c.d[1][1] = -3; c.e[0][1][1] = '1; c.d[1][0] = 2.6; c.e[0][0][0] = 2.6;
    c.d[0][1] += 16'h1f0; c.e[1][0][1]++;
    $display("T|v %0d %h %h %h %h %h %h", c.h[1][1], c.d[1][1], c.e[0][1][1], c.d[1][0],
      c.e[0][0][0], c.d[0][1], c.e[1][0][1]);
    o = new; c.keep("hello", 2.5, o);
    $display("T|k %0.2f %0d %s %0.2f", c.r[1][1], c.i[1][1].v, c.ns[1][0][1], c.nr[1][0][1]);
    a[1].r[0][1] = 3; c.i[0][0] = o; a[1].ns[1][1][1] = "three"; a[1].nr[1][1][1] = 7;
    $display("T|k %0.2f %0d %s %0.2f", c.r[0][1], c.i[0][0].v, c.ns[1][1][1], c.nr[1][1][1]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|bare 34 74 0011 bc a fe 56 | -12 -11 -2",
            "T|this 34 74 0011 bc a fe 56 | -12 -11 -2",
            "T|hand 34 74 0011 bc a fe 56 | -12 -11 -2",
            "T|arr 34 74 0011 bc a fe 56 | -12 -11 -2",
            "T|w 3456",
            "T|w cdef",
            "T|v -3 fd f 03 3 24 b",
            "T|k 2.50 3 hello 2.50",
            "T|k 3.00 3 three 7.00",
        ]
    );
}

/// §7.6, §8.9, §8.23, §8.25: a whole static array of a parameterized class is
/// the store its elements use, whatever names it: a handle, a derived class,
/// `this`, `super`, a bare name, `P#(..)::s` or a typedef.
#[test]
fn whole_static_array_of_a_specialization() {
    let src = r#"
typedef logic [11:0] a3_t [3];
class P #(int W = 8);
  static logic [W-1:0] s [3];
  function void bare(logic [W-1:0] v [3]); s = v; endfunction
  function void ths(logic [W-1:0] v [3]); this.s = v; endfunction
  static function void stat(logic [W-1:0] v [3]); s = v; endfunction
  function void get(output logic [W-1:0] v [3]); v = s; endfunction
endclass
class E extends P #(12);
  function void inh(a3_t v); s = v; endfunction
  function a3_t sup(); return super.s; endfunction
endclass
class H; E e; E a [2]; function new(); e = new; a[1] = e; endfunction endclass
class N; static logic [11:0] s [3]; endclass
module top;
  typedef P #(12) alias_t;
  P n; P #(12) p; E e; H h; N c; a3_t a, b; logic [7:0] a8 [3];
  function automatic void show(string l);
    b = p.s;
    $display("T|%s %h %h %h | %h %h %h", l, p.s[0], p.s[1], p.s[2], b[0], b[1], b[2]);
  endfunction
  initial begin
    n = new; p = new; e = new; h = new; c = new;
    a8 = '{8'h11, 8'h12, 8'h13}; n.s = a8;
    a = '{12'h801, 12'h802, 12'h803}; p.s = a; show("handle");
    a[0]++; e.s = a; show("derived");
    a[0]++; h.e.s = a; show("nested");
    a[0]++; h.a[1].s = a; show("element");
    a[0]++; P#(12)::s = a; show("scope");
    a[0]++; alias_t::s = a; show("typedef");
    a[0]++; p.bare(a); show("bare");
    a[0]++; e.ths(a); show("this");
    a[0]++; e.inh(a); show("inherited");
    a[0]++; P#(12)::stat(a); show("static");
    a = P#(12)::s; $display("T|read %h", a[0]); a = alias_t::s; $display("T|read %h", a[0]);
    a = e.sup(); $display("T|read %h", a[0]); a = h.a[1].s; $display("T|read %h", a[0]);
    p.s[0] = 5; p.get(a); $display("T|read %h %h", a[0], a[2]);
    a8 = n.s; $display("T|other %h %h %h", a8[0], a8[1], a8[2]);
    c.s = a; b = N::s; $display("T|plain %h %h %h", b[0], c.s[1], b[2]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|handle 801 802 803 | 801 802 803",
            "T|derived 802 802 803 | 802 802 803",
            "T|nested 803 802 803 | 803 802 803",
            "T|element 804 802 803 | 804 802 803",
            "T|scope 805 802 803 | 805 802 803",
            "T|typedef 806 802 803 | 806 802 803",
            "T|bare 807 802 803 | 807 802 803",
            "T|this 808 802 803 | 808 802 803",
            "T|inherited 809 802 803 | 809 802 803",
            "T|static 80a 802 803 | 80a 802 803",
            "T|read 80a",
            "T|read 80a",
            "T|read 80a",
            "T|read 80a",
            "T|read 005 803",
            "T|other 11 12 13",
            "T|plain 005 802 803",
        ]
    );
}

/// §7.4.5, §7.6, §8.25: so are a static array of several dimensions and a row
/// of it.
#[test]
fn two_dimensional_static_array_and_its_rows() {
    let src = r#"
class P #(int W = 8);
  static logic [W-1:0] m [2][3]; static logic [W-1:0] n [2][2][2];
  function void put(logic [W-1:0] v [2][3]); m = v; endfunction
  function void row(logic [W-1:0] v [3]); this.m[0] = v; endfunction
  function void sh(string l); $display("T|%s %h %h %h %h %h %h", l, m[0][0], m[0][1], m[0][2],
    m[1][0], m[1][1], m[1][2]); endfunction
endclass
class E extends P #(12); endclass
module top;
  P g; P #(12) p; E e; logic [11:0] a [2][3]; logic [11:0] r [3]; logic [11:0] n [2][2][2];
  int k = 1;
  initial begin
    g = new; p = new; e = new; foreach (g.m[i, j]) g.m[i][j] = 0;
    a = '{'{12'h111, 12'h222, 12'h333}, '{12'h444, 12'h555, 12'h666}};
    r = '{12'h701, 12'h702, 12'h703};
    p.m = a; p.sh("whole"); a[0][0] = 1; e.m = a; p.sh("derived");
    a[0][0] = 2; P#(12)::m = a; p.sh("scope"); a[0][0] = 3; e.put(a); p.sh("bare");
    p.m[1] = r; e.sh("row"); p.row(r); e.sh("this"); r[0] = 4; P#(12)::m[k] = r; p.sh("scope");
    e.m[1][1] = 5; a = p.m; r = e.m[1];
    $display("T|read %h %h %h | %h %h %h", a[0][2], a[1][0], a[1][1], r[0], r[1], r[2]);
    r = P#(12)::m[0]; p.m[1] = p.m[0]; $display("T|rows %h %h", r[0], p.m[1][2]);
    foreach (n[i, j, l]) n[i][j][l] = 12'h800 + 4 * i + 2 * j + l;
    e.n = n; n = P#(12)::n; $display("T|3d %h %h", p.n[1][0][1], n[1][1][0]); g.sh("other");
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|whole 111 222 333 444 555 666",
            "T|derived 001 222 333 444 555 666",
            "T|scope 002 222 333 444 555 666",
            "T|bare 003 222 333 444 555 666",
            "T|row 003 222 333 701 702 703",
            "T|this 701 702 703 701 702 703",
            "T|scope 701 702 703 004 702 703",
            "T|read 703 004 005 | 004 005 703",
            "T|rows 701 703",
            "T|3d 805 806",
            "T|other 00 00 00 00 00 00",
        ]
    );
}

/// §21.2.1.7, §8.25: `%p` prints the static array the elements are in, a whole
/// one or a row, and a local array hides a static one of its name (§23.9).
#[test]
fn static_array_displayed_with_p() {
    let src = r#"
class P #(int W = 8, type T = logic [7:0]);
  static logic [W-1:0] s [3]; static logic [W-1:0] m [2][3]; static T t [2];
  function void bare(); $display("T|bare %p %p %p", s, m, m[1]); endfunction
  function void ths(); $display("T|this %p %p %p", this.s, this.m, this.m[1]); endfunction
  function void hidden(); logic [3:0] s [2]; s = '{1, 2}; $display("T|local %p", s); endfunction
endclass
class E extends P #(12, logic [15:0]);
  function void sup(); $display("T|super %p %p", super.s, super.m[0]); endfunction
endclass
class N; static logic [7:0] s [2]; static logic [7:0] m [2][2]; endclass
module top;
  P n; P #(12, logic [15:0]) p; E e; N c;
  initial begin
    n = new; p = new; e = new; c = new;
    foreach (p.s[i]) begin p.s[i] = 12'hf00 + i; n.s[i] = i; end
    foreach (p.m[i, j]) begin p.m[i][j] = 12'ha00 + 16 * i + j; n.m[i][j] = 0; end
    foreach (p.t[i]) p.t[i] = 16'hbeef + i;
    foreach (c.m[i, j]) begin c.s[i] = i; c.m[i][j] = 16 * i + j; end
    $display("T|handle %p %p %p %p", p.s, p.m, p.m[1], p.t);
    $display("T|derived %p %p %p %p", e.s, e.m, e.m[0], e.t);
    $display("T|scope %p %p", P#(12, logic [15:0])::s, P#(12, logic [15:0])::m[1]);
    p.bare(); e.ths(); e.sup(); p.hidden();
    $display("T|other %p", n.s);
    $display("T|plain %p %p %p %p", c.s, c.m, N::m[1], N::s);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|handle '{'hf00, 'hf01, 'hf02} '{'{'ha00, 'ha01, 'ha02}, '{'ha10, 'ha11, 'ha12}} '{'ha10, 'ha11, 'ha12} '{'hbeef, 'hbef0}",
            "T|derived '{'hf00, 'hf01, 'hf02} '{'{'ha00, 'ha01, 'ha02}, '{'ha10, 'ha11, 'ha12}} '{'ha00, 'ha01, 'ha02} '{'hbeef, 'hbef0}",
            "T|scope '{'hf00, 'hf01, 'hf02} '{'ha10, 'ha11, 'ha12}",
            "T|bare '{'hf00, 'hf01, 'hf02} '{'{'ha00, 'ha01, 'ha02}, '{'ha10, 'ha11, 'ha12}} '{'ha10, 'ha11, 'ha12}",
            "T|this '{'hf00, 'hf01, 'hf02} '{'{'ha00, 'ha01, 'ha02}, '{'ha10, 'ha11, 'ha12}} '{'ha10, 'ha11, 'ha12}",
            "T|super '{'hf00, 'hf01, 'hf02} '{'ha00, 'ha01, 'ha02}",
            "T|local '{'h1, 'h2}",
            "T|other '{'h0, 'h1, 'h2}",
            "T|plain '{'h0, 'h1} '{'{'h0, 'h1}, '{'h10, 'h11}} '{'h10, 'h11} '{'h0, 'h1}",
        ]
    );
}

/// §10.9.1, §8.25: an assignment pattern fills a static array of a class, a row
/// of it or an unpacked struct in it, at the element type of the
/// specialization.
#[test]
fn assignment_pattern_on_a_static_array() {
    let src = r#"
typedef struct { int a; logic [7:0] b; } us_t;
class P #(int W = 8, type T = logic [7:0]);
  static logic [W-1:0] s [3]; static logic [W-1:0] d [3:1]; static logic [W-1:0] m [2][3];
  static T t [2]; static us_t u [2];
  function void bare(); s = '{3, 2, 1}; this.d = '{12'hc03, 12'hc02, 12'hc01}; endfunction
endclass
class E extends P #(12, logic [15:0]); endclass
class N; static logic [7:0] s [3]; endclass
module top;
  P g; P #(12, logic [15:0]) p; E e; N c;
  function automatic void show(string l);
    $display("T|%s %h %h %h | %h %h %h", l, p.s[0], p.s[1], p.s[2], p.d[3], p.d[2], p.d[1]);
  endfunction
  initial begin
    g = new; p = new; e = new; c = new; g.s = '{7, 8, 9}; p.d = '{0, 0, 0};
    p.s = '{3{12'hf07}}; show("repeat"); e.s = '{1: 12'h801, default: 12'h802}; show("default");
    P#(12, logic [15:0])::s = '{12'hd01, 12'hd02, 12'hd03}; show("scope");
    e.d = '{12'he03, 12'he02, 12'he01}; show("down"); e.bare(); show("bare");
    p.m = '{'{1, 2, 12'hf03}, '{3{12'hf04}}}; e.m[0] = '{12'hf05, 6, 7};
    $display("T|m %h %h %h %h", p.m[0][0], p.m[0][2], p.m[1][0], p.m[1][2]);
    p.t = '{20'habcde, 1}; $display("T|t %h %h", e.t[0], e.t[1]);
    p.u = '{'{1, 9'h1ff}, '{3, 4}}; e.u[1] = '{5, 6}; p.u[0].a = 7;
    $display("T|u %0d %h %0d %h", e.u[0].a, e.u[0].b, p.u[1].a, p.u[1].b);
    c.s = '{3{8'h07}}; $display("T|plain %h %h %h", c.s[0], c.s[1], N::s[2]);
    $display("T|other %h %h %h", g.s[0], g.s[1], g.s[2]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|repeat f07 f07 f07 | 000 000 000",
            "T|default 802 801 802 | 000 000 000",
            "T|scope d01 d02 d03 | 000 000 000",
            "T|down d01 d02 d03 | e03 e02 e01",
            "T|bare 003 002 001 | c03 c02 c01",
            "T|m f05 007 f04 f04",
            "T|t bcde 0001",
            "T|u 7 ff 5 06",
            "T|plain 07 07 07",
            "T|other 07 08 09",
        ]
    );
}

/// §13.5, §8.25: a static array or a row of it is passed as an input, output,
/// inout or `ref` argument.
#[test]
fn static_array_as_an_argument() {
    let src = r#"
class P #(int W = 8); static logic [W-1:0] s [3]; static logic [W-1:0] m [2][3]; endclass
class E extends P #(12); endclass
module top;
  P g; P #(12) p; E e;
  function automatic int sum(logic [11:0] v [3]); return v[0] + 3 * v[1] + 5 * v[2]; endfunction
  function automatic int sum2(logic [11:0] v [2][3]); return v[0][1] + 3 * v[1][2]; endfunction
  function automatic void put(output logic [11:0] v [3]);
    foreach (v[i]) v[i] = 32'hffff_f800 + i;
  endfunction
  function automatic void inc(inout logic [11:0] v [3]); foreach (v[i]) v[i] += 12'h10; endfunction
  function automatic void refs(ref logic [11:0] v [3]);
    v[1] = 32'hffff_ff7f; $display("T|ref %h", p.s[1]); v[2][0] = 1;
  endfunction
  function automatic void put2(output logic [11:0] v [2][3]);
    foreach (v[i, j]) v[i][j] = 12'h900 + 16 * i + j;
  endfunction
  function automatic void show(string l); $display("T|%s %h %h %h", l, p.s[0], p.s[1], p.s[2]);
  endfunction
  initial begin
    g = new; p = new; e = new; g.s = '{7, 8, 9}; p.s[0] = 12'h801; p.s[1] = 2; p.s[2] = 3;
    $display("T|in %0d %0d %0d", sum(p.s), sum(e.s), sum(P#(12)::s));
    put(e.s); show("out"); inc(P#(12)::s); show("inout"); refs(p.s); show("ref");
    put2(e.m); $display("T|2d %h %h %0d", p.m[0][1], p.m[1][2], sum2(P#(12)::m));
    put(p.m[1]); $display("T|row %h %h %0d", e.m[0][2], e.m[1][2], sum(e.m[1]));
    $display("T|other %h %h %h", g.s[0], g.s[1], g.s[2]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|in 2070 2070 2070",
            "T|out 800 801 802",
            "T|inout 810 811 812",
            "T|ref f7f",
            "T|ref 810 f7f 813",
            "T|2d 901 912 9271",
            "T|row 902 802 18445",
            "T|other 07 08 09",
        ]
    );
}

/// §7.4.2, §11.4.5, §8.25: `==` and `!=` compare the elements of whole static
/// arrays and rows.
#[test]
fn static_arrays_compare_by_element() {
    let src = r#"
class P #(int W = 8);
  static logic [W-1:0] s [3]; static logic [W-1:0] m [2][3];
  function bit same(logic [W-1:0] v [3]); return s == v && this.s == v && !(s != v); endfunction
endclass
class E extends P #(12); endclass
module top;
  P g; P #(12) p; E e; logic [11:0] a [3]; logic [11:0] b [2][3];
  initial begin
    g = new; p = new; e = new; foreach (g.s[i]) g.s[i] = 0; foreach (g.m[i, j]) g.m[i][j] = 0;
    foreach (a[i]) begin a[i] = 12'h800 + i; p.s[i] = a[i]; end
    foreach (b[i, j]) begin b[i][j] = 12'h800 + 3 * i + j; p.m[i][j] = b[i][j]; end
    $display("T|1d %b %b %b %b", p.s == a, e.s == p.s, P#(12)::s != a, e.same(a));
    $display("T|2d %b %b %b %b", p.m == b, e.m == p.m, P#(12)::m != b, p.m[1] == b[1]);
    p.s[2] = 5; p.m[1][2] = 5;
    $display("T|1d %b %b %b %b", p.s == a, e.s == p.s, P#(12)::s != a, e.same(a));
    $display("T|2d %b %b %b %b", p.m == b, e.m == p.m, P#(12)::m != b, p.m[1] == b[1]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|1d 1 1 0 1",
            "T|2d 1 1 0 1",
            "T|1d 0 1 1 0",
            "T|2d 0 1 1 0",
        ]
    );
}

/// §8.15, §8.14, §8.9: `super.s` names the static array of the base class when
/// the class declares an `s` of its own.
#[test]
fn super_names_the_hidden_static_array() {
    let src = r#"
typedef logic [11:0] a3_t [3];
class P #(int W = 8); static logic [W-1:0] s [3]; static logic [W-1:0] m [2][3]; endclass
class L extends P #(12);
  static logic [15:0] s [3];
  function void bits(int v); super.s[1] = v; s[1] = 16'hffff; super.s[2][0] = 1; endfunction
  function void whole(a3_t v); s = '{1, 2, 3}; super.s = v; super.m[1] = v; endfunction
  function void pat(); super.s = '{3{12'hf07}}; s[0] = 0; endfunction
  function a3_t get(); return super.s; endfunction
endclass
module top;
  P #(12) p; L l; a3_t a;
  function automatic void show(string t);
    $display("T|%s %h %h %h | %h %h %h", t, p.s[0], p.s[1], p.s[2], l.s[0], l.s[1], l.s[2]);
  endfunction
  initial begin
    p = new; l = new; foreach (p.s[i]) begin p.s[i] = 0; l.s[i] = 0; end
    l.bits(234); show("bits"); a = '{12'h801, 12'h802, 12'h803}; l.whole(a); show("whole");
    $display("T|m %h", p.m[1][2]); l.pat(); show("pattern"); a = l.get();
    $display("T|get %h", a[2]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|bits 000 0ea 001 | 0000 ffff 0000",
            "T|whole 801 802 803 | 0001 0002 0003",
            "T|m 803",
            "T|pattern f07 f07 f07 | 0000 0002 0003",
            "T|get f07",
        ]
    );
}

/// §7.6: a copy between arrays of classes pairs the elements from the left bound
/// of each, whatever the ranges and their directions.
#[test]
fn class_array_copy_pairs_elements_from_the_left() {
    let src = r#"
class C;
  logic [7:0] up [3]; logic [7:0] down [3:1]; logic [7:0] one [1:3];
  static logic [7:0] s_up [3]; static logic [7:0] s_down [3:1]; static logic [7:0] s_one [1:3];
endclass
module top;
  C a, b; logic [7:0] m [2:0];
  function automatic void show(string l, logic [7:0] v [3]);
    $display("T|%s %h %h %h", l, v[0], v[1], v[2]);
  endfunction
  initial begin
    a = new; b = new; foreach (a.up[i]) begin a.up[i] = i + 1; a.down[3 - i] = i + 17; end
    b.up = a.down; show("prop", b.up);
    b.down = a.up; $display("T|down %h %h", b.down[3], b.down[1]);
    b.one = a.down; $display("T|one %h %h", b.one[1], b.one[3]);
    C::s_up = a.down; show("static", b.s_up); a.s_down = C::s_up;
    $display("T|down %h %h", C::s_down[3], C::s_down[1]); C::s_one = a.s_down;
    $display("T|one %h %h", b.s_one[1], b.s_one[3]); m = a.s_down; show("module", m);
    b.up = C::s_one; show("prop", b.up); a.s_down = '{5, 6, 7}; show("pattern", C::s_down);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|prop 11 12 13",
            "T|down 01 03",
            "T|one 11 13",
            "T|static 11 12 13",
            "T|down 11 13",
            "T|one 11 13",
            "T|module 11 12 13",
            "T|prop 11 12 13",
            "T|pattern 05 06 07",
        ]
    );
}

/// §10.7, §8.25: an element of `static T t [N]` has the width and sign of the
/// type the specialization binds, for an element, whole-array or pattern store.
#[test]
fn static_array_element_takes_its_type_parameter() {
    let src = r#"
class P #(type T = int, int W = 8);
  static T t [3]; static logic signed [W-1:0] s [3]; static T m [2][2];
  function void put(T v [3]); t = v; endfunction
endclass
class E extends P #(byte, 4); endclass
module top;
  P g; P #(byte, 4) p; E e; byte b [3]; logic signed [3:0] n [3];
  initial begin
    g = new; p = new; e = new;
    g.t[1] = 300; g.t[0] = -1; p.t[1] = 300; e.t[2] = 200; p.m[1][1] = 511;
    $display("T|elem %0d %0d %0d %0d %0d", g.t[0], g.t[1], p.t[1], p.t[2], e.m[1][1]);
    b = '{100, -2, 3}; p.t = b; e.t[0] += 100;
    $display("T|whole %0d %0d %0d", e.t[0], e.t[1], p.t[1] + 1);
    p.t = '{300, 511, 7}; $display("T|pattern %0d %0d %0d", e.t[0], e.t[1], g.t[1]);
    n = '{7, -8, 1}; p.s = n; $display("T|signed %0d %0d %0d", e.s[0], e.s[1], p.s[1] < 0);
    e.put(b); $display("T|method %0d %0d", p.t[0], p.t[1]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|elem -1 300 44 -56 -1",
            "T|whole -56 -2 -1",
            "T|pattern 44 -1 300",
            "T|signed 7 -8 1",
            "T|method 100 -2",
        ]
    );
}

/// §7.4.6, §6.8: a row store at an invalid index writes nothing, and a copy
/// keeps x and z bits and unwritten elements. The reference simulator is
/// two-state, so the values are the standard's.
#[test]
fn static_array_with_unknown_bits_and_invalid_rows() {
    let src = r#"
class P #(int W = 8);
  static logic [W-1:0] s [3]; static logic [W-1:0] m [2][3]; logic [W-1:0] i [2][3];
endclass
module top;
  P #(12) p; logic [11:0] r [3]; logic [11:0] a [2][3]; int k; logic [1:0] x;
  initial begin
    p = new; r = '{1, 2, 3}; foreach (p.m[i, j]) begin p.m[i][j] = 0; p.i[i][j] = 0; end
    k = 2; p.m[k] = r; p.m[-1] = '{1, 2, 3}; p.m[x] = '{1, 2, 3}; p.i[x] = '{1, 2, 3};
    p.m[x] = r; $display("T|write %p %p", p.m, p.i);
    p.s[1] = 9; r = p.s; $display("T|unwritten %h %h %h %p", r[0], r[1], r[2], p.s);
    r[0] = 12'b1x0z_1111_0000; p.s = r; $display("T|xz %b %b", p.s[0], P#(12)::s[2]);
    $display("T|eq %b %b %b", p.s == r, p.s === r, P#(12)::s !== r);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|write '{'{'h0, 'h0, 'h0}, '{'h0, 'h0, 'h0}} '{'{'h0, 'h0, 'h0}, '{'h0, 'h0, 'h0}}",
            "T|unwritten xxx 009 xxx '{'hXXX, 'h9, 'hXXX}",
            "T|xz 1x0z11110000 xxxxxxxxxxxx",
            "T|eq x 1 0",
        ]
    );
}

/// §7.6, §13.5, §8.23, §8.25: `P#(..)::s`, `Cls::s` and a typedef scope pass a
/// static array or queue to a dynamic array or queue formal, from the left
/// bound. The reference simulator doesn't build this, so the values are the
/// standard's.
#[test]
fn static_array_as_a_dynamic_or_queue_argument() {
    let src = r#"
class P #(int W = 8);
  static logic [W-1:0] s [3]; static logic [W-1:0] d [3:1]; static logic [W-1:0] q [$];
endclass
class N; static logic [11:0] s [3]; endclass
module top;
  typedef P #(12) alias_t;
  P #(12) p; N n;
  function automatic int dyn(logic [11:0] v []);
    dyn = v.size(); foreach (v[i]) dyn = dyn * 10 + v[i];
  endfunction
  function automatic int queue(logic [11:0] v [$]);
    queue = v.size(); foreach (v[i]) queue = queue * 10 + v[i];
  endfunction
  function automatic void push(ref logic [11:0] v [$]); v.push_back(9); endfunction
  initial begin
    p = new; n = new; p.q = {12'h5, 12'h6};
    foreach (p.s[i]) begin p.s[i] = i + 1; p.d[i + 1] = i + 1; n.s[i] = i + 4; end
    $display("T|handle %0d %0d %0d %0d", dyn(p.s), queue(p.s), dyn(p.d), dyn(n.s));
    $display("T|scope %0d %0d %0d", dyn(P#(12)::s), queue(P#(12)::d), queue(N::s));
    $display("T|typedef %0d %0d", dyn(alias_t::s), queue(alias_t::d));
    push(P#(12)::q); $display("T|queue %0d %0d", queue(P#(12)::q), queue(alias_t::q));
    $finish;
  end
endmodule
"#;
    assert_eq!(
        t_lines(src),
        [
            "T|handle 3123 3123 3321 3456",
            "T|scope 3123 3321 3456",
            "T|typedef 3123 3321",
            "T|queue 3569 3569",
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
