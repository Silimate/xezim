//! IEEE 1800-2023 §8.25, §10.9: an assignment pattern for a static collection
//! of a parameterized class stores its items in the element type of the
//! specialization it names, not in that of the parameters' defaults.
//!
//! `C#(128)::s = '{...}` cut every item to the 8 bits of `C#()::s`, and a
//! string or a real bound to a type parameter was stored as a byte.
//!
//! Every case runs with compiled methods, with methods compiled from their
//! first call, and interpreted. The expected values are those of Verilator
//! 5.046, or for a select that it does not build, those of a plain variable of
//! the element's type.

use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

fn check(src: &str, expected: &[&str]) {
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let path = std::env::temp_dir().join(format!(
        "xezim_spec_static_pat_{}_{}.sv",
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

/// Through the class scope, a typedef, an object, a derived class and a method.
#[test]
fn items_take_the_width_of_the_specialization() {
    check(
        r#"module top;
  class C #(int W = 8);
    static bit [W-1:0] s []; static bit [W-1:0] q [$]; static logic signed [W-1:0] n []; static bit [W-1:0] k;
    static function void bare(); s = '{k, 1}; q = '{k, k}; endfunction
    static function void scoped(); C::s = '{k, 2}; endfunction
    function void inst(); s = '{k, 3}; this.q = '{3, k}; s = '{s[1], s[0]}; endfunction
    static function int hidden(); bit [3:0] s []; s = '{1, 2, 3}; return s.size(); endfunction
  endclass
  class E extends C #(100); endclass
  typedef C #(128) wide; typedef C #(4) thin;
  bit [127:0] big = 128'h1_2345_6789_abcd_ef01_2345_6789_abcd;
  initial begin
    wide w; E e; w = new; e = new;
    C#(128)::s = '{128'h1_0000_0000_0000_0000, 2}; $display("T|a %h %h", C#(128)::s[0], C#(128)::s[1]);
    C#(128)::q = '{big}; $display("T|b %0d %h", C#(128)::q.size(), C#(128)::q[0]);
    wide::s = '{3, big, 5}; $display("T|c %0d %h %h", w.s.size(), C#(128)::s[1], C#(128)::s[2]);
    w.q = '{big + 1, -1}; $display("T|d %h %h", wide::q[0], wide::q[1]);
    e.s = '{big, 7}; $display("T|e %0d %h %h", C#(100)::s.size(), C#(100)::s[0], C#(100)::s[1]);
    wide::k = big; wide::bare(); $display("T|f %h %h %h", C#(128)::s[0], C#(128)::q[0], C#(128)::q[1]);
    wide::scoped(); $display("T|g %h %h", C#(128)::s[0], C#(128)::s[1]);
    w.inst(); $display("T|l %h %h %h %h", C#(128)::s[0], C#(128)::s[1], C#(128)::q[0], C#(128)::q[1]);
    $display("T|m %0d %0d", wide::hidden(), C#(128)::s.size());
    C#(100)::k = big; e.inst(); $display("T|n %h %h", C#(100)::s[1], C#(100)::q[1]);
    C#(4)::s = '{8'hab, 3}; thin::q = '{8'hcd}; $display("T|h %h %h %h", C#(4)::s[0], C#(4)::s[1], C#(4)::q[0]);
    C#(4)::n = '{7, 8, -1}; C#(33)::n = '{-2, 33'h1_0000_0000}; $display("T|i %0d %0d %0d %0d %0d", C#(4)::n[0], C#(4)::n[1], C#(4)::n[2], C#(33)::n[0], C#(33)::n[1]);
    C#(16)::s = '{8'hff + 8'h01, '1}; C#()::s = '{8'hff + 8'h01, 9'h1ff}; $display("T|j %h %h %h %h", C#(16)::s[0], C#(16)::s[1], C#()::s[0], C#()::s[1]);
    C#(128)::s = '{4, 5}; C#(128)::s[1] = big; C#(128)::q.push_back(big); $display("T|k %h %h %0d %h", C#(128)::s[0], C#(128)::s[1], C#(128)::q.size(), C#(128)::q[2]);
    $finish;
  end
endmodule
"#,
        &[
            "a 00000000000000010000000000000000 00000000000000000000000000000002",
            "b 1 000123456789abcdef0123456789abcd",
            "c 3 000123456789abcdef0123456789abcd 00000000000000000000000000000005",
            "d 000123456789abcdef0123456789abce ffffffffffffffffffffffffffffffff",
            "e 2 56789abcdef0123456789abcd 0000000000000000000000007",
            "f 000123456789abcdef0123456789abcd 000123456789abcdef0123456789abcd 000123456789abcdef0123456789abcd",
            "g 000123456789abcdef0123456789abcd 00000000000000000000000000000002",
            "l 00000000000000000000000000000003 000123456789abcdef0123456789abcd 00000000000000000000000000000003 000123456789abcdef0123456789abcd",
            "m 3 2",
            "n 56789abcdef0123456789abcd 56789abcdef0123456789abcd",
            "h b 3 d",
            "i 7 -8 -1 -2 -4294967296",
            "j 0100 ffff 00 ff",
            "k 00000000000000000000000000000004 000123456789abcdef0123456789abcd 3 000123456789abcdef0123456789abcd",
        ],
    );
}

/// Signs, ranges, reals (§6.12.1), strings, enums, structs and handles.
#[test]
fn items_take_the_type_argument() {
    check(
        r#"typedef struct packed { logic [4:0] a; bit [8:0] b; } pair_t;
typedef struct { int a; shortint b; string n; } rec_t;
typedef enum logic signed [2:0] { LOW = -4, MID = 1, TOP = 3 } level_t;
class node; int id; function new(int i); id = i; endfunction endclass
class D #(type T = byte);
  static T s []; static T q [$];
endclass
class E extends D #(shortint); endclass
module top;
  typedef D #(logic [63:0]) d64;
  bit [127:0] big = {8{16'ha5c3}}; rec_t r0, r1; node n0, n1, none; E e;
  initial begin
    r0 = '{3, -2, "first"}; r1 = '{-1, 300, "a name longer than eight"}; n0 = new(1); n1 = new(2); e = new;
    D#(int)::s = '{32'h12345678, 8'h81, -3}; $display("T|int %h %0d %0d", D#(int)::s[0], D#(int)::s[1], D#(int)::s[2]);
    D#(byte unsigned)::s = '{-1, 'h1ff}; D#(int unsigned)::q = '{-1}; $display("T|unsigned %0d %0d %0d", D#(byte unsigned)::s[0], D#(byte unsigned)::s[1], D#(int unsigned)::q[0]);
    e.s = '{40000, 5}; $display("T|inherited %0d %0d", D#(shortint)::s[0], D#(shortint)::s[1]);
    d64::s = '{big, 1}; D#(logic signed [39:0])::q = '{-1, big}; $display("T|ranges %h %h %h", D#(logic [63:0])::s[0], D#(logic signed [39:0])::q[0], D#(logic signed [39:0])::q[1]);
    D#(logic)::s = '{3, 2}; D#(bit)::q = '{1'bx, 1}; $display("T|bits %b %b %b %b", D#(logic)::s[0], D#(logic)::s[1], D#(bit)::q[0], D#(bit)::q[1]);
    D#(real)::s = '{1, 2.5, 8'h81}; D#(real)::q = '{3}; $display("T|real %g %g %g %g", D#(real)::s[0] / 2, D#(real)::s[1], D#(real)::s[2] / 2, D#(real)::q[0] / 2);
    D#(int)::q = '{1.5, 2.4, '1}; $display("T|rounded %0d %0d %0d", D#(int)::q[0], D#(int)::q[1], D#(int)::q[2]);
    D#(string)::s = '{"ab", "a string longer than eight", ""}; D#(string)::q = '{D#(string)::s[1], {"x", "y"}}; $display("T|string <%s> <%s> <%s> <%s> <%s>", D#(string)::s[0], D#(string)::s[1], D#(string)::s[2], D#(string)::q[0], D#(string)::q[1]);
    D#(level_t)::s = '{LOW, TOP}; D#(level_t)::q = '{MID}; $display("T|enum %0d %s %s", D#(level_t)::s[0], D#(level_t)::s[1].name(), D#(level_t)::q[0].name());
    D#(pair_t)::s = '{'{1, 2}, '{b: 4, a: 3}, 14'h3fff}; $display("T|packed %h %h %h %h", D#(pair_t)::s[0], D#(pair_t)::s[1].a, D#(pair_t)::s[1].b, D#(pair_t)::s[2]);
    D#(rec_t)::s = '{r0, r1, '{4, 5, "six"}}; $display("T|struct %0d %0d <%s> <%s>", D#(rec_t)::s[0].a, D#(rec_t)::s[0].b, D#(rec_t)::s[1].n, D#(rec_t)::s[2].n);
    D#(node)::s = '{n0, null}; D#(node)::q = '{n1, n0}; $display("T|class %0d %0d %0d", D#(node)::s[0].id, D#(node)::s[1] == null, D#(node)::q[0].id);
    $finish;
  end
endmodule
"#,
        &[
            "int 12345678 129 -3",
            "unsigned 255 255 4294967295",
            "inherited -25536 5",
            "ranges a5c3a5c3a5c3a5c3 ffffffffff c3a5c3a5c3",
            "bits 1 0 0 1",
            "real 0.5 2.5 64.5 1.5",
            "rounded 2 2 -1",
            "string <ab> <a string longer than eight> <> <a string longer than eight> <xy>",
            "enum -4 TOP MID",
            "packed 0202 03 004 3fff",
            "struct 3 -2 <a name longer than eight> <six>",
            "class 1 1 2",
        ],
    );
}

/// Keys, `default:` (§7.9.11, §10.9.1) and the declarations' own initializers.
#[test]
fn associative_and_fixed_arrays() {
    check(
        r#"typedef struct { int a; string n; } rec_t;
class C #(int W = 8);
  static bit [W-1:0] a [int]; static bit [W-1:0] f [3]; static bit [W-1:0] i0 [$] = '{'1, 2}; static bit [W-1:0] ia [int] = '{1: '1, 5: 2};
endclass
class D #(type T = byte); static T a [int]; static T m [string]; static T k; static function void sm(); a = '{7: k}; endfunction function void im(); a = '{8: k, 9: k}; endfunction endclass
module top;
  typedef C #(100) c100; bit [127:0] big = {8{16'ha5c3}}; D #(logic [71:0]) o; rec_t r = '{7, "a name longer than eight"};
  initial begin
    C#(100)::a = '{1: big, 2: -1, 3: 8'hff + 8'h01}; $display("T|a %0d %h %h %h", c100::a.num(), C#(100)::a[1], C#(100)::a[2], C#(100)::a[3]);
    c100::a = '{4: big}; $display("T|b %0d %h", C#(100)::a.num(), C#(100)::a[4]);
    C#(100)::a = '{1: 5, default: big}; C#(12)::a = '{default: -1}; $display("T|c %h %h %h", C#(100)::a[1], C#(100)::a[77], C#(12)::a[77]);
    C#(100)::f = '{big, 1, -1}; $display("T|d %h %h %h", C#(100)::f[0], C#(100)::f[1], C#(100)::f[2]);
    C#(100)::f = '{1: big, default: 3}; $display("T|e %h %h %h", C#(100)::f[0], C#(100)::f[1], C#(100)::f[2]);
    $display("T|f %0d %h %h %h %h", C#(100)::i0.size(), C#(100)::i0[0], C#(100)::i0[1], C#(100)::ia[1], C#(100)::ia[5]);
    D#(int)::a = '{1: 8'h81, 2: -4, default: -7}; $display("T|g %0d %0d %0d", D#(int)::a[1], D#(int)::a[2], D#(int)::a[5]);
    D#(real)::a = '{1: 3, default: 9}; $display("T|h %g %g", D#(real)::a[1] / 2, D#(real)::a[5] / 2);
    D#(string)::a = '{2: "a string longer than eight", default: "none of these is here"}; D#(string)::m = '{"x": "yy"}; $display("T|i <%s> <%s> <%s>", D#(string)::a[2], D#(string)::a[9], D#(string)::m["x"]);
    D#(rec_t)::a = '{4: r, 2: '{1, "y"}}; $display("T|j %0d <%s> <%s>", D#(rec_t)::a[4].a, D#(rec_t)::a[4].n, D#(rec_t)::a[2].n);
    D#(string)::k = "a string longer than eight"; D#(string)::sm(); $display("T|k %0d <%s>", D#(string)::a.num(), D#(string)::a[7]);
    D#(logic [71:0])::k = big; o = new; o.im(); $display("T|l %0d %h", D#(logic [71:0])::a.num(), D#(logic [71:0])::a[9]);
    $finish;
  end
endmodule
"#,
        &[
            "a 3 3a5c3a5c3a5c3a5c3a5c3a5c3 fffffffffffffffffffffffff 0000000000000000000000100",
            "b 1 3a5c3a5c3a5c3a5c3a5c3a5c3",
            "c 0000000000000000000000005 3a5c3a5c3a5c3a5c3a5c3a5c3 fff",
            "d 3a5c3a5c3a5c3a5c3a5c3a5c3 0000000000000000000000001 fffffffffffffffffffffffff",
            "e 0000000000000000000000003 3a5c3a5c3a5c3a5c3a5c3a5c3 0000000000000000000000003",
            "f 2 fffffffffffffffffffffffff 0000000000000000000000002 fffffffffffffffffffffffff 0000000000000000000000002",
            "g 129 -4 -7",
            "h 1.5 4.5",
            "i <a string longer than eight> <none of these is here> <yy>",
            "j 7 <a name longer than eight> <y>",
            "k 1 <a string longer than eight>",
            "l 2 c3a5c3a5c3a5c3a5c3",
        ],
    );
}

/// §10.9: the items are evaluated before the first one is stored, each in the
/// type of an element (§11.6.1).
#[test]
fn items_that_read_the_collection() {
    check(
        r#"typedef struct { int a; string n; } rec_t;
typedef struct packed { bit [7:0] a; bit [7:0] b; } pair_t;
class C #(int W = 8);
  static bit [W-1:0] s []; static bit [W-1:0] q [$]; static bit [W-1:0] a [int]; static bit [W-1:0] f [3];
  static function void swap(); s = '{s[1], s[0]}; endfunction
endclass
class D #(type T = byte); static T s []; endclass
class P; static pair_t a [int]; static rec_t r [2]; endclass
module top;
  typedef P p_t;
  function automatic int sum(); return C#(16)::q.size() * 1000 + C#(16)::q[1]; endfunction
  initial begin
    C#(40)::s = '{40'h12_3456_789a, 2}; C#(40)::s = '{C#(40)::s[1], C#(40)::s[0]}; $display("T|a %h %h", C#(40)::s[0], C#(40)::s[1]);
    C#(40)::swap(); $display("T|b %h %h", C#(40)::s[0], C#(40)::s[1]);
    C#(16)::q = '{7, 8}; C#(16)::q = '{1, sum(), sum()}; $display("T|c %0d %0d %0d", C#(16)::q[0], C#(16)::q[1], C#(16)::q[2]);
    C#(40)::a = '{1: 40'h12_3456_789a, 2: 6}; C#(40)::a = '{1: C#(40)::a[2], 2: C#(40)::a[1]}; $display("T|d %h %h", C#(40)::a[1], C#(40)::a[2]);
    D#(rec_t)::s = '{'{1, "one"}, '{2, "two"}}; D#(rec_t)::s = '{D#(rec_t)::s[1], D#(rec_t)::s[0]}; $display("T|e %0d %s %0d %s", D#(rec_t)::s[0].a, D#(rec_t)::s[0].n, D#(rec_t)::s[1].a, D#(rec_t)::s[1].n);
    C#(40)::f = '{1, 2, 3}; C#(40)::f = '{8'ha4 + 8'hf9, C#(40)::f[1], -1}; $display("T|f %0d %0d %h", C#(40)::f[0], C#(40)::f[1], C#(40)::f[2]);
    P::a = '{1: '{2, 3}, 5: 7}; P::a = '{0: P::a[1], 1: P::a[5], 7: 9}; $display("T|g %0d %h %h %h", P::a.num(), P::a[0], P::a[1], P::a[7]);
    p_t::r = '{'{1, "one"}, '{2, "two"}}; p_t::r = '{p_t::r[1], '{3, "three"}}; $display("T|h %0d %s %0d %s", P::r[0].a, P::r[0].n, P::r[1].a, P::r[1].n);
    $finish;
  end
endmodule
"#,
        &[
            "a 0000000002 123456789a",
            "b 123456789a 0000000002",
            "c 1 2008 2008",
            "d 0000000006 123456789a",
            "e 2 two 1 one",
            "f 413 2 ffffffffff",
            "g 3 0203 0007 0009",
            "h 2 two 3 three",
        ],
    );
}

/// §8.9, §10.9: a method of a class without parameters swaps the elements of
/// its own static, not zeros.
#[test]
fn classes_that_share_the_name_of_a_static() {
    check(
        r#"class other; static int s []; static int q [$]; static int a [int]; static real r []; static string n [$]; endclass
class plain;
  static int s []; static int q [$]; static int a [int]; static real r []; static string n [$];
  static function void swap_s(); s = '{s[1], s[0]}; endfunction
  static function void swap_q(); q = '{q[$], 7, q[0]}; endfunction
  static function void swap_a(); a = '{0: a[1], 1: a[0]}; endfunction
  static function void grow(int k); s = '{s.size(), k}; r = '{k, 2.5}; endfunction
  function void inst(); s = '{s[1], s[0]}; n = '{n[1], n[0]}; endfunction
endclass
module top;
  plain p;
  initial begin
    other::s = '{1, 2, 3}; other::q = '{4}; plain::s = '{-7, 5}; plain::swap_s(); $display("T|a %0d %0d %0d", plain::s.size(), plain::s[0], plain::s[1]);
    plain::q = '{-7, 5}; plain::swap_q(); $display("T|b %0d %0d %0d %0d", plain::q.size(), plain::q[0], plain::q[1], plain::q[2]);
    plain::a = '{0: -7, 1: 5}; plain::swap_a(); $display("T|c %0d %0d %0d", plain::a.num(), plain::a[0], plain::a[1]);
    plain::grow(3); $display("T|d %0d %0d %g %g", plain::s[0], plain::s[1], plain::r[0] / 2, plain::r[1]);
    p = new; plain::s = '{-7, 5}; plain::n = '{"a string longer than eight", "b"}; p.inst(); $display("T|e %0d %0d <%s> <%s>", plain::s[0], plain::s[1], plain::n[0], plain::n[1]);
    $display("T|f %0d %0d %0d", other::s.size(), other::s[2], other::q[0]);
    $finish;
  end
endmodule
"#,
        &[
            "a 2 5 -7",
            "b 3 5 7 -7",
            "c 2 5 -7",
            "d 2 3 1.5 2.5",
            "e 5 -7 <b> <a string longer than eight>",
            "f 3 3 4",
        ],
    );
}

/// §6.20.4: `[L-1:0]` with `localparam L = 2 * W` of the class, and type
/// arguments with a package constant (§26.3) or a default that depends on `W`,
/// also for element writes.
#[test]
fn ranges_with_a_class_constant() {
    check(
        r#"package pk; parameter int N = 12; endpackage
class C #(int W = 8);
  localparam int L = 2 * W; localparam type E = logic signed [L:0];
  static bit [L-1:0] s []; static bit [L-1:0] q [$]; static bit [L-1:0] a [int]; static E t [];
endclass
class D #(type T = byte); static T s []; endclass
class F #(int W = 4, type T = logic [2*W-1:0]); static T q [$]; static T a [int]; endclass
module top;
  typedef D #(logic [pk::N-1:0]) dn; typedef D #(bit [1:0][pk::N-1:0]) d2; typedef F #(6) f6; typedef D #(logic signed [pk::N:0]) ds;
  initial begin
    C#(20)::s = '{40'h12_3456_789a, '1}; C#(20)::q = '{40'hff_0000_0001}; C#(20)::a = '{3: 40'hab_cdef_0123}; C#(20)::t = '{-1, 41'h0ff_ffff_ffff};
    $display("T|a %h %h %h %h %0d %0d", C#(20)::s[0], C#(20)::s[1], C#(20)::q[0], C#(20)::a[3], C#(20)::t[0], C#(20)::t[1]);
    C#(20)::s[1] = 40'h12_3456_789a; C#(20)::q.push_back(40'h77_0000_0001); C#(20)::a[4] = 40'h55_0000_0001; C#(2)::s = '{8'hab};
    $display("T|b %h %h %h %h", C#(20)::s[1], C#(20)::q[1], C#(20)::a[4], C#(2)::s[0]);
    dn::s = '{16'h25c3, 5}; $display("T|c %h %h", dn::s[0], dn::s[1]);
    f6::q = '{16'h25c3}; f6::a = '{1: 16'h1fff}; ds::s = '{-5, 13'h1000}; $display("T|d %h %h %0d %0d", f6::q[0], f6::a[1], ds::s[0], ds::s[1]);
    dn::s[1] = 16'hfabc; f6::a[2] = 16'hfdef; $display("T|e %h %h", dn::s[1], f6::a[2]);
    d2::s = '{32'habcdef01, 3}; $display("T|f %h %h", d2::s[0], d2::s[1]);
    $finish;
  end
endmodule
"#,
        &[
            "a 123456789a ffffffffff ff00000001 abcdef0123 -1 1099511627775",
            "b 123456789a 7700000001 5500000001 b",
            "c 5c3 005",
            "d 5c3 fff -5 -4096",
            "e abc def",
            "f cdef01 000003",
        ],
    );
}

/// §23.9: a pattern for a struct, an array or a formal of the subroutine leaves
/// the static of that name alone.
#[test]
fn locals_that_hide_a_static() {
    check(
        r#"typedef struct {int a; int b;} st_t;
typedef struct {st_t x; int c;} ns_t;
typedef struct packed {bit [7:0] a; bit [7:0] b;} pk_t;
`define BODY \
  static int s[]; \
  static bit n[]; \
  static function int narrow(); st_t n; n = '{41, 52}; n = '{n.b, n.a}; return n.a * 100 + n.b; endfunction \
  static function int block_local(); begin st_t s; s = '{5, 6}; return s.a * 10 + s.b; end endfunction \
  function int nested(); ns_t s; s = '{'{1, 2}, 3}; return s.x.a * 100 + s.x.b * 10 + s.c; endfunction \
  static function int packed_local(); pk_t s; s = '{3, 4}; return s; endfunction \
  static function int array_local(); int s[2]; s = '{1, 2}; return s[0] * 10 + s[1]; endfunction \
  static function int static_local(); static st_t s; s = '{1, 8}; return s.a * 10 + s.b; endfunction \
  static function int keyed(); st_t s; s = '{b: 3, a: 4}; return s.a * 10 + s.b; endfunction \
  static function int in_formal(st_t s); s = '{s.b, 4}; return s.a * 10 + s.b; endfunction \
  static function void out_formal(output st_t s); s = '{5, 6}; endfunction \
  static function automatic void ref_formal(ref st_t s); s = '{s.b + 1, 6}; endfunction \
  static task automatic delayed(output int r); st_t s; #1 s = '{3, 4}; #1 s = '{s.b, s.a}; #1 r = s.a * 10 + s.b; endtask \
  static function int after_block(); int r; begin st_t s; s = '{5, 6}; r = s.b; end s = '{7, 8}; return r * 10 + s.size(); endfunction \
  function int method_local(); st_t s; s = '{3, 4}; return s.a * 10 + s.b; endfunction \
  function void method_out(output st_t s); s = '{5, 6}; endfunction \
  task automatic method_task(output st_t s); #1 s = '{7, 8}; #1; endtask
class P #(int W = 8);
  `BODY
endclass
class N;
  `BODY
endclass
`define RUN(c, C, h) \
  C::s = '{1, 2, 3}; \
  $display("T|%s %0d %0d %0d %0d %0d %0d", c, C::block_local(), h.nested(), C::packed_local(), C::array_local(), C::static_local(), C::keyed()); \
  v = '{1, 2}; r = C::in_formal(v); $display("T|%s in %0d, kept %0d %0d", c, r, v.a, v.b); \
  C::out_formal(v); $display("T|%s out %0d %0d", c, v.a, v.b); \
  C::ref_formal(v); $display("T|%s ref %0d %0d", c, v.a, v.b); \
  C::delayed(r); $display("T|%s task %0d", c, r); \
  r = h.method_local(); h.method_out(v); $display("T|%s method %0d, %0d %0d", c, r, v.a, v.b); \
  h.method_task(v); $display("T|%s method task %0d %0d", c, v.a, v.b); \
  $display("T|%s s %0d %0d %0d %0d", c, C::s.size(), C::s[0], C::s[1], C::s[2]); \
  r = C::after_block(); $display("T|%s after block %0d, s %0d %0d", c, r, C::s.size(), C::s[1]); \
  C::n = '{1, 0}; r = C::narrow(); $display("T|%s narrow %0d, n %0d %0d", c, r, C::n.size(), C::n[0]);
module top;
  typedef P#(20) p20;
  p20 p = new;
  N n = new;
  st_t v;
  int r;
  initial begin
    `RUN("P#(20)", P#(20), p)
    `RUN("N", N, n)
    $display("T|P#() %0d", P#()::s.size());
    $finish;
  end
endmodule
"#,
        &[
            "P#(20) 56 123 772 12 18 43",
            "P#(20) in 24, kept 1 2",
            "P#(20) out 5 6",
            "P#(20) ref 7 6",
            "P#(20) task 43",
            "P#(20) method 34, 5 6",
            "P#(20) method task 7 8",
            "P#(20) s 3 1 2 3",
            "P#(20) after block 62, s 2 8",
            "P#(20) narrow 5241, n 2 1",
            "N 56 123 772 12 18 43",
            "N in 24, kept 1 2",
            "N out 5 6",
            "N ref 7 6",
            "N task 43",
            "N method 34, 5 6",
            "N method task 7 8",
            "N s 3 1 2 3",
            "N after block 62, s 2 8",
            "N narrow 5241, n 2 1",
            "P#() 0",
        ],
    );
}

/// §6.18, §8.25: reads, writes, `+=` and `foreach` of `c_t::m[i]` use the store
/// of the specialization, not a variable `m` of the module.
#[test]
fn elements_through_a_typedef() {
    check(
        r#"package pk;
  class C #(int W = 8);
    static int m[int];
    static function int get(int k); return m[k]; endfunction
  endclass
endpackage
typedef struct {int a; int b;} st_t;
typedef struct packed {bit [7:0] a; bit [7:0] b;} pk_t;
class C #(int W = 8, type T = byte);
  static int m[int];
  static string n[string];
  static bit [W-1:0] w[bit [W-1:0]];
  static int d[];
  static T q[$];
  static string s[];
  static st_t r[];
  static pk_t k[int];
  static int dd[][];
  static function int get(int k); return m[k]; endfunction
endclass
class D;
  static int d[];
  static int m[int];
  static function void fill(); d = '{3, 4}; m = '{3: 4}; endfunction
endclass
class U #(int W = 8);
  typedef pk::C#(W) in_t;
  static function int go(); in_t::m = '{1: 7}; in_t::m[2] = 8; in_t::m[1] += 3; return in_t::m[1] * 10 + in_t::m[2]; endfunction
endclass
module top;
  typedef C#(30, bit [69:0]) c;
  typedef pk::C#(30) p;
  typedef C#() c0;
  typedef D plain;
  int m[int] = '{3: 901, 5: 902};
  int d[] = '{903, 904, 905};
  int q[$] = '{906, 907, 908};
  int i = 1;
  initial begin
    c::m = '{3: 4, 5: 6}; $display("T|keyed %0d %0d %0d %0d", c::m[3], c::m[5], c::m.exists(3), c::get(3));
    c::m[3] += 1; c::m[5]++; c::m[7] = 9; $display("T|written %0d %0d %0d, %0d %0d", c::m[3], c::m[5], c::m[7], c::get(3), c::m.num());
    foreach (c::m[k]) $display("T|each %0d %0d", k, c::m[k]);
    c::m = '{3: 4, default: 9}; $display("T|default %0d %0d", c::m[3], c::m[8]);
    c::n = '{"x": "yy"}; c::n["z"] = "zz"; $display("T|strings %s %s", c::n["x"], c::n["z"]);
    c::w = '{30'h2abcdef1: 30'h3fffffff}; c::w[30'h1] = 30'h2abcdef1; $display("T|widths %h %h %0d", c::w[30'h2abcdef1], c::w[30'h1], c::w.num());
    c::d = '{1, 2}; c::d[0] = 5; c::d[i] *= 7; $display("T|array %0d %0d %0d", c::d[0], c::d[i], c::d.size());
    c::d = new[3](c::d); c::d[2] = 6; $display("T|grown %0d %0d %0d", c::d[1], c::d[2], c::d.sum());
    foreach (c::d[k]) $display("T|each %0d %0d", k, c::d[k]);
    c::q = '{70'h20_0000_0000_0000_0004, 2}; c::q.push_back(6); $display("T|queue %h %h %h %0d", c::q[0], c::q[2], c::q[$], c::q.size());
    c::q[1][69:68] = 2'b10; $display("T|bits %h %h", c::q[1], c::q[1][69 -: 4]);
    c::s = '{"abc", "d"}; c::s[1] = "a longer one"; $display("T|string array %s, %s, %0d", c::s[0], c::s[1], c::s[1].len());
    c::s = new[2]; c::s[1] = "zz"; $display("T|string array %0d %s %0d", c::s[0].len(), c::s[1], c::s[1].len());
    c::k = '{3: 16'h0102, default: 16'h0304}; $display("T|packed %h %h %h", c::k[3], c::k[8], c::k[8].b);
    c::r = '{'{1, 2}, '{3, 4}}; c::r[0].b = 8; $display("T|structs %0d %0d %0d", c::r[0].b, c::r[1].a, c::r[1].b);
    c::dd = new[2]; c::dd[1] = '{4, 5}; c::dd[1][0] = 7; $display("T|rows %0d %0d %0d", c::dd[1][0], c::dd[1][1], c::dd[1].size());
    p::m = '{3: 4}; p::m[3]++; $display("T|package %0d %0d %0d", p::m[3], p::get(3), pk::C#(30)::m[3]);
    $display("T|in a class %0d", U#(9)::go());
    c0::d = '{1, 2}; c0::d[1] = 5; c0::q = '{70'h123}; $display("T|no argument %0d %0d %h %0d", c0::d[1], C#()::d[1], c0::q[0], c::d.size());
    plain::d = new[4]; plain::d[1] = 7; plain::d[3]++; $display("T|plain %0d %0d %0d %0d", plain::d[1], D::d[3], D::d.size(), plain::d.sum());
    D::fill(); plain::m[5] = 6; $display("T|plain %0d %0d %0d %0d", plain::d[1], plain::m[3], D::m[5], plain::m.num());
    $display("T|module %0d %0d, %0d %0d %0d, %0d %0d", m[3], m[5], d[0], d[1], d[2], q[0], q.size());
    $display("T|other %0d %0d", C#(31)::m.num(), C#(31)::d.size());
    $finish;
  end
endmodule
"#,
        &[
            "keyed 4 6 1 4",
            "written 5 7 9, 5 3",
            "each 3 5",
            "each 5 7",
            "each 7 9",
            "default 4 9",
            "strings yy zz",
            "widths 3fffffff 2abcdef1 2",
            "array 5 14 2",
            "grown 14 6 25",
            "each 0 5",
            "each 1 14",
            "each 2 6",
            "queue 200000000000000004 000000000000000006 000000000000000006 3",
            "bits 200000000000000002 8",
            "string array abc, a longer one, 12",
            "string array 0 zz 2",
            "packed 0102 0304 04",
            "structs 8 3 4",
            "rows 7 5 2",
            "package 5 5 5",
            "in a class 108",
            "no argument 5 5 23 3",
            "plain 7 1 4 8",
            "plain 4 4 6 2",
            "module 901 902, 903 904 905, 906 3",
            "other 0 0",
        ],
    );
}

/// §10.10: `c_t::d = {1, 2, 3}` fills the same store, for every later use. So
/// do the array a function returns and `c_t::a.first(k)`. An append at
/// `q[q.size()]` adds one element, and a string element takes a longer text
/// (§6.16).
#[test]
fn concatenations_and_arguments_through_a_typedef() {
    check(
        r#"class C #(int W = 8);
  static int d[];
  static int q[$];
  static string s[$];
  static int a[int];
  static function int sum(int z); return d.sum() + 10 * q.size(); endfunction
endclass
class D;
  static int d[];
  static int q[$];
  static string s[$];
  static int a[int];
  static function int sum(int z); return d.sum() + 10 * q.size(); endfunction
endclass
module top;
  typedef int list_t[];
  typedef C#() c0; typedef C#(30) c; typedef D t;
  int d[] = '{903, 904, 905}; int q[$] = '{906, 907}; int a[int] = '{1: 908};
  int k, ld[]; D h = new;
  function automatic list_t three(int n); return '{n, n + 1, n + 2}; endfunction
  task automatic bump(ref int a[]); a[0] = 50; a[2] += 100; endtask
  function automatic int count(input int a[]); return a.size() * 1000 + a[1]; endfunction
  initial begin
    c0::d = {1, 2, 3}; c::d = {4, 5, 6, 7}; t::d = {8, 9, 10};
    $display("T|concat %0d %0d %0d %0d %0d %0d", c0::d[1], c0::d.size(), c::d[1], c::d.size(), t::d[1], t::d.size());
    c0::d[1] = 20; c::d[1] += 5; t::d[1]++;
    $display("T|write %0d %0d %0d", C#()::d[1], C#(30)::d[1], D::d[1]);
    bump(c0::d); bump(c::d); bump(t::d);
    $display("T|ref %0d %0d %0d %0d", c0::d[0], c0::d[2], c::d[2], t::d[2]);
    $display("T|input %0d %0d %0d", count(c0::d), count(c::d), count(t::d));
    k = 0; foreach (c0::d[i]) k += c0::d[i] * (i + 1); foreach (t::d[i]) k += t::d[i];
    $display("T|foreach %0d", k);
    c0::d = new[4](c0::d); t::d = new[4](t::d);
    $display("T|new %0d %0d %0d %0d %0d %0d", c0::d[1], c0::d[3], c0::d.size(), t::d[1], t::d[3], t::d.size());
    ld = c::d; c::d.delete();
    $display("T|copy %0d %0d %0d %0d %0d", ld[3], ld.size(), c::d.size(), c0::sum(0), t::sum(0));
    c0::q = {1, 2, 3}; c::q = '{1, 2}; t::q = {4};
    c0::q[c0::q.size()] = 9; C#(30)::q[C#(30)::q.size()] = 9; t::q[t::q.size()] = 9; D::q[D::q.size()] = 8;
    $display("T|append %0d %0d %0d %0d %0d %0d", c0::q[3], c0::q.size(), c::q[2], c::q.size(), t::q[2], t::q.size());
    c0::q = {c0::q, 5}; t::q = {7, t::q};
    $display("T|self %0d %0d %0d %0d", c0::q[4], c0::q.size(), t::q[3], t::q.size());
    c::s = '{"a", "b"}; c::s[1] = "a longer text"; t::s = {"c"}; t::s[0] = "another one";
    $display("T|string %s %s %s", c::s[0], c::s[1], t::s[0]);
    c0::d = '{1, 2}; c0::d = '{c0::d[1], 8'hd8 + 8'hf8}; t::d = '{1, 2}; t::d = '{t::d[1], 8'hd8 + 8'hf8};
    d = {c0::d, t::d, D::d};
    $display("T|items %0d %0d %0d %0d %0d %0d", c0::d[0], c0::d[1], t::d[0], t::d[1], d[5], d.size());
    c0::a = '{1: 5, 4: 6, 9: 7}; t::a = '{2: 8, 3: 9};
    $write("T|walk"); if (c0::a.first(k)) do $write(" %0d:%0d", k, c0::a[k]); while (c0::a.next(k));
    if (t::a.last(k)) do $write(" %0d:%0d", k, t::a[k]); while (t::a.prev(k));
    $display(" %0d", a.num());
    d = '{903, 904}; c0::d = three(4); $write("T|result %0d %0d", c0::d[1], c0::d.size());
    t::d = three(6); $write(" %0d %0d", t::d[2], D::d.size()); h.d = three(7); $display(" %0d %0d", D::d[2], D::d.size());
    $display("T|module %0d %0d %0d %0d", d[1], d.size(), q[0], q.size());
    $finish;
  end
endmodule
"#,
        &[
            "concat 2 3 5 4 9 3",
            "write 20 10 10",
            "ref 50 103 106 110",
            "input 3020 4010 3010",
            "foreach 569",
            "new 20 0 4 10 0 4",
            "copy 7 4 0 173 170",
            "append 9 4 9 3 8 3",
            "self 5 5 8 4",
            "string a a longer text another one",
            "items 2 464 2 464 464 6",
            "walk 1:5 4:6 9:7 3:9 2:8 1",
            "result 5 3 8 3 9 3",
            "module 904 2 906 2",
        ],
    );
}

/// §7.4.5, §7.10.1, §8.25: `%p` of a slice, a character of a string, a packed
/// member, a row, a struct pattern and an enum method, for names that one class
/// alone declares and for element types that are class parameters (a vector, a
/// string, a class handle, a real), with and without variables of these names
/// in the module.
#[test]
fn selects_below_an_element_through_a_typedef() {
    let design = r#"typedef struct packed {bit [7:0] a; bit [7:0] b;} pk_t;
typedef struct {pk_t p; int k;} ns_t;
typedef struct {int a; bit [7:0] v; string s;} us_t;
typedef struct packed {bit [13:0] a; bit [2:0] b;} pp_t;
typedef enum {RED, GREEN, BLUE} col_t;
class C #(int W = 8);
  static int q[$];
  static int d[];
  static string sm[int];
  static string sg[string];
  static ns_t nm[int];
  static us_t um[int];
  static int md[int][3];
  static string sd[];
  static col_t en[$];
endclass
class D;
  static int pq[$];
  static string pm[int];
  static int pd[int][3];
  static bit [15:0] pb[int];
  static us_t both[int];
endclass
class E;
  static us_t both[int];
endclass
class P #(int N = 14, type TU = us_t, type TS = string, type TV = bit [99:0]);
  typedef struct packed {bit [N-1:0] a; bit [2:0] b;} pl_t;
  static pl_t pp[$];
  static int si[];
  static TU ua[int];
  static TS ts[int];
  static bit [N-1:0] wn[int];
  static TV tv[$];
endclass
class Obj;
  int x;
  string s;
endclass
class B #(type T = int);
  static T va[int];
  static T vq[$];
  static T vd[];
endclass
module top;
  typedef C#(5) c;
  typedef C#() c0;
  typedef D p;
  typedef B#(string) bs;
  typedef B#(Obj) bo;
  typedef B#(real) br;
  typedef B#() bi;
  typedef P#(14, us_t, string, bit [99:0]) pn;
`ifdef VARS
  int q[$] = '{901, 902, 903};
  int d[] = '{904, 905, 906};
  int pq[$] = '{907, 908, 909};
  string sm[int] = '{3: "module"};
  string pm[int] = '{3: "module"};
  us_t um[int] = '{1: '{91, 92, "module"}};
  int md[int][3] = '{2: '{93, 94, 95}};
  string sd[] = '{"module"};
  bit [15:0] pb[int] = '{1: 16'hffff};
  col_t en[$] = '{RED};
  pp_t pp[$] = '{17'h1ffff, 17'h1ffff};
  int si[] = '{910, 911};
  us_t ua[int] = '{3: '{96, 97, "module"}};
  string ts[int] = '{1: "module"};
  bit [13:0] wn[int] = '{1: 14'h3fff};
  bit [99:0] tv[$] = '{100'd912};
  int va[int] = '{1: 913};
  int vq[$] = '{914, 915};
  int vd[] = '{916, 917};
`endif
  typedef E e;
  int l[$], r[3], k;
  byte b;
  col_t n;
  pn h = new;
  initial begin
    c::q = '{1, 2, 3, 4}; c::d = '{5, 6, 7, 8}; p::pq = '{9, 10, 11}; k = 2; l = c::q[1:2];
    $display("T|slices %p %p %p %p", c::q[1:2], c::q[k:$], c::d[0:1], p::pq[1:$]);
    $display("T|slices %s %p", $sformatf("%p", c::d[k:3]), l);
    c::sm[3] = "abc"; b = c::sm[3][1]; k = 2; $display("T|character %0d %0d", b, c::sm[3][k]);
    c::sm[3][0] = "Z"; c::sm[3][k] = "Y"; $display("T|character %s %s", c::sm[3], C#(5)::sm[3]);
    c::sg["key"] = "def"; c::sg["key"][1] = "Q"; $display("T|character %s %0d", c::sg["key"], c::sg["key"][2]);
    c0::sm[3] = "ghi"; c0::sm[3][2] = "X"; $display("T|character %s %s", c0::sm[3], c::sm[3]);
    p::pm[3] = "jkl"; p::pm[3][1] = "W"; b = p::pm[3][2]; $display("T|character %s %0d", p::pm[3], b);
    c::nm[1].p = 0; c::nm[1].p.a = 5; c::nm[1].p.b[7:4] = 3; c::nm[1].k = 6; $display("T|packed %h %h %0d", c::nm[1].p, c::nm[1].p.b, c::nm[1].k);
    c::um[1] = '{7, 8, "x"}; $display("T|struct %0d %0d %s", c::um[1].a, c::um[1].v, c::um[1].s);
    c::um[1] = '{a: 5, v: 6, s: "yy"}; c::um[1].a += 4; $display("T|struct %0d %0d %s", c::um[1].a, c::um[1].v, c::um[1].s);
    c::md[2] = '{7, 8, 9}; c::md[2][1] = 3; c::md[2][0]++; $display("T|row %0d %0d %0d", c::md[2][0], c::md[2][1], c::md[2][2]);
    r = '{4, 5, 6}; p::pd[2] = r; r = '{0, 0, 0}; r = p::pd[2]; $display("T|row %0d %0d", r[1], p::pd[2][2]);
    r = '{1, 2, 3}; c0::md[3] = r; c::md[3] = '{0, 0, 0}; $display("T|row %0d %0d", c0::md[3][0], c0::md[3][2]);
    c0::sd = '{"mno", "pqr"}; c0::sd[1][0] = "V"; c::sd = '{"stu"}; c::sd[0][2] = "U"; $display("T|character %s %s", c0::sd[1], c::sd[0]);
    p::pb[1] = 0; p::pb[1][3] = 1; p::pb[1][15:12] = 9; $display("T|bits %h %b", p::pb[1], p::pb[1][4:2]);
    p::both[1] = '{1, 2, "p"}; e::both[1] = '{3, 4, "e"}; $display("T|struct %0d %s %0d %s", p::both[1].a, p::both[1].s, e::both[1].a, e::both[1].s);
    c::en = '{RED, BLUE}; n = c::en[1].prev(); $display("T|enum %s %s %s", n.name(), c::en[1].name(), c::en[0].next().name());
    pn::pp = '{0, 0}; pn::pp[1].a = 14'h2abc; pn::pp[1].b = 5; $display("T|bound %h %h %0d", pn::pp[1], pn::pp[1].a, pn::pp[0]);
    pn::si = new[2]; pn::si[1] = -4; pn::si[1] += 1; pn::wn[1] = 0; pn::wn[1][13:8] = 6'h2a; $display("T|bound %0d %h", pn::si[1], pn::wn[1]);
    h.ua[3] = '{7, 8, "x"}; pn::ts[1] = "abcdefgh"; pn::ts[1][0] = "Z"; $display("T|bound %0d %0d %s %s", h.ua[3].a, h.ua[3].v, h.ua[3].s, pn::ts[1]);
    pn::tv = '{1, 2}; pn::tv[1][99:92] = 8'ha5; $display("T|bound %h %h", pn::tv[1], pn::tv[1][95:88]);
    bs::va[1] = "abcdefgh"; bs::va[1][0] = "Z"; bs::vq = '{"ijklmnop", ""}; bs::vq[1] = {bs::vq[0], "qr"}; bs::vd = new[2]; bs::vd[1] = "stuvwxyz"; bs::vd[1][7] = "Y";
    $display("T|string %s %s %s %0d %0d", bs::va[1], bs::vq[1], bs::vd[1], bs::vq[1].len(), bs::vd[1][6]);
    bo::va[1] = new; bo::va[1].x = 7; bo::va[1].s = "object"; bo::vq.push_back(null); bo::vq.push_back(bo::va[1]); bo::vq[1].x += 2; bo::vd = new[2]; bo::vd[1] = bo::vq[1]; bo::vd[1].s = "Object";
    $display("T|handle %0d %s %0d %0d %0d", bo::vd[1].x, bo::va[1].s, bo::vq[0] == null, bo::vq[1] == bo::va[1], bo::vd[0] == null);
    br::va[1] = 2.5; br::va[1] += 1; br::vq = '{1.25, 3}; br::vq[1] = br::vq[0] * 3; br::vd = new[2]; br::vd[1] = 7; br::vd[1] /= 2;
    $display("T|real %0.3f %0.3f %0.3f %0.3f", br::va[1], br::vq[0], br::vq[1], br::vd[1]);
    bi::va[1] = 40; bi::vq = '{41}; bi::vd = '{42}; bi::vd[0]++; $display("T|default %0d %0d %0d %0.3f", bi::va[1], bi::vq[0], bi::vd[0], br::va[1]);
    $finish;
  end
endmodule
"#;
    let expected = &[
        "slices '{2, 3} '{3, 4} '{5, 6} '{10, 11}",
        "slices '{7, 8} '{2, 3}",
        "character 98 99",
        "character ZbY ZbY",
        "character dQf 102",
        "character ghX ZbY",
        "character jWl 108",
        "packed 0530 30 6",
        "struct 7 8 x",
        "struct 9 6 yy",
        "row 8 3 9",
        "row 5 6",
        "row 1 3",
        "character Vqr stU",
        "bits 9008 010",
        "struct 1 p 3 e",
        "enum GREEN BLUE GREEN",
        "bound 155e5 2abc 0",
        "bound -3 2a00",
        "bound 7 8 x Zbcdefgh",
        "bound a500000000000000000000002 50",
        "string Zbcdefgh ijklmnopqr stuvwxyY 10 121",
        "handle 9 Object 1 1 1",
        "real 3.500 1.250 3.750 3.500",
        "default 40 41 43 3.500",
    ];
    check(design, expected);
    check(&format!("`define VARS\n{design}"), expected);
}

/// §7.10.1, §8.13, §8.25, §9.2.2.2.1: elements, rows and structs written or
/// appended through a typedef, a class that extends a specialization, and a
/// type argument spelled like the parameter (§23.9), and the `always_comb`
/// blocks and assignments that read them. Each case runs with one class or two
/// that declare the names, and with and without variables of these names in the
/// module.
#[test]
fn statics_through_every_name_of_the_class() {
    let design = r#"typedef struct {int a; string s;} us_t;
typedef struct {int a; string s;} T;
typedef struct packed {bit [3:0] h; bit [3:0] l;} TP;
class C #(int W = 8);
  static int dd[][2];
  static int d3[][2][2];
  static int qq[$][3];
  static us_t uq[$];
  static us_t um[int];
  static TP pm[int];
  static int q[$] = '{W, 2, 3};
endclass
class G #(int W = 8);
  static int md[int][3] = '{2: '{1, 2, W}};
  static int gq[$][3];
endclass
class P #(int W = 8);
  static int d[];
  static int di[int];
  static int pd[int][3];
  static int pq[$] = '{W, 2};
endclass
class PL extends P #(6);
endclass
class N;
  static us_t nu[$];
  static int nq[$][3];
  static int nm[int];
endclass
class A #(type T = byte, type TP = int);
  static T tq[$];
  static T tm[int];
  static T td[];
  static TP pp[$];
  static TP pa[int];
endclass
`ifdef TWO
class D;
  static int dd[][2];
  static int d3[][2][2];
  static int qq[$][3];
  static us_t uq[$];
  static us_t um[int];
  static TP pm[int];
  static int q[$];
  static int md[int][3];
  static int gq[$][3];
  static int d[];
  static int di[int];
  static int pd[int][3];
  static int pq[$];
  static us_t nu[$];
  static int nq[$][3];
  static int nm[int];
  static T tq[$];
  static T tm[int];
  static T td[];
  static TP pp[$];
  static TP pa[int];
endclass
`endif
module top;
`ifdef VARS
  int dd[][2], d3[][2][2], qq[$][3], q[$] = '{1, 1, 1}, md[int][3], gq[$][3];
  int d[], di[int], pd[int][3], pq[$] = '{1, 1}, nq[$][3], nm[int];
  us_t uq[$], um[int], nu[$];
  TP pm[int], pp[$], pa[int];
  T tq[$], tm[int], td[];
`endif
  typedef C #(5) c5;
  typedef C #() c0;
  typedef G #() g;
  typedef PL pl;
  typedef N n;
  typedef A #(T, TP) a;
  typedef int row_t[3];
  int s2[2] = '{7, 8};
  int s[2][3] = '{'{1, 1, 1}, '{7, 8, 9}};
  row_t r = '{4, 5, 6}, o;
  us_t v = '{3, "v"};
  T t = '{9, "t"};
  int c1, c2, c3, c4, c5q, a1, a2, a3, k1, runs;
  function automatic row_t twice(row_t x);
    foreach (x[i]) x[i] *= 2;
    return x;
  endfunction
  always_comb c1 = c5::um[1].a;
  always_comb c2 = c5::q[0];
  always_comb c3 = n::nm[3];
  always_comb c4 = pl::di[4];
  always_comb begin
    c5q = c5::q.size();
    runs++;
  end
  assign a1 = c5::pm[2].l;
  assign a2 = c0::um[1].a;
  assign a3 = PL::di[4];
  always @* k1 = c5::um[1].a;
  initial begin
    // The first use of the default specialization is a write of a row.
    g::md[7] = s[1];
    $display("T|first %0d %0d", g::md[7][2], g::md.num());
    // Rows of a fixed size.
    c5::dd = new[2];
    c5::dd[0][1] = 5;
    c5::dd[0][1] += 2;
    c5::dd[1][0]++;
    c5::dd[1][1] = 9;
    $display("T|rows %0d %0d %0d %0d", c5::dd[0][0], c5::dd[0][1], c5::dd[1][0], c5::dd[1][1]);
    c0::dd = new[3];
    c0::dd[1] = s2;
    c0::dd[2][0] = 4;
    c0::dd[5] = s2;
    $display("T|row %0d %0d %0d %0d", c0::dd[1][1], c0::dd[2][0], c0::dd.size(), c5::dd.size());
    c5::d3 = new[1];
    c5::d3[0][1][1] = 3;
    c5::d3[0][1][0] = c5::d3[0][1][1] + 1;
    $display("T|deep %0d %0d", c5::d3[0][1][1], c5::d3[0][1][0]);
    // Rows appended to a queue.
    c5::qq[0] = r;
    c5::qq[1] = s[1];
    c5::qq[2] = twice(r);
    c5::qq[9] = r;
    c5::qq[1][0] = 2;
    $display("T|append %0d %0d %0d %0d", c5::qq.size(), c5::qq[0][2], c5::qq[1][0], c5::qq[2][1]);
    n::nq[0] = s[1];
    n::nq[1] = n::nq[0];
    n::nq[$+1] = r;
    $display("T|plain %0d %0d %0d", n::nq.size(), n::nq[1][2], n::nq[2][0]);
    // Structs appended to a queue.
    n::nu[0] = v;
    n::nu[n::nu.size()] = '{6, "w"};
    N::nu[2] = n::nu[1];
    $display("T|structs %0d %0d %s", n::nu.size(), n::nu[1].a, n::nu[2].s);
    c0::uq.push_back(v);
    c0::uq[1] = '{4, "z"};
    c0::uq[7] = v;
    c5::uq[0] = v;
    $display("T|uq %0d %0d %s %0d", c0::uq.size(), c0::uq[1].a, c0::uq[1].s, c5::uq.size());
    // The statics of the specialization a plain class extends.
    PL::di[1] = 4;
    pl::d = new[2];
    pl::d[1] = 5;
    pl::pd[7] = '{7, 8, 9};
    pl::pq[1] = 3;
    pl::pq.push_back(1);
    $display("T|base %0d %0d %0d", pl::di[1], PL::d[1], pl::pd[7][2]);
    $display("T|store %0d %0d %0d", P #(6)::di[1], P #(6)::d[1], P #(6)::pd[7][1]);
    $display("T|pq %0d %0d %0d", P #(6)::pq[0], PL::pq[1], pl::pq.size());
    // Type arguments spelled like the parameters.
    a::tq.push_back(t);
    a::tq[0].a += 1;
    a::tm[4] = t;
    a::tm[5].s = "five";
    a::td = new[1];
    a::td[0] = a::tq[0];
    $display("T|types %0d %s %0d %s %0d", a::tq[0].a, a::tq[0].s, a::tm[4].a, a::tm[5].s, a::td[0].a);
    a::pp.push_back(8'h5a);
    a::pp[0].h = 1;
    a::pa[1] = 8'h34;
    a::pa[1].l = 9;
    $display("T|packed %h %h %h", a::pp[0], a::pa[1], a::pa[1].h);
    // Blocks that read them.
    #1 c5::um[1].a = 50;
    c5::q[0] = 51;
    n::nm[3] = 52;
    pl::di[4] = 53;
    c5::pm[2].l = 4;
    c0::um[1].a = 54;
    #1 $display("T|comb %0d %0d %0d %0d %0d", c1, c2, c3, c4, c5q);
    $display("T|assign %0d %0d %0d %0d", a1, a2, a3, k1);
    c5::um[1] = '{60, "x"};
    c5::q = '{61};
    n::nm.delete(3);
    P #(6)::di[4] = 63;
    c5::pm[2] = 8'h15;
    c0::um = '{1: '{64, "y"}};
    #1 $display("T|comb %0d %0d %0d %0d %0d", c1, c2, c3, c4, c5q);
    $display("T|assign %0d %0d %0d %0d", a1, a2, a3, k1);
    $finish;
  end
endmodule
"#;
    let expected = &[
        "first 9 2",
        "rows 0 7 1 9",
        "row 8 4 3 2",
        "deep 3 4",
        "append 3 6 2 10",
        "plain 3 9 4",
        "structs 3 6 w",
        "uq 2 4 z 1",
        "base 4 5 9",
        "store 4 5 8",
        "pq 6 3 3",
        "types 10 t 9 five 10",
        "packed 1a 39 3",
        "comb 50 51 52 53 3",
        "assign 4 54 53 50",
        "comb 60 61 0 63 1",
        "assign 5 64 63 60",
    ];
    for names in [
        "",
        "`define VARS\n",
        "`define TWO\n",
        "`define VARS\n`define TWO\n",
    ] {
        check(&format!("{names}{design}"), expected);
    }
}

/// §8.10, §8.25, §26.3: a task with a delay, other methods, a derived class
/// with default parameters, rows that a function returns or that `C#(5)::m[k]`
/// names, and `pkg::c_t::d`, with the same four sets of names.
#[test]
fn statics_in_methods_and_through_packages() {
    let design = r#"typedef struct {int a; string s;} us_t;
typedef int row_t[3];
typedef struct {int a; string s;} T;
typedef logic [11:0] U;
package pk;
  class E #(int W = 8);
    static int pd[];
    static string ps[];
    static int pm[int][3];
  endclass
  typedef E #(7) k7;
endpackage
class C #(int W = 8);
  static int md[int][3];
  static int qq[$][3];
  static int d[];
  static us_t uq[$];
  static task late();
    automatic us_t v = '{W, "x"};
    d = new[2];
    d[1] = W;
    d[0]++;
    md[7] = '{7, 8, 9};
    md[7][1] = 50;
    md[8][0] += W;
    qq.push_back('{1, 2, W});
    qq[0][1]++;
    uq.push_back(v);
    uq[0].a += 1;
    $display("T|task %0d %0d %0d %0d %0d", d[1], md[7][1], md[8][0], qq[0][1], uq[0].a);
    #1 d[0] += 3;
    md[7][2] = 51;
    uq[0].s = "late";
  endtask
  static function int total();
    total = d.sum();
    foreach (md[k, i]) total += md[k][i];
    foreach (qq[k, i]) total += qq[k][i];
  endfunction
  static function void now();
    d[1] += 100;
    md[7][0] = 52;
    qq[0][0] = W;
    uq[0].a = 53;
  endfunction
  function void inst();
    md[9][2] = W;
    qq[0][2] = 54;
  endfunction
  static function void whole();
    md = '{1: '{4, 5, W}, 3: '{6, 7, 8}};
  endfunction
  function void again();
    md = '{4: '{9, 10, W}};
  endfunction
endclass
class H #(int N = 1) extends C #(N + 1);
endclass
class B #(type T = byte, type U = int);
  static T bt[$];
  static U bu[$];
  static function void add(T t, U u);
    bt.push_back(t);
    bu.push_back(u);
  endfunction
endclass
class BE #(type T = byte) extends B #(T, U);
  static function void two(T t);
    add(t, 5);
    B #(T, U)::add(t, 16'hffff);
  endfunction
endclass
class N;
  static int d[];
  static int q[$];
  static us_t uq[$];
  static task late();
    automatic us_t v = '{4, "v"};
    uq.push_back(v);
    uq[0].a += 1;
    d[1] = 7;
    #1 $display("T|plain %0d %0d", uq[0].a, d[1]);
  endtask
endclass
`ifdef TWO
class D;
  static int md[int][3];
  static int qq[$][3];
  static int d[];
  static int q[$];
  static us_t uq[$];
  static int pd[];
  static string ps[];
  static int pm[int][3];
  static T bt[$];
  static U bu[$];
endclass
`endif
module top;
`ifdef VARS
  int md[int][3], qq[$][3], d[], q[$];
  us_t uq[$];
  int pd[], pm[int][3];
  string ps[];
  T bt[$];
  U bu[$];
`endif
  typedef C #(5) c5;
  typedef H #() h0;
  row_t r = '{4, 5, 6}, o;
  C #(5) x;
  typedef B #(T, U) b;
  typedef BE #(T) be;
  T t = '{9, "t"};
  int sums;
  function automatic row_t twice(row_t x);
    foreach (x[i]) x[i] *= 2;
    return x;
  endfunction
  initial begin
    c5::late();
    $display("T|total %0d %0d", c5::total(), C #(5)::total());
    c5::now();
    x = new;
    x.inst();
    $display("T|rows %0d %0d %0d %0d", c5::md[7][0], c5::md[7][2], c5::md[9][2], c5::md.num());
    $display("T|queue %0d %0d %0d %0d", c5::qq[0][0], c5::qq[0][2], c5::d[0], c5::d[1]);
    $display("T|struct %0d %s", c5::uq[0].a, c5::uq[0].s);
    // The default specialization of a class that extends another one.
    h0::d = new[2];
    h0::d[1] = 4;
    h0::md[3] = r;
    h0::md[3][1] = 55;
    $display("T|derived %0d %0d %0d %0d", h0::d.size(), C #(2)::d[1], C #(2)::md[3][1], h0::md.num());
    // A class without parameters.
    N::d = new[3];
    N::d[2] = 6;
    N::q.push_back(5);
    N::q[0] += 3;
    sums = N::d.sum();
    $display("T|sum %0d %0d %0d", sums, N::q.sum(), N::d.sum() with (item + 1));
    N::late();
    // Rows through the specialization and from a function.
    C #(5)::md[2] = r;
    o = c5::md[2];
    C #(5)::md[4] = twice(r);
    c5::md[5] = twice(o);
    C #(5)::qq[1] = '{7, 8, 9};
    C #(5)::qq[2] = c5::md[4];
    o = C #(5)::md[4];
    $display("T|direct %0d %0d %0d %0d", c5::md[2][2], c5::md[4][1], c5::md[5][0], o[2]);
    $display("T|direct %0d %0d %0d", c5::qq.size(), c5::qq[1][2], C #(5)::qq[2][0]);
    // A pattern for the whole array in a method.
    c5::whole();
    $display("T|whole %0d %0d %0d", c5::md.num(), c5::md[1][2], c5::md[3][0]);
    x.again();
    $display("T|whole %0d %0d %0d", c5::md.num(), c5::md[4][0], c5::md.exists(1));
    // A typedef named through its package.
    pk::k7::pd = new[2];
    pk::k7::pd[1] = 4;
    pk::k7::pd[1] += 1;
    pk::k7::ps = new[3];
    pk::k7::ps[2] = "two";
    pk::k7::pm[1] = r;
    $display("T|package %0d %0d %0d", pk::k7::pd.size(), pk::k7::pd[1], pk::k7::pm[1][2]);
    $display("T|package %0d %s", pk::k7::ps.size(), pk::k7::ps[2]);
    pk::k7::pd = '{6, 7, 8};
    $display("T|package %0d %0d", pk::k7::pd.size(), pk::k7::pd[2]);
    // Type arguments spelled like the parameters, in a derived class too.
    be::two(t);
    b::add(t, 3);
    $display("T|types %0d %h %h %h", b::bu.size(), b::bu[0], b::bu[1], b::bu[2]);
    $display("T|types %0d %0d %s", b::bt.size(), be::bt[2].a, b::bt[1].s);
    $finish;
  end
endmodule
"#;
    let expected = &[
        "task 5 50 5 3 6",
        "total 131 131",
        "rows 52 51 5 3",
        "queue 5 54 4 105",
        "struct 53 late",
        "derived 2 4 55 1",
        "sum 6 8 9",
        "plain 5 7",
        "direct 6 10 8 12",
        "direct 3 9 8",
        "whole 2 5 6",
        "whole 1 9 0",
        "package 2 5 6",
        "package 3 two",
        "package 3 8",
        "types 3 005 fff 003",
        "types 3 9 t",
    ];
    for names in [
        "",
        "`define VARS\n",
        "`define TWO\n",
        "`define VARS\n`define TWO\n",
    ] {
        check(&format!("{names}{design}"), expected);
    }
}

/// §7.6, §6.16: rows of ints, strings and reals in queues, dynamic and
/// associative arrays, of a class and of the module, from a function and from a
/// variable. `_up` rows are declared `[3]`, `_down` rows `[2:0]`, and every
/// source runs the other way.
#[test]
fn rows_are_copied_left_to_right() {
    let design = r#"class C #(int W = 8);
  static int qiu[$][3]; static int diu[][3]; static int aiu[int][3];
  static int qin[$][2:0]; static int din[][2:0]; static int ain[int][2:0];
  static string qsu[$][3]; static string dsu[][3]; static string asu[int][3];
  static string qsn[$][2:0]; static string dsn[][2:0]; static string asn[int][2:0];
  static real qru[$][3]; static real dru[][3]; static real aru[int][3];
  static real qrn[$][2:0]; static real drn[][2:0]; static real arn[int][2:0];
  static int g[$][2][1:0]; static int h[int][2][1:0]; static int e[$][2:0];
endclass
class N;
  static int pqiu[$][3]; static int pdiu[][3]; static int paiu[int][3];
  static int pqin[$][2:0]; static int pdin[][2:0]; static int pain[int][2:0];
  static string pqsu[$][3]; static string pdsu[][3]; static string pasu[int][3];
  static string pqsn[$][2:0]; static string pdsn[][2:0]; static string pasn[int][2:0];
  static real pqru[$][3]; static real pdru[][3]; static real paru[int][3];
  static real pqrn[$][2:0]; static real pdrn[][2:0]; static real parn[int][2:0];
  static int pg[$][2][1:0]; static int ph[int][2][1:0]; static int pe[$][2:0];
endclass
`ifdef TWO
class N2;
  static int qiu[$][3]; static int diu[][3]; static int aiu[int][3];
  static int qin[$][2:0]; static int din[][2:0]; static int ain[int][2:0];
  static string qsu[$][3]; static string dsu[][3]; static string asu[int][3];
  static string qsn[$][2:0]; static string dsn[][2:0]; static string asn[int][2:0];
  static real qru[$][3]; static real dru[][3]; static real aru[int][3];
  static real qrn[$][2:0]; static real drn[][2:0]; static real arn[int][2:0];
  static int g[$][2][1:0]; static int h[int][2][1:0]; static int e[$][2:0];
  static int pqiu[$][3]; static int pdiu[][3]; static int paiu[int][3];
  static int pqin[$][2:0]; static int pdin[][2:0]; static int pain[int][2:0];
  static string pqsu[$][3]; static string pdsu[][3]; static string pasu[int][3];
  static string pqsn[$][2:0]; static string pdsn[][2:0]; static string pasn[int][2:0];
  static real pqru[$][3]; static real pdru[][3]; static real paru[int][3];
  static real pqrn[$][2:0]; static real pdrn[][2:0]; static real parn[int][2:0];
  static int pg[$][2][1:0]; static int ph[int][2][1:0]; static int pe[$][2:0];
endclass
`endif
module top;
  typedef C #(5) c5;
`ifdef VARS
  int qiu[$][3]; int diu[][3]; int aiu[int][3];
  int qin[$][2:0]; int din[][2:0]; int ain[int][2:0];
  string qsu[$][3]; string dsu[][3]; string asu[int][3];
  string qsn[$][2:0]; string dsn[][2:0]; string asn[int][2:0];
  real qru[$][3]; real dru[][3]; real aru[int][3];
  real qrn[$][2:0]; real drn[][2:0]; real arn[int][2:0];
  int g[$][2][1:0]; int h[int][2][1:0]; int e[$][2:0];
`endif
  int mqiu[$][3]; int mdiu[][3]; int maiu[int][3];
  int mqin[$][2:0]; int mdin[][2:0]; int main[int][2:0];
  string mqsu[$][3]; string mdsu[][3]; string masu[int][3];
  string mqsn[$][2:0]; string mdsn[][2:0]; string masn[int][2:0];
  real mqru[$][3]; real mdru[][3]; real maru[int][3];
  real mqrn[$][2:0]; real mdrn[][2:0]; real marn[int][2:0];
  int mg[$][2][1:0]; int mh[int][2][1:0]; int me[$][2:0];
  typedef int iu_t[3];
  function automatic iu_t fiu(int b); fiu[0] = b + 0; fiu[1] = b + 1; fiu[2] = b + 2; endfunction
  typedef int in_t[2:0];
  function automatic in_t fin(int b); fin[2] = b + 0; fin[1] = b + 1; fin[0] = b + 2; endfunction
  typedef string su_t[3];
  function automatic su_t fsu(string b); fsu[0] = {b}; fsu[1] = {b, b}; fsu[2] = {b, b, b}; endfunction
  typedef string sn_t[2:0];
  function automatic sn_t fsn(string b); fsn[2] = {b}; fsn[1] = {b, b}; fsn[0] = {b, b, b}; endfunction
  typedef real ru_t[3];
  function automatic ru_t fru(int b); fru[0] = b + 0.5; fru[1] = b + 1.5; fru[2] = b + 2.5; endfunction
  typedef real rn_t[2:0];
  function automatic rn_t frn(int b); frn[2] = b + 0.5; frn[1] = b + 1.5; frn[0] = b + 2.5; endfunction
  typedef int g_t[2][1:0];
  iu_t viu; in_t vin; su_t vsu; sn_t vsn; ru_t vru; rn_t vrn; g_t vg; int w[$][2][1:0];
  initial begin
    c5::qiu[0] = fin(20); vin = fin(25); c5::qiu[1] = vin;
    N::pqiu[0] = fin(40); vin = fin(45); N::pqiu[1] = vin;
    viu = fiu(60); mqiu.push_back(viu); mqiu.push_back(viu); mqiu[0] = fin(60); vin = fin(65); mqiu[1] = vin;
    $display("T|queue_up %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::qiu[0][0], c5::qiu[0][1], c5::qiu[0][2], c5::qiu[1][0], c5::qiu[1][1], c5::qiu[1][2],
      N::pqiu[0][0], N::pqiu[0][1], N::pqiu[0][2], N::pqiu[1][0], N::pqiu[1][1], N::pqiu[1][2],
      mqiu[0][0], mqiu[0][1], mqiu[0][2], mqiu[1][0], mqiu[1][1], mqiu[1][2]);
    c5::diu = new[2];
    c5::diu[0] = fin(80); vin = fin(85); c5::diu[1] = vin;
    N::pdiu = new[2];
    N::pdiu[0] = fin(100); vin = fin(105); N::pdiu[1] = vin;
    mdiu = new[2];
    mdiu[0] = fin(120); vin = fin(125); mdiu[1] = vin;
    $display("T|dynamic_up %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::diu[0][0], c5::diu[0][1], c5::diu[0][2], c5::diu[1][0], c5::diu[1][1], c5::diu[1][2],
      N::pdiu[0][0], N::pdiu[0][1], N::pdiu[0][2], N::pdiu[1][0], N::pdiu[1][1], N::pdiu[1][2],
      mdiu[0][0], mdiu[0][1], mdiu[0][2], mdiu[1][0], mdiu[1][1], mdiu[1][2]);
    c5::aiu[0] = fin(140); vin = fin(145); c5::aiu[1] = vin;
    N::paiu[0] = fin(160); vin = fin(165); N::paiu[1] = vin;
    maiu[0] = fin(180); vin = fin(185); maiu[1] = vin;
    $display("T|associative_up %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::aiu[0][0], c5::aiu[0][1], c5::aiu[0][2], c5::aiu[1][0], c5::aiu[1][1], c5::aiu[1][2],
      N::paiu[0][0], N::paiu[0][1], N::paiu[0][2], N::paiu[1][0], N::paiu[1][1], N::paiu[1][2],
      maiu[0][0], maiu[0][1], maiu[0][2], maiu[1][0], maiu[1][1], maiu[1][2]);
    c5::qin[0] = fiu(200); viu = fiu(205); c5::qin[1] = viu;
    N::pqin[0] = fiu(220); viu = fiu(225); N::pqin[1] = viu;
    vin = fin(240); mqin.push_back(vin); mqin.push_back(vin); mqin[0] = fiu(240); viu = fiu(245); mqin[1] = viu;
    $display("T|queue_down %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::qin[0][2], c5::qin[0][1], c5::qin[0][0], c5::qin[1][2], c5::qin[1][1], c5::qin[1][0],
      N::pqin[0][2], N::pqin[0][1], N::pqin[0][0], N::pqin[1][2], N::pqin[1][1], N::pqin[1][0],
      mqin[0][2], mqin[0][1], mqin[0][0], mqin[1][2], mqin[1][1], mqin[1][0]);
    c5::din = new[2];
    c5::din[0] = fiu(20); viu = fiu(25); c5::din[1] = viu;
    N::pdin = new[2];
    N::pdin[0] = fiu(40); viu = fiu(45); N::pdin[1] = viu;
    mdin = new[2];
    mdin[0] = fiu(60); viu = fiu(65); mdin[1] = viu;
    $display("T|dynamic_down %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::din[0][2], c5::din[0][1], c5::din[0][0], c5::din[1][2], c5::din[1][1], c5::din[1][0],
      N::pdin[0][2], N::pdin[0][1], N::pdin[0][0], N::pdin[1][2], N::pdin[1][1], N::pdin[1][0],
      mdin[0][2], mdin[0][1], mdin[0][0], mdin[1][2], mdin[1][1], mdin[1][0]);
    c5::ain[0] = fiu(80); viu = fiu(85); c5::ain[1] = viu;
    N::pain[0] = fiu(100); viu = fiu(105); N::pain[1] = viu;
    main[0] = fiu(120); viu = fiu(125); main[1] = viu;
    $display("T|associative_down %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d",
      c5::ain[0][2], c5::ain[0][1], c5::ain[0][0], c5::ain[1][2], c5::ain[1][1], c5::ain[1][0],
      N::pain[0][2], N::pain[0][1], N::pain[0][0], N::pain[1][2], N::pain[1][1], N::pain[1][0],
      main[0][2], main[0][1], main[0][0], main[1][2], main[1][1], main[1][0]);
    c5::qsu[0] = fsn("n"); vsn = fsn("o"); c5::qsu[1] = vsn;
    N::pqsu[0] = fsn("o"); vsn = fsn("p"); N::pqsu[1] = vsn;
    vsu = fsu("p"); mqsu.push_back(vsu); mqsu.push_back(vsu); mqsu[0] = fsn("p"); vsn = fsn("q"); mqsu[1] = vsn;
    $display("T|queue_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::qsu[0][0], c5::qsu[0][1], c5::qsu[0][2], c5::qsu[1][0], c5::qsu[1][1], c5::qsu[1][2],
      N::pqsu[0][0], N::pqsu[0][1], N::pqsu[0][2], N::pqsu[1][0], N::pqsu[1][1], N::pqsu[1][2],
      mqsu[0][0], mqsu[0][1], mqsu[0][2], mqsu[1][0], mqsu[1][1], mqsu[1][2]);
    c5::dsu = new[2];
    c5::dsu[0] = fsn("q"); vsn = fsn("r"); c5::dsu[1] = vsn;
    N::pdsu = new[2];
    N::pdsu[0] = fsn("r"); vsn = fsn("s"); N::pdsu[1] = vsn;
    mdsu = new[2];
    mdsu[0] = fsn("s"); vsn = fsn("t"); mdsu[1] = vsn;
    $display("T|dynamic_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::dsu[0][0], c5::dsu[0][1], c5::dsu[0][2], c5::dsu[1][0], c5::dsu[1][1], c5::dsu[1][2],
      N::pdsu[0][0], N::pdsu[0][1], N::pdsu[0][2], N::pdsu[1][0], N::pdsu[1][1], N::pdsu[1][2],
      mdsu[0][0], mdsu[0][1], mdsu[0][2], mdsu[1][0], mdsu[1][1], mdsu[1][2]);
    c5::asu[0] = fsn("t"); vsn = fsn("u"); c5::asu[1] = vsn;
    N::pasu[0] = fsn("u"); vsn = fsn("v"); N::pasu[1] = vsn;
    masu[0] = fsn("v"); vsn = fsn("w"); masu[1] = vsn;
    $display("T|associative_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::asu[0][0], c5::asu[0][1], c5::asu[0][2], c5::asu[1][0], c5::asu[1][1], c5::asu[1][2],
      N::pasu[0][0], N::pasu[0][1], N::pasu[0][2], N::pasu[1][0], N::pasu[1][1], N::pasu[1][2],
      masu[0][0], masu[0][1], masu[0][2], masu[1][0], masu[1][1], masu[1][2]);
    c5::qsn[0] = fsu("w"); vsu = fsu("x"); c5::qsn[1] = vsu;
    N::pqsn[0] = fsu("x"); vsu = fsu("y"); N::pqsn[1] = vsu;
    vsn = fsn("a"); mqsn.push_back(vsn); mqsn.push_back(vsn); mqsn[0] = fsu("a"); vsu = fsu("b"); mqsn[1] = vsu;
    $display("T|queue_down %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::qsn[0][2], c5::qsn[0][1], c5::qsn[0][0], c5::qsn[1][2], c5::qsn[1][1], c5::qsn[1][0],
      N::pqsn[0][2], N::pqsn[0][1], N::pqsn[0][0], N::pqsn[1][2], N::pqsn[1][1], N::pqsn[1][0],
      mqsn[0][2], mqsn[0][1], mqsn[0][0], mqsn[1][2], mqsn[1][1], mqsn[1][0]);
    c5::dsn = new[2];
    c5::dsn[0] = fsu("b"); vsu = fsu("c"); c5::dsn[1] = vsu;
    N::pdsn = new[2];
    N::pdsn[0] = fsu("c"); vsu = fsu("d"); N::pdsn[1] = vsu;
    mdsn = new[2];
    mdsn[0] = fsu("d"); vsu = fsu("e"); mdsn[1] = vsu;
    $display("T|dynamic_down %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::dsn[0][2], c5::dsn[0][1], c5::dsn[0][0], c5::dsn[1][2], c5::dsn[1][1], c5::dsn[1][0],
      N::pdsn[0][2], N::pdsn[0][1], N::pdsn[0][0], N::pdsn[1][2], N::pdsn[1][1], N::pdsn[1][0],
      mdsn[0][2], mdsn[0][1], mdsn[0][0], mdsn[1][2], mdsn[1][1], mdsn[1][0]);
    c5::asn[0] = fsu("e"); vsu = fsu("f"); c5::asn[1] = vsu;
    N::pasn[0] = fsu("f"); vsu = fsu("g"); N::pasn[1] = vsu;
    masn[0] = fsu("g"); vsu = fsu("h"); masn[1] = vsu;
    $display("T|associative_down %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::asn[0][2], c5::asn[0][1], c5::asn[0][0], c5::asn[1][2], c5::asn[1][1], c5::asn[1][0],
      N::pasn[0][2], N::pasn[0][1], N::pasn[0][0], N::pasn[1][2], N::pasn[1][1], N::pasn[1][0],
      masn[0][2], masn[0][1], masn[0][0], masn[1][2], masn[1][1], masn[1][0]);
    c5::qru[0] = frn(80); vrn = frn(85); c5::qru[1] = vrn;
    N::pqru[0] = frn(100); vrn = frn(105); N::pqru[1] = vrn;
    vru = fru(120); mqru.push_back(vru); mqru.push_back(vru); mqru[0] = frn(120); vrn = frn(125); mqru[1] = vrn;
    $display("T|queue_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::qru[0][0], c5::qru[0][1], c5::qru[0][2], c5::qru[1][0], c5::qru[1][1], c5::qru[1][2],
      N::pqru[0][0], N::pqru[0][1], N::pqru[0][2], N::pqru[1][0], N::pqru[1][1], N::pqru[1][2],
      mqru[0][0], mqru[0][1], mqru[0][2], mqru[1][0], mqru[1][1], mqru[1][2]);
    c5::dru = new[2];
    c5::dru[0] = frn(140); vrn = frn(145); c5::dru[1] = vrn;
    N::pdru = new[2];
    N::pdru[0] = frn(160); vrn = frn(165); N::pdru[1] = vrn;
    mdru = new[2];
    mdru[0] = frn(180); vrn = frn(185); mdru[1] = vrn;
    $display("T|dynamic_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::dru[0][0], c5::dru[0][1], c5::dru[0][2], c5::dru[1][0], c5::dru[1][1], c5::dru[1][2],
      N::pdru[0][0], N::pdru[0][1], N::pdru[0][2], N::pdru[1][0], N::pdru[1][1], N::pdru[1][2],
      mdru[0][0], mdru[0][1], mdru[0][2], mdru[1][0], mdru[1][1], mdru[1][2]);
    c5::aru[0] = frn(200); vrn = frn(205); c5::aru[1] = vrn;
    N::paru[0] = frn(220); vrn = frn(225); N::paru[1] = vrn;
    maru[0] = frn(240); vrn = frn(245); maru[1] = vrn;
    $display("T|associative_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::aru[0][0], c5::aru[0][1], c5::aru[0][2], c5::aru[1][0], c5::aru[1][1], c5::aru[1][2],
      N::paru[0][0], N::paru[0][1], N::paru[0][2], N::paru[1][0], N::paru[1][1], N::paru[1][2],
      maru[0][0], maru[0][1], maru[0][2], maru[1][0], maru[1][1], maru[1][2]);
    c5::qrn[0] = fru(20); vru = fru(25); c5::qrn[1] = vru;
    N::pqrn[0] = fru(40); vru = fru(45); N::pqrn[1] = vru;
    vrn = frn(60); mqrn.push_back(vrn); mqrn.push_back(vrn); mqrn[0] = fru(60); vru = fru(65); mqrn[1] = vru;
    $display("T|queue_down %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::qrn[0][2], c5::qrn[0][1], c5::qrn[0][0], c5::qrn[1][2], c5::qrn[1][1], c5::qrn[1][0],
      N::pqrn[0][2], N::pqrn[0][1], N::pqrn[0][0], N::pqrn[1][2], N::pqrn[1][1], N::pqrn[1][0],
      mqrn[0][2], mqrn[0][1], mqrn[0][0], mqrn[1][2], mqrn[1][1], mqrn[1][0]);
    c5::drn = new[2];
    c5::drn[0] = fru(80); vru = fru(85); c5::drn[1] = vru;
    N::pdrn = new[2];
    N::pdrn[0] = fru(100); vru = fru(105); N::pdrn[1] = vru;
    mdrn = new[2];
    mdrn[0] = fru(120); vru = fru(125); mdrn[1] = vru;
    $display("T|dynamic_down %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::drn[0][2], c5::drn[0][1], c5::drn[0][0], c5::drn[1][2], c5::drn[1][1], c5::drn[1][0],
      N::pdrn[0][2], N::pdrn[0][1], N::pdrn[0][0], N::pdrn[1][2], N::pdrn[1][1], N::pdrn[1][0],
      mdrn[0][2], mdrn[0][1], mdrn[0][0], mdrn[1][2], mdrn[1][1], mdrn[1][0]);
    c5::arn[0] = fru(140); vru = fru(145); c5::arn[1] = vru;
    N::parn[0] = fru(160); vru = fru(165); N::parn[1] = vru;
    marn[0] = fru(180); vru = fru(185); marn[1] = vru;
    $display("T|associative_down %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::arn[0][2], c5::arn[0][1], c5::arn[0][0], c5::arn[1][2], c5::arn[1][1], c5::arn[1][0],
      N::parn[0][2], N::parn[0][1], N::parn[0][0], N::parn[1][2], N::parn[1][1], N::parn[1][0],
      marn[0][2], marn[0][1], marn[0][0], marn[1][2], marn[1][1], marn[1][0]);
    vg = '{'{11, 12}, '{13, 14}}; c5::g[0] = vg; w = c5::g; w[0][1][0] = 19; c5::g = w; c5::h[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", c5::g.size(), c5::g[0][0][1], c5::g[0][0][0], c5::g[0][1][1], c5::g[0][1][0]);
    foreach (c5::h[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, c5::h[i][j][l]);
    vin = fin(15); c5::e.push_back(vin); c5::e[0] = '{15, 1, 2}; c5::e[0] = vin; c5::e[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", c5::e[0] == vin, c5::e[0][2], c5::e[0][1], c5::e[0][0]);
    vg = '{'{21, 22}, '{23, 24}}; N::pg[0] = vg; w = N::pg; w[0][1][0] = 29; N::pg = w; N::ph[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", N::pg.size(), N::pg[0][0][1], N::pg[0][0][0], N::pg[0][1][1], N::pg[0][1][0]);
    foreach (N::ph[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, N::ph[i][j][l]);
    vin = fin(25); N::pe.push_back(vin); N::pe[0] = '{25, 1, 2}; N::pe[0] = vin; N::pe[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", N::pe[0] == vin, N::pe[0][2], N::pe[0][1], N::pe[0][0]);
    vg = '{'{31, 32}, '{33, 34}}; mg[0] = vg; w = mg; w[0][1][0] = 39; mg = w; mh[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", mg.size(), mg[0][0][1], mg[0][0][0], mg[0][1][1], mg[0][1][0]);
    foreach (mh[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, mh[i][j][l]);
    vin = fin(35); me.push_back(vin); me[0] = '{35, 1, 2}; me[0] = vin; me[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", me[0] == vin, me[0][2], me[0][1], me[0][0]);
  end
endmodule
"#;
    let expected = &[
        "queue_up 20 21 22 25 26 27 40 41 42 45 46 47 60 61 62 65 66 67",
        "dynamic_up 80 81 82 85 86 87 100 101 102 105 106 107 120 121 122 125 126 127",
        "associative_up 140 141 142 145 146 147 160 161 162 165 166 167 180 181 182 185 186 187",
        "queue_down 200 201 202 205 206 207 220 221 222 225 226 227 240 241 242 245 246 247",
        "dynamic_down 20 21 22 25 26 27 40 41 42 45 46 47 60 61 62 65 66 67",
        "associative_down 80 81 82 85 86 87 100 101 102 105 106 107 120 121 122 125 126 127",
        "queue_up n nn nnn o oo ooo o oo ooo p pp ppp p pp ppp q qq qqq",
        "dynamic_up q qq qqq r rr rrr r rr rrr s ss sss s ss sss t tt ttt",
        "associative_up t tt ttt u uu uuu u uu uuu v vv vvv v vv vvv w ww www",
        "queue_down w ww www x xx xxx x xx xxx y yy yyy a aa aaa b bb bbb",
        "dynamic_down b bb bbb c cc ccc c cc ccc d dd ddd d dd ddd e ee eee",
        "associative_down e ee eee f ff fff f ff fff g gg ggg g gg ggg h hh hhh",
        "queue_up 80.5 81.5 82.5 85.5 86.5 87.5 100.5 101.5 102.5 105.5 106.5 107.5 120.5 121.5 122.5 125.5 126.5 127.5",
        "dynamic_up 140.5 141.5 142.5 145.5 146.5 147.5 160.5 161.5 162.5 165.5 166.5 167.5 180.5 181.5 182.5 185.5 186.5 187.5",
        "associative_up 200.5 201.5 202.5 205.5 206.5 207.5 220.5 221.5 222.5 225.5 226.5 227.5 240.5 241.5 242.5 245.5 246.5 247.5",
        "queue_down 20.5 21.5 22.5 25.5 26.5 27.5 40.5 41.5 42.5 45.5 46.5 47.5 60.5 61.5 62.5 65.5 66.5 67.5",
        "dynamic_down 80.5 81.5 82.5 85.5 86.5 87.5 100.5 101.5 102.5 105.5 106.5 107.5 120.5 121.5 122.5 125.5 126.5 127.5",
        "associative_down 140.5 141.5 142.5 145.5 146.5 147.5 160.5 161.5 162.5 165.5 166.5 167.5 180.5 181.5 182.5 185.5 186.5 187.5",
        "two 1 11 12 13 19",
        "each 7 0 1 11",
        "each 7 0 0 12",
        "each 7 1 1 13",
        "each 7 1 0 14",
        "equal 0 15 9 17",
        "two 1 21 22 23 29",
        "each 7 0 1 21",
        "each 7 0 0 22",
        "each 7 1 1 23",
        "each 7 1 0 24",
        "equal 0 25 9 27",
        "two 1 31 32 33 39",
        "each 7 0 1 31",
        "each 7 0 0 32",
        "each 7 1 1 33",
        "each 7 1 0 34",
        "equal 0 35 9 37",
    ];
    for names in [
        "",
        "`define VARS\n",
        "`define TWO\n",
        "`define VARS\n`define TWO\n",
    ] {
        check(&format!("{names}{design}"), expected);
    }
}
