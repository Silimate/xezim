//! IEEE 1800-2023 §7.4.6, §7.5: a write to an element a dynamic array does not
//! have does nothing. Only `new[]`, a whole assignment and the array's methods
//! change its size.
//!
//! The write used to make a class property longer (`p.d = new[1]; p.d[1] = 3;`
//! left `p.d.size()` at 2). Queues still append at `q[$+1]` (§7.10.1) and
//! associative arrays still allocate an entry (§7.8.7).
//!
//! Every case runs with compiled methods, with methods compiled from their
//! first call, and interpreted. Expected values follow the standard; where
//! Verilator 5.046 builds the case it prints the same, but it has no x and
//! takes an x index as 0.

use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

fn check(src: &str, expected: &[&str]) {
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let path = std::env::temp_dir().join(format!(
        "xezim_dyn_past_end_{}_{}.sv",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, src).expect("write the design");
    for mode in [
        None,
        Some("XEZIM_METHOD_TIER"),
        Some("XEZIM_COMPILE_METHODS"),
    ] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
        cmd.args(["--no-cache", "--simulate", "-s", "top"])
            .arg(&path);
        cmd.env_remove("XEZIM_METHOD_CACHE");
        if let Some(var) = mode {
            cmd.env(var, "0");
        }
        let out = cmd.output().expect("run xezim");
        let text = String::from_utf8_lossy(&out.stdout);
        let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("T|")).collect();
        assert_eq!(
            lines,
            expected,
            "{mode:?}=0:\n{text}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn elements_of_every_type() {
    check(
        r#"module top;
  class cfg; int ta []; byte tb []; bit [6:0] tc []; logic [3:0] tl []; real tr []; string ts [];
    function void inside_(); ta = new[2]; ta[1] = 4; ta[2] = 5; this.ta[3] = 6; endfunction
    function string s(); return $sformatf("%0d %0d %0d %0d %0d %0d", ta.size(), tb.size(), tc.size(), tl.size(), tr.size(), ts.size()); endfunction
  endclass
  class wrap; cfg c; cfg arr[2]; cfg d[]; function new(); c = new; arr[0] = new; arr[1] = new; d = new[1]; d[0] = new; endfunction endclass
  initial begin
    cfg c; wrap w; int i;
    c = new; c.ta = new[1]; c.tb = new[1]; c.tc = new[1]; c.tl = new[1]; c.tr = new[1]; c.ts = new[1];
    i = 1;
    c.ta[0] = 7; c.ta[1] = 8; c.ta[i] = 9; c.tb[1] = 1; c.tb[i+1] = 1; c.tc[1] = 3; c.tc[5] = 2; c.tl[1] = 3; c.tl[i] = 3;
    c.tr[1] = 2.5; c.tr[i] = 2.5; c.ts[1] = "x"; c.ts[i] = "y";
    $display("T|%s %0d %0d", c.s(), c.ta[0], c.ta[1]);
    c.inside_(); $display("T|%s %0d", c.s(), c.ta[1]);
    w = new; w.c.ta = new[1]; w.c.ta[1] = 3; w.c.ta[i] = 3; w.arr[1].ta = new[2]; w.arr[1].ta[2] = 1; w.arr[i].ta[i] = 6; w.arr[i].ta[i+1] = 6; w.d[0].ta = new[1]; w.d[0].ta[1] = 4;
    $display("T|%0d %0d %0d %0d", w.c.ta.size(), w.arr[1].ta.size(), w.arr[1].ta[1], w.d[0].ta.size());
    w.d[1] = new; $display("T|%0d", w.d.size());
    $finish;
  end
endmodule
"#,
        &["1 1 1 1 1 1 7 0", "2 1 1 1 1 1 4", "1 2 6 1", "1"],
    );
}

/// Static properties (§8.9), a base class's, and those of a parameterized
/// class, where each specialization has its own (§8.25).
#[test]
fn static_inherited_and_parameterized_properties() {
    check(
        r#"module top;
  class base; static int sa []; int ba []; protected int pa [];
    static function void sset(int i, int v); sa[i] = v; endfunction
    function void bset(int i, int v); ba[i] = v; pa[i] = v; endfunction
    function void mk(int n); pa = new[n]; endfunction
    function int ps(); return pa.size(); endfunction
  endclass
  class ext extends base; int ba2 [];
    function void eset(int i, int v); ba[i] = v; super.ba[i] = v; this.ba[i] = v; pa[i] = v; sa[i] = v; ba2[i] = v; endfunction
  endclass
  class pc #(type T = int); T a []; static T s []; function void set(int i, T v); a[i] = v; s[i] = v; endfunction endclass
  initial begin
    ext e; base b; pc #(byte) p; pc #(ext) q; pc #(shortint) r;
    base::sa = new[1]; base::sa[1] = 3; base::sset(2, 4); base::sset(0, 5);
    $display("T|a %0d %0d", base::sa.size(), base::sa[0]);
    e = new; e.ba = new[2]; e.mk(1); e.ba2 = new[1]; e.eset(3, 1); e.eset(1, 9); b = e; b.ba[2] = 4; b.bset(4, 4); b.sa[1] = 6; e.sa[1] = 7;
    $display("T|b %0d %0d %0d %0d %0d", e.ba.size(), e.ps(), e.ba2.size(), base::sa.size(), e.ba[1]);
    p = new; p.a = new[1]; p.s = new[1]; p.set(1, 3); p.set(0, 4); p.a[2] = 1;
    $display("T|c %0d %0d %0d %0d", p.a.size(), pc#(byte)::s.size(), p.a[0], p.s[0]);
    q = new; q.a = new[1]; q.s = new[1]; q.set(1, e); q.set(0, e); q.a[1] = new;
    $display("T|d %0d %0d %0d", q.a.size(), pc#(ext)::s.size(), q.a[0] == e);
    r = new; r.s = new[3]; r.s[2] = 6; r.s[3] = 7;
    $display("T|e %0d %0d %0d %0d", p.s.size(), r.s.size(), pc#(shortint)::s.size(), pc#(shortint)::s[2]);
    pc#(shortint)::s = '{1, 2}; pc#(shortint)::s[1] = 5; pc#(shortint)::s[2] = 5;
    $display("T|f %0d %0d %0d", r.s.size(), r.s[0], r.s[1]);
    $finish;
  end
endmodule
"#,
        &[
            "a 1 5",
            "b 2 1 1 1 9",
            "c 1 1 4 4",
            "d 1 1 1",
            "e 1 3 3 6",
            "f 2 1 5",
        ],
    );
}

/// Rows of rows, fixed arrays, queues and associative arrays (§7.4.5), and
/// arrays of packed and unpacked structs.
#[test]
fn rows_and_structs() {
    check(
        r#"module top;
  typedef struct { int x; byte y; string z; } us_t;
  typedef struct packed { logic [7:0] h; logic [7:0] l; } ps_t;
  class c; int a [][]; int f [][3]; int g [3][]; int q [][$]; int qd [$][]; int md [int][]; us_t u []; ps_t p []; int d3 [][][]; endclass
  initial begin
    c o; int i; i = 1; o = new;
    o.a = new[2]; o.a[0] = new[2]; o.a[0][1] = 5; o.a[0][2] = 6; o.a[1][0] = 7; o.a[i][i] = 8; o.a[0][i+1] = 6;
    $display("T|a %0d %0d %0d %0d", o.a.size(), o.a[0].size(), o.a[1].size(), o.a[0][1]);
    o.f = new[1]; o.f[0][1] = 3; o.f[1][1] = 4; o.f[i][i] = 4; $display("T|f %0d %0d", o.f.size(), o.f[0][1]);
    o.g[1] = new[1]; o.g[1][0] = 3; o.g[1][1] = 4; o.g[i][i] = 4; o.g[2][0] = 1; $display("T|g %0d %0d %0d", o.g[0].size(), o.g[1].size(), o.g[2].size());
    o.q = new[1]; o.q[0].push_back(3); o.q[0][1] = 4; $display("T|q %0d %0d", o.q.size(), o.q[0].size());
    o.qd.push_back('{1, 2}); o.qd[0][2] = 3; o.qd[0][1] = 7; $display("T|qd %0d %0d %0d", o.qd.size(), o.qd[0].size(), o.qd[0][1]);
    o.md[4] = new[2]; o.md[4][1] = 5; o.md[4][2] = 6; $display("T|md %0d %0d %0d", o.md.num(), o.md[4].size(), o.md[4][1]);
    o.u = new[1]; o.u[0].x = 3; o.u[1].x = 4; o.u[i].y = 4; o.u[2].z = "s"; o.u[i] = o.u[0]; $display("T|u %0d %0d", o.u.size(), o.u[0].x);
    o.p = new[1]; o.p[0].h = 3; o.p[1].h = 4; o.p[i].l = 4; o.p[2] = 16'h55; $display("T|p %0d %h", o.p.size(), o.p[0].h);
    o.d3 = new[1]; o.d3[0] = new[2]; o.d3[0][1] = new[1]; o.d3[0][1][0] = 4; o.d3[0][1][1] = 5; o.d3[0][0][0] = 3; o.d3[0][i][i] = 5;
    $display("T|d3 %0d %0d %0d %0d", o.d3.size(), o.d3[0].size(), o.d3[0][0].size(), o.d3[0][1].size());
    $finish;
  end
endmodule
"#,
        &[
            "a 2 2 0 5",
            "f 1 3",
            "g 0 1 0",
            "q 1 2",
            "qd 1 2 7",
            "md 1 2 5",
            "u 1 3",
            "p 1 03",
            "d3 1 2 0 1",
        ],
    );
}

/// A dynamic array that is a member of a struct property, of an element of an
/// array of structs, and of a module's struct variable (§7.2, §7.5).
#[test]
fn dynamic_array_members_of_structs() {
    check(
        r#"module top;
  typedef struct { int k; int d []; } st_t;
  class c; st_t s; st_t sa [2]; st_t sq [$];
    function void run(int i); s.d[i] = 5; sa[1].d[i] = 5; endfunction endclass
  st_t ms;
  initial begin
    c o; st_t t; int i; i = 1; o = new;
    o.s.d = new[1]; o.s.d[1] = 3; o.s.d[i] = 3; o.sa[1].d = new[1]; o.sa[1].d[1] = 3; o.sa[i].d[i+1] = 3; o.sa[1].d[0] = 4;
    ms.d = new[1]; ms.d[1] = 4; ms.d[i] = 5; ms.d[0] = 6;
    $display("T|%0d %0d %0d %0d %0d", o.s.d.size(), o.sa[1].d.size(), o.sa[1].d[0], ms.d.size(), ms.d[0]);
    o.run(4); o.run(0); $display("T|%0d %0d %0d %0d", o.s.d.size(), o.s.d[0], o.sa[1].d.size(), o.sa[1].d[0]);
    $finish;
  end
endmodule
"#,
        &["1 1 4 1 6", "1 5 1 5"],
    );
}

/// Bit- and part-selects, compound assignments, `++` and concatenations as
/// the target (§11.4.1, §11.4.2, §11.4.12).
#[test]
fn partial_and_compound_writes() {
    check(
        r#"module top;
  class c; bit [15:0] a []; logic [7:0] l []; int n [];
    function void ops(); n[0] += 3; n[0]++; n[1] += 3; n[1]++; ++n[2]; n[2]--; n[1] |= 1; n[3] <<= 1; endfunction
  endclass
  initial begin
    c o; int i; i = 1; o = new; o.a = new[1]; o.l = new[1]; o.n = new[1];
    o.a[1][3] = 1; o.a[i][7:4] = 5; o.a[i][i+:4] = 5; o.a[0][3] = 1; o.a[0][7:4] = 5; o.l[1][2] = 1; o.l[2][3:0] = 5;
    $display("T|%0d %0d %h", o.a.size(), o.l.size(), o.a[0]);
    o.n[0] = 2; o.ops(); o.n[1] += 4; o.n[i]++; o.n[2]--; o.n[0] *= 2; $display("T|%0d %0d", o.n.size(), o.n[0]);
    {o.n[0], o.n[1]} = 64'h0000_0005_0000_0006; {o.a[1], o.a[0]} = 32'h12345678;
    $display("T|%0d %0d %0d %h", o.n.size(), o.n[0], o.a.size(), o.a[0]);
    $finish;
  end
endmodule
"#,
        &["1 1 0058", "1 12", "1 5 1 5678"],
    );
}

/// Nonblocking and intra-assignment delayed writes (§10.4.2, §9.4.5).
#[test]
fn nonblocking_and_delayed_writes() {
    check(
        r#"module top;
  class c; bit [15:0] a []; logic [7:0] l []; int n []; endclass
  initial begin
    c o; int i; i = 1; o = new; o.a = new[1]; o.l = new[1]; o.n = new[1];
    o.a[1] <= 3; o.a[i] <= 3; o.a[0] <= 9; o.l[i] <= 3; o.a[1][3] <= 1; o.n[2] <= #2 5; o.n[0] <= #1 2; o.n[1] = #1 4; o.n[i+1] = #1 4;
    #5 $display("T|%0d %0d %0d %h %0d", o.a.size(), o.l.size(), o.n.size(), o.a[0], o.n[0]);
    $finish;
  end
endmodule
"#,
        &["1 1 1 0009 2"],
    );
}

/// The array as a `ref`, `inout` and `output` formal, and an element as the
/// actual of a scalar one (§13.5.2).
#[test]
fn writes_through_formals() {
    check(
        r#"module top;
  class c; int a []; int q [$]; string s []; endclass
  int md [];
  function automatic void wr(ref int x [], input int i, input int v); x[0] = 11; x[1] = 5; x[4] = 6; x[i] = v; endfunction
  function automatic void wq(ref int x [$], input int i, input int v); x[i] = v; endfunction
  function automatic void wi(inout int x []); x[0] = 12; x[1] = 5; x[4] = 6; endfunction
  function automatic void wo(output int x [], input int n); x = new[n]; x[0] = 12; x[n] = 5; endfunction
  function automatic void wx(output int x); x = 3; endfunction
  function automatic int byval(int x []); x[x.size()] = 4; x[0] = 9; return x.size() * 10 + x[0]; endfunction
  initial begin
    c o; int k; o = new; o.a = new[1]; md = new[1];
    wr(o.a, -1, 3); $display("T|a %0d %0d", o.a.size(), o.a[0]); wr(md, -1, 3); $display("T|b %0d %0d", md.size(), md[0]);
    wi(o.a); $display("T|c %0d %0d", o.a.size(), o.a[0]); wo(o.a, 2); $display("T|d %0d %0d", o.a.size(), o.a[0]);
    wx(o.a[1]); wx(o.a[2]); k = $sscanf("4 5", "%d %d", o.a[0], o.a[3]); void'($cast(o.a[3], 5)); $display("T|e %0d %0d %0d", o.a.size(), o.a[0], o.a[1]);
    wq(o.q, 0, 4); wq(o.q, 1, 5); wq(o.q, 3, 6); wq(o.q, -1, 6); $display("T|f %0d %0d", o.q.size(), o.q[1]);
    $display("T|g %0d %0d", byval(o.a), o.a.size()); $swrite(o.s[1], "x"); $display("T|h %0d", o.s.size());
    $finish;
  end
endmodule
"#,
        &[
            "a 1 11", "b 1 11", "c 1 12", "d 2 12", "e 2 4 3", "f 2 5", "g 29 2", "h 0",
        ],
    );
}

/// Negative, x and z indexes, an array with no elements, and every way to
/// give the array its size (§7.5.1, §7.5.3, §7.6).
#[test]
fn invalid_indexes_and_resizing() {
    check(
        r#"module top;
  class c; int a []; bit [3:0] b []; endclass
  initial begin
    c o; int n; integer x; logic [3:0] u; o = new;
    o.a[0] = 3; o.a[2] = 3; o.b[1][2] = 1; $display("T|a %0d %0d", o.a.size(), o.b.size());
    o.a = new[2]; o.b = new[2]; n = -1; o.a[n] = 3; o.a[-1] = 4; o.b[n] = 3; o.a[x] = 5; u = 4'b0x1z; o.a[u] = 6; o.b[u][1] = 1;
    $display("T|b %0d %0d %0d %0d %0d", o.a.size(), o.a[0], o.a[1], o.b.size(), o.b[0]);
    o.a.delete(); o.a[0] = 4; o.a[1] = 3; o.b = {}; o.b[0] = 2; $display("T|c %0d %0d", o.a.size(), o.b.size());
    o.a = new[3](o.a); o.a[3] = 1; o.a[1] = 6; o.a = new[5](o.a); o.a[4] = 2; o.a[5] = 2; $display("T|d %p", o.a);
    o.a = '{1, 2, 3}; o.a[3] = 7; $display("T|e %p", o.a); o.a = {o.a, 5}; o.a[4] = 7; o.a[3] = 6; $display("T|f %p", o.a);
    foreach (o.a[i]) o.a[i+1] = i; $display("T|g %p", o.a); for (int i = 0; i < 6; i++) o.a[i] = i * 2; $display("T|h %p", o.a);
    $finish;
  end
endmodule
"#,
        &[
            "a 0 0",
            "b 2 0 0 2 0",
            "c 0 0",
            "d '{0, 6, 0, 0, 2}",
            "e '{1, 2, 3}",
            "f '{1, 2, 3, 6}",
            "g '{1, 0, 1, 2}",
            "h '{0, 2, 4, 6}",
        ],
    );
}

/// An array of an interface reached through a virtual interface, and an array
/// of virtual interfaces (§25.9).
#[test]
fn virtual_interfaces() {
    check(
        r#"interface ifc; int a []; int s; endinterface
module top;
  ifc i(); ifc j();
  class c; virtual ifc v; virtual ifc va []; function void w(int k); v.a[k] = 4; endfunction endclass
  initial begin
    c o; virtual ifc w; o = new; o.v = i; w = i; i.a = new[1]; i.a[1] = 3; o.v.a[1] = 3; w.a[2] = 4; o.w(3); o.w(0);
    $display("T|%0d %0d", i.a.size(), i.a[0]);
    o.va = new[1]; o.va[0] = j; o.va[1] = i; o.va[0].s = 4; $display("T|%0d %0d", o.va.size(), j.s);
    $finish;
  end
endmodule
"#,
        &["1 4", "1 4"],
    );
}

/// A constraint reads the array the writes left alone, and a randomized array
/// keeps the size randomize() gave it (§18.4).
#[test]
fn randomization_sees_the_declared_size() {
    check(
        r#"module top;
  class t; rand bit [6:0] v; endclass
  class c; bit [6:0] ta []; rand int unsigned r []; constraint k { r.size() inside {[2:4]}; foreach (r[i]) r[i] < 50; }
    function void post_randomize(); r[r.size()] = 99; endfunction endclass
  initial begin
    c o; t x; int bad, s; o = new; x = new; o.ta = new[1]; o.ta[0] = 7'h68; o.ta[1] = 7'h6c; o.ta[3] = 7'h4c;
    repeat (50) begin void'(x.randomize() with { v inside {o.ta}; }); if (x.v != 7'h68) bad++; end
    repeat (50) begin void'(o.randomize()); if (!(o.r.size() inside {[2:4]})) bad++; foreach (o.r[i]) if (o.r[i] >= 50) bad++; end
    s = o.r.size(); o.r[s] = 1; $display("T|%0d %0d", bad, o.r.size() - s);
    $finish;
  end
endmodule
"#,
        &["0 0"],
    );
}

/// `h.d = new[n]` of a static member sizes the store of the object's class and
/// specialization, not a module variable of the same name (§8.9, §8.25), and a
/// hierarchical name still reaches the module's array.
#[test]
fn sized_new_of_a_static_through_a_handle() {
    check(
        r#"module sub; int md []; initial begin #2 top.md = new[2]; top.md[1] = 5; top.md[2] = 6; md = new[3]; end endmodule
module top;
  int md []; sub u();
  class pc #(type T = int); static T s []; static function int n(); return s.size(); endfunction endclass
  initial begin
    pc #(byte) p; pc #(shortint) q;
    p = new; p.s = new[1]; p.s[0] = 5; $display("T|%0d %0d %0d %0d", p.s.size(), pc#(byte)::s.size(), pc#(byte)::n(), pc#(byte)::s[0]);
    q = new; q.s = new[3](q.s); q.s[2] = 7; $display("T|%0d %0d %0d", p.s.size(), pc#(shortint)::n(), pc#(shortint)::s[2]);
    top.md = new[1]; top.md[0] = 3; top.md[1] = 4; $display("T|%0d %0d", md.size(), md[0]);
    #3 $display("T|%0d %0d %0d", md.size(), md[1], u.md.size());
    $finish;
  end
endmodule
"#,
        &["1 1 1 5", "1 3 7", "1 3", "2 5 3"],
    );
}

/// Queues append at their size and nowhere else, a bounded one up to its bound
/// (§7.10.1, §7.10.5); associative arrays allocate (§7.8.7).
#[test]
fn queues_and_associative_arrays_still_grow() {
    check(
        r#"module top;
  class c; int q [$]; int b [$:3]; int m [int]; int ms [string]; int mq [string][$];
    function void p(int v); q[$+1] = v; q[q.size()] = v + 1; endfunction endclass
  initial begin
    c o; o = new; o.p(3); o.q[2] = 5; o.q[$+1] = 6; o.q[9] = 1; $display("T|%p", o.q);
    for (int i = 0; i < 6; i++) o.b[i] = i; $display("T|%p", o.b);
    o.m[7] = 1; o.m[-3] = 2; o.m[7]++; o.ms["a"] = 1; o.ms["b"] += 2; $display("T|%0d %0d %0d %0d", o.m.num(), o.m[7], o.ms.num(), o.ms["b"]);
    o.mq["x"].push_back(3); o.mq["x"][1] = 4; o.mq["x"][$+1] = 5; $display("T|%0d %p", o.mq.num(), o.mq["x"]);
    $finish;
  end
endmodule
"#,
        &["'{3, 4, 5, 6}", "'{0, 1, 2, 3}", "2 2 2 2", "1 '{3, 4, 5}"],
    );
}

/// §7.10.1: the index of an append is evaluated once, before the queue grows.
#[test]
fn append_at_the_size_through_ref() {
    check(
        r#"module top;
  int a[$], w[$], n; string s[$]; byte y[$]; int rr[$][$];
  function automatic int nxt(); n++; return w.size(); endfunction
  function automatic void one(ref int q[$]); q[q.size()] = 10; endfunction
  function automatic void two(ref int q[$]); q[q.size()] = 5; q[q.size()] = 6; endfunction
  function automatic void str(ref string q[$]); q[q.size()] = "x"; q[q.size()] = "y"; endfunction
  function automatic void byt(ref byte q[$]); q[q.size()] = 300; endfunction
  function automatic void expr(ref int q[$]); q[q.size() - 1 + 1] = 3; q[q[0] + 1] = 4; endfunction
  function automatic void add(ref int q[$]); q[q.size()] += 5; endfunction
  function automatic void nest(ref int q[$]); one(q); q[q.size()] = 32; endfunction
  function automatic void row(ref int q[$][$]); q[0][q[0].size()] = 5; q[0][q[0].size()] = 6; endfunction
  function automatic void eff(ref int q[$]); q[nxt()] = 14; endfunction
  function automatic void inc(ref int q[$]); int k = q.size(); q[k++] = 1; q[k++] = 2; q[k] = k; endfunction
  function automatic void past(ref int q[$]); q[q.size() + 1] = 3; q[q.size() - 1] = 9; q[-1] = 3; endfunction
  task automatic tk(ref int q[$]); q[q.size()] = 41; #1 q[q.size()] = 42; endtask
  function automatic void out(output int v); v = 77; endfunction
  initial begin
    a = '{1, 2}; one(a); $display("T|one %p", a);
    a = '{1, 2}; two(a); $display("T|two %p", a);
    a = {}; two(a); $display("T|empty %p", a);
    str(s); $display("T|str %p", s);
    byt(y); $display("T|byt %p", y);
    a = '{1}; expr(a); $display("T|expr %p", a);
    a = '{1}; add(a); $display("T|add %p", a);
    a = '{8}; nest(a); $display("T|nest %p", a);
    rr = '{'{1}}; row(rr); $display("T|row %p", rr);
    w = '{1, 2}; eff(w); $display("T|eff %0d %p", n, w);
    a = '{8}; inc(a); $display("T|inc %p", a);
    a = '{1, 2}; past(a); $display("T|past %p", a);
    a = '{8}; tk(a); $display("T|tk %p", a);
    a = '{1}; out(a[a.size()]); $display("T|out %p", a);
    $finish;
  end
endmodule
"#,
        &[
            "one '{1, 2, 10}",
            "two '{1, 2, 5, 6}",
            "empty '{5, 6}",
            r#"str '{"x", "y"}"#,
            "byt '{44}",
            "expr '{1, 3, 4}",
            "add '{1, 5}",
            "nest '{8, 10, 32}",
            "row '{'{1, 5, 6}}",
            "eff 1 '{1, 2, 14}",
            "inc '{8, 1, 2, 3}",
            "past '{1, 9}",
            "tk '{8, 41, 42}",
            "out '{1, 77}",
        ],
    );
}

#[test]
fn append_at_the_size_of_a_bounded_queue() {
    check(
        r#"module top;
  class c; int q[$:2]; endclass
  int b[$:2]; c o;
  function automatic void add(ref int q[$:2]); q[q.size()] = 7; q[q.size()] = 8; q[q.size()] = 9; endfunction
  initial begin
    b = '{1}; add(b); $display("T|%p", b); add(b); $display("T|%p", b);
    o = new; o.q = '{1}; add(o.q); $display("T|%p", o.q);
    $finish;
  end
endmodule
"#,
        &["'{1, 7, 8}", "'{1, 7, 8}", "'{1, 7, 8}"],
    );
}

#[test]
fn append_at_the_size_of_a_class_queue() {
    check(
        r#"module top;
  int m[$];
  class c; int q[$]; static int s[$];
    function void app(int v); q[q.size()] = v; endfunction
    function void sapp(int v); s[s.size()] = v; endfunction
    function void mapp(int v); m[m.size()] = v; endfunction
  endclass
  c o;
  function automatic void two(ref int q[$]); q[q.size()] = 5; q[q.size()] = 6; endfunction
  initial begin
    o = new; o.q = '{1, 2}; two(o.q); $display("T|ref %p", o.q);
    c::s = '{1}; two(c::s); $display("T|static ref %p", c::s);
    o.app(2); o.app(3); o.q[o.q.size()] = 4; $display("T|method %p", o.q);
    o.sapp(2); $display("T|static %p", c::s);
    m = '{1}; o.mapp(2); o.mapp(3); $display("T|module %p", m);
    $finish;
  end
endmodule
"#,
        &[
            "ref '{1, 2, 5, 6}",
            "static ref '{1, 5, 6}",
            "method '{1, 2, 5, 6, 2, 3, 4}",
            "static '{1, 5, 6, 2}",
            "module '{1, 2, 3}",
        ],
    );
}

#[test]
fn append_at_the_size_of_a_row() {
    check(
        r#"module top;
  typedef struct { int n; int q[$]; } st;
  class c; int r[$][$]; int aq[string][$];
    function void app(int v); r[0][r[0].size()] = v; endfunction
    function void aapp(int v); aq["k"][aq["k"].size()] = v; endfunction
  endclass
  int rr[$][$], sa[string][$], ia[int][$], a[$], n; st s; c o;
  function automatic void two(ref int q[$]); q[q.size()] = 5; q[q.size()] = 6; endfunction
  initial begin
    rr = '{'{1}}; rr[0][rr[0].size()] = 2; rr[0][rr[0].size()] = 3; $display("T|queue %p", rr);
    sa["k"] = '{1}; sa["k"][sa["k"].size()] = 2; $display("T|string key %p", sa["k"]);
    ia[3] = '{1}; ia[3][ia[3].size()] = 2; ia[3][ia[3].size()] = 3; $display("T|int key %p", ia[3]);
    o = new; o.r.push_back('{1}); o.app(2); two(o.r[0]); $display("T|class %p", o.r[0]);
    o.aq["k"] = '{1}; o.aapp(2); o.aq["k"][o.aq["k"].size()] = 3; $display("T|class key %p", o.aq["k"]);
    s.q = '{1}; s.q[s.q.size()] = 2; two(s.q); $display("T|struct %p", s.q);
    a = '{1}; n = $sscanf("42", "%d", a[a.size()]); $display("T|sscanf %0d %p", n, a);
    $finish;
  end
endmodule
"#,
        &[
            "queue '{'{1, 2, 3}}",
            "string key '{1, 2}",
            "int key '{1, 2, 3}",
            "class '{1, 2, 5, 6}",
            "class key '{1, 2, 3}",
            "struct '{1, 2, 5, 6}",
            "sscanf 1 '{1, 42}",
        ],
    );
}

/// §11.4.1: the expression that selects the row is evaluated once.
#[test]
fn append_to_a_row_chosen_by_a_call() {
    check(
        r#"module top;
  int q[$][$], aq[string][$], i, n, s;
  function automatic int f(); n++; return 1; endfunction
  function automatic string k(); n++; return "k"; endfunction
  function automatic void out(output int v); v = 7; endfunction
  function automatic void rst(); q = '{'{1}, '{2, 3}, '{4}}; i = 1; n = 0; endfunction
  initial begin
    rst(); q[i++][q[1].size()] = 7; $display("T|inc %0d %p", i, q);
    rst(); q[i++][2] = 7; $display("T|inc literal %0d %p", i, q);
    rst(); i = 0; q[i++][q[0].size()] = 7; $display("T|first row %0d %p", i, q);
    rst(); s = 2; q[f()][s] = 7; $display("T|call %0d %p", n, q);
    rst(); q[f()][2] = 7; $display("T|call literal %0d %p", n, q);
    rst(); q[f()][q[f()].size()] = 7; $display("T|two calls %0d %p", n, q);
    rst(); out(q[f()][q[1].size()]); $display("T|output %0d %p", n, q);
    rst(); out(q[f()][2]); $display("T|output literal %0d %p", n, q);
    rst(); out(q[i++][q[1].size()]); $display("T|output inc %0d %p", i, q);
    n = 0; aq["k"] = '{1}; aq[k()][aq["k"].size()] = 7; $display("T|key %0d %p", n, aq["k"]);
    n = 0; aq["k"] = '{1}; out(aq[k()][aq["k"].size()]); $display("T|output key %0d %p", n, aq["k"]);
    $finish;
  end
endmodule
"#,
        &[
            "inc 2 '{'{1}, '{2, 3, 7}, '{4}}",
            "inc literal 2 '{'{1}, '{2, 3, 7}, '{4}}",
            "first row 1 '{'{1, 7}, '{2, 3}, '{4}}",
            "call 1 '{'{1}, '{2, 3, 7}, '{4}}",
            "call literal 1 '{'{1}, '{2, 3, 7}, '{4}}",
            "two calls 2 '{'{1}, '{2, 3, 7}, '{4}}",
            "output 1 '{'{1}, '{2, 3, 7}, '{4}}",
            "output literal 1 '{'{1}, '{2, 3, 7}, '{4}}",
            "output inc 2 '{'{1}, '{2, 3, 7}, '{4}}",
            "key 1 '{1, 7}",
            "output key 1 '{1, 7}",
        ],
    );
}
