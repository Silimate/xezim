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
  static string qsu[$][3]; static string dsu[][3]; static string asu[int][3];
  static real qru[$][3]; static real dru[][3]; static real aru[int][3];
  static int g[$][2][2]; static int h[int][2][2]; static int e[$][3];
endclass
class N;
  static int pqiu[$][3]; static int pdiu[][3]; static int paiu[int][3];
  static string pqsu[$][3]; static string pdsu[][3]; static string pasu[int][3];
  static real pqru[$][3]; static real pdru[][3]; static real paru[int][3];
  static int pg[$][2][2]; static int ph[int][2][2]; static int pe[$][3];
endclass
`ifdef TWO
class N2;
  static int qiu[$][3]; static int diu[][3]; static int aiu[int][3];
  static string qsu[$][3]; static string dsu[][3]; static string asu[int][3];
  static real qru[$][3]; static real dru[][3]; static real aru[int][3];
  static int g[$][2][2]; static int h[int][2][2]; static int e[$][3];
  static int pqiu[$][3]; static int pdiu[][3]; static int paiu[int][3];
  static string pqsu[$][3]; static string pdsu[][3]; static string pasu[int][3];
  static real pqru[$][3]; static real pdru[][3]; static real paru[int][3];
  static int pg[$][2][2]; static int ph[int][2][2]; static int pe[$][3];
endclass
`endif
module top;
  typedef C #(5) c5;
`ifdef VARS
  int qiu[$][3]; int diu[][3]; int aiu[int][3];
  string qsu[$][3]; string dsu[][3]; string asu[int][3];
  real qru[$][3]; real dru[][3]; real aru[int][3];
  int g[$][2][2]; int h[int][2][2]; int e[$][3];
`endif
  int mqiu[$][3]; int mdiu[][3]; int maiu[int][3];
  int mqin[$][2:0]; int mdin[][2:0]; string mqsu[$][3];
  string mdsu[][3]; string masu[int][3]; string mqsn[$][2:0];
  string mdsn[][2:0]; real mqru[$][3]; real mdru[][3];
  real maru[int][3]; real mqrn[$][2:0]; real mdrn[][2:0];
  int mg[$][2][2]; int mh[int][2][2]; int me[$][3];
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
  typedef int g_t[2][2];
  iu_t viu; in_t vin; su_t vsu; sn_t vsn; ru_t vru; rn_t vrn; g_t vg; int w[$][2][2];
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
    vin = fin(200); mqin.push_back(vin); mqin.push_back(vin); mqin[0] = fiu(200); viu = fiu(205); mqin[1] = viu;
    $display("T|queue_down %0d %0d %0d %0d %0d %0d",
      mqin[0][2], mqin[0][1], mqin[0][0], mqin[1][2], mqin[1][1], mqin[1][0]);
    mdin = new[2];
    mdin[0] = fiu(220); viu = fiu(225); mdin[1] = viu;
    $display("T|dynamic_down %0d %0d %0d %0d %0d %0d",
      mdin[0][2], mdin[0][1], mdin[0][0], mdin[1][2], mdin[1][1], mdin[1][0]);
    c5::qsu[0] = fsn("x"); vsn = fsn("y"); c5::qsu[1] = vsn;
    N::pqsu[0] = fsn("a"); vsn = fsn("b"); N::pqsu[1] = vsn;
    vsu = fsu("b"); mqsu.push_back(vsu); mqsu.push_back(vsu); mqsu[0] = fsn("b"); vsn = fsn("c"); mqsu[1] = vsn;
    $display("T|queue_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::qsu[0][0], c5::qsu[0][1], c5::qsu[0][2], c5::qsu[1][0], c5::qsu[1][1], c5::qsu[1][2],
      N::pqsu[0][0], N::pqsu[0][1], N::pqsu[0][2], N::pqsu[1][0], N::pqsu[1][1], N::pqsu[1][2],
      mqsu[0][0], mqsu[0][1], mqsu[0][2], mqsu[1][0], mqsu[1][1], mqsu[1][2]);
    c5::dsu = new[2];
    c5::dsu[0] = fsn("c"); vsn = fsn("d"); c5::dsu[1] = vsn;
    N::pdsu = new[2];
    N::pdsu[0] = fsn("d"); vsn = fsn("e"); N::pdsu[1] = vsn;
    mdsu = new[2];
    mdsu[0] = fsn("e"); vsn = fsn("f"); mdsu[1] = vsn;
    $display("T|dynamic_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::dsu[0][0], c5::dsu[0][1], c5::dsu[0][2], c5::dsu[1][0], c5::dsu[1][1], c5::dsu[1][2],
      N::pdsu[0][0], N::pdsu[0][1], N::pdsu[0][2], N::pdsu[1][0], N::pdsu[1][1], N::pdsu[1][2],
      mdsu[0][0], mdsu[0][1], mdsu[0][2], mdsu[1][0], mdsu[1][1], mdsu[1][2]);
    c5::asu[0] = fsn("f"); vsn = fsn("g"); c5::asu[1] = vsn;
    N::pasu[0] = fsn("g"); vsn = fsn("h"); N::pasu[1] = vsn;
    masu[0] = fsn("h"); vsn = fsn("i"); masu[1] = vsn;
    $display("T|associative_up %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s %s",
      c5::asu[0][0], c5::asu[0][1], c5::asu[0][2], c5::asu[1][0], c5::asu[1][1], c5::asu[1][2],
      N::pasu[0][0], N::pasu[0][1], N::pasu[0][2], N::pasu[1][0], N::pasu[1][1], N::pasu[1][2],
      masu[0][0], masu[0][1], masu[0][2], masu[1][0], masu[1][1], masu[1][2]);
    vsn = fsn("i"); mqsn.push_back(vsn); mqsn.push_back(vsn); mqsn[0] = fsu("i"); vsu = fsu("j"); mqsn[1] = vsu;
    $display("T|queue_down %s %s %s %s %s %s",
      mqsn[0][2], mqsn[0][1], mqsn[0][0], mqsn[1][2], mqsn[1][1], mqsn[1][0]);
    mdsn = new[2];
    mdsn[0] = fsu("j"); vsu = fsu("k"); mdsn[1] = vsu;
    $display("T|dynamic_down %s %s %s %s %s %s",
      mdsn[0][2], mdsn[0][1], mdsn[0][0], mdsn[1][2], mdsn[1][1], mdsn[1][0]);
    c5::qru[0] = frn(110); vrn = frn(115); c5::qru[1] = vrn;
    N::pqru[0] = frn(130); vrn = frn(135); N::pqru[1] = vrn;
    vru = fru(150); mqru.push_back(vru); mqru.push_back(vru); mqru[0] = frn(150); vrn = frn(155); mqru[1] = vrn;
    $display("T|queue_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::qru[0][0], c5::qru[0][1], c5::qru[0][2], c5::qru[1][0], c5::qru[1][1], c5::qru[1][2],
      N::pqru[0][0], N::pqru[0][1], N::pqru[0][2], N::pqru[1][0], N::pqru[1][1], N::pqru[1][2],
      mqru[0][0], mqru[0][1], mqru[0][2], mqru[1][0], mqru[1][1], mqru[1][2]);
    c5::dru = new[2];
    c5::dru[0] = frn(170); vrn = frn(175); c5::dru[1] = vrn;
    N::pdru = new[2];
    N::pdru[0] = frn(190); vrn = frn(195); N::pdru[1] = vrn;
    mdru = new[2];
    mdru[0] = frn(210); vrn = frn(215); mdru[1] = vrn;
    $display("T|dynamic_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::dru[0][0], c5::dru[0][1], c5::dru[0][2], c5::dru[1][0], c5::dru[1][1], c5::dru[1][2],
      N::pdru[0][0], N::pdru[0][1], N::pdru[0][2], N::pdru[1][0], N::pdru[1][1], N::pdru[1][2],
      mdru[0][0], mdru[0][1], mdru[0][2], mdru[1][0], mdru[1][1], mdru[1][2]);
    c5::aru[0] = frn(230); vrn = frn(235); c5::aru[1] = vrn;
    N::paru[0] = frn(10); vrn = frn(15); N::paru[1] = vrn;
    maru[0] = frn(30); vrn = frn(35); maru[1] = vrn;
    $display("T|associative_up %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g %g",
      c5::aru[0][0], c5::aru[0][1], c5::aru[0][2], c5::aru[1][0], c5::aru[1][1], c5::aru[1][2],
      N::paru[0][0], N::paru[0][1], N::paru[0][2], N::paru[1][0], N::paru[1][1], N::paru[1][2],
      maru[0][0], maru[0][1], maru[0][2], maru[1][0], maru[1][1], maru[1][2]);
    vrn = frn(50); mqrn.push_back(vrn); mqrn.push_back(vrn); mqrn[0] = fru(50); vru = fru(55); mqrn[1] = vru;
    $display("T|queue_down %g %g %g %g %g %g",
      mqrn[0][2], mqrn[0][1], mqrn[0][0], mqrn[1][2], mqrn[1][1], mqrn[1][0]);
    mdrn = new[2];
    mdrn[0] = fru(70); vru = fru(75); mdrn[1] = vru;
    $display("T|dynamic_down %g %g %g %g %g %g",
      mdrn[0][2], mdrn[0][1], mdrn[0][0], mdrn[1][2], mdrn[1][1], mdrn[1][0]);
    vg = '{'{11, 12}, '{13, 14}}; c5::g[0] = vg; w = c5::g; w[0][1][1] = 19; c5::g = w; c5::h[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", c5::g.size(), c5::g[0][0][0], c5::g[0][0][1], c5::g[0][1][0], c5::g[0][1][1]);
    foreach (c5::h[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, c5::h[i][j][l]);
    vin = fin(15); c5::e.push_back(vin); c5::e[0] = '{15, 1, 2}; c5::e[0] = vin; c5::e[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", c5::e[0] == vin, c5::e[0][0], c5::e[0][1], c5::e[0][2]);
    vg = '{'{21, 22}, '{23, 24}}; N::pg[0] = vg; w = N::pg; w[0][1][1] = 29; N::pg = w; N::ph[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", N::pg.size(), N::pg[0][0][0], N::pg[0][0][1], N::pg[0][1][0], N::pg[0][1][1]);
    foreach (N::ph[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, N::ph[i][j][l]);
    vin = fin(25); N::pe.push_back(vin); N::pe[0] = '{25, 1, 2}; N::pe[0] = vin; N::pe[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", N::pe[0] == vin, N::pe[0][0], N::pe[0][1], N::pe[0][2]);
    vg = '{'{31, 32}, '{33, 34}}; mg[0] = vg; w = mg; w[0][1][1] = 39; mg = w; mh[7] = vg;
    $display("T|two %0d %0d %0d %0d %0d", mg.size(), mg[0][0][0], mg[0][0][1], mg[0][1][0], mg[0][1][1]);
    foreach (mh[i, j, l]) $display("T|each %0d %0d %0d %0d", i, j, l, mh[i][j][l]);
    vin = fin(35); me.push_back(vin); me[0] = '{35, 1, 2}; me[0] = vin; me[0][1] = 9;
    $display("T|equal %0d %0d %0d %0d", me[0] == vin, me[0][0], me[0][1], me[0][2]);
  end
endmodule
"#;
    let expected = &[
        "queue_up 20 21 22 25 26 27 40 41 42 45 46 47 60 61 62 65 66 67",
        "dynamic_up 80 81 82 85 86 87 100 101 102 105 106 107 120 121 122 125 126 127",
        "associative_up 140 141 142 145 146 147 160 161 162 165 166 167 180 181 182 185 186 187",
        "queue_down 200 201 202 205 206 207",
        "dynamic_down 220 221 222 225 226 227",
        "queue_up x xx xxx y yy yyy a aa aaa b bb bbb b bb bbb c cc ccc",
        "dynamic_up c cc ccc d dd ddd d dd ddd e ee eee e ee eee f ff fff",
        "associative_up f ff fff g gg ggg g gg ggg h hh hhh h hh hhh i ii iii",
        "queue_down i ii iii j jj jjj",
        "dynamic_down j jj jjj k kk kkk",
        "queue_up 110.5 111.5 112.5 115.5 116.5 117.5 130.5 131.5 132.5 135.5 136.5 137.5 150.5 151.5 152.5 155.5 156.5 157.5",
        "dynamic_up 170.5 171.5 172.5 175.5 176.5 177.5 190.5 191.5 192.5 195.5 196.5 197.5 210.5 211.5 212.5 215.5 216.5 217.5",
        "associative_up 230.5 231.5 232.5 235.5 236.5 237.5 10.5 11.5 12.5 15.5 16.5 17.5 30.5 31.5 32.5 35.5 36.5 37.5",
        "queue_down 50.5 51.5 52.5 55.5 56.5 57.5",
        "dynamic_down 70.5 71.5 72.5 75.5 76.5 77.5",
        "two 1 11 12 13 19",
        "each 7 0 0 11",
        "each 7 0 1 12",
        "each 7 1 0 13",
        "each 7 1 1 14",
        "equal 0 15 9 17",
        "two 1 21 22 23 29",
        "each 7 0 0 21",
        "each 7 0 1 22",
        "each 7 1 0 23",
        "each 7 1 1 24",
        "equal 0 25 9 27",
        "two 1 31 32 33 39",
        "each 7 0 0 31",
        "each 7 0 1 32",
        "each 7 1 0 33",
        "each 7 1 1 34",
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

/// §13.4.1: a method assigns the array it returns to its own name: whole or by
/// element, in part (the rest have their default values), next to `return x;`,
/// from itself, and through each kind of method and return type. Strings, reals
/// and structs too. Verilator gives a `logic` element 0 for its x (§6.8).
#[test]
fn arrays_that_a_method_assigns_to_its_name() {
    check(
        r#"package pk;
  typedef int row_t [3];
  class P;
    static function row_t twice(row_t x); foreach (x[i]) twice[i] = 2 * x[i]; endfunction
  endclass
endpackage
import pk::*;
class B; typedef int base_t [3]; endclass
class C #(int W = 8) extends B;
  typedef int own_t [3]; typedef int down_t [2:0]; typedef int off_t [5:7]; typedef int two_t [2][3];
  static int md [int][3]; static int q [$][3]; static int d [][3]; static int m2 [int][2][3];
  static function row_t twice(row_t x); foreach (x[i]) twice[i] = 2 * x[i]; endfunction
  static function own_t own(row_t x); own = x; endfunction
  static function base_t base(row_t x); base = '{x[2], x[1], x[0]}; endfunction
  extern function row_t outside(row_t x);
  virtual function row_t over(row_t x); over = x; over[0] = W; endfunction
  static function down_t down(row_t x); foreach (x[i]) down[i] = x[i]; endfunction
  static function off_t off(row_t x); foreach (x[i]) off[i + 5] = x[i]; endfunction
  static function two_t two(row_t x); foreach (two[i, j]) two[i][j] = 10 * i + x[j]; endfunction
  static function row_t some(row_t x); some[1] = x[1]; endfunction
  static function row_t mixed(row_t x, int n); mixed = x; mixed[0] = 5; if (n == 1) return x; mixed[2] = 6; if (n == 2) return mixed; mixed[1] = 7; endfunction
  static function automatic row_t rec(row_t x, int n); row_t y; if (n == 0) rec = x; else begin y = rec(x, n - 1); foreach (y[i]) rec[i] = y[i] + n; end endfunction
  static function int sum(row_t x); return 100 * x[0] + 10 * x[1] + x[2]; endfunction
  static function int at(int k); return 100 * md[k][0] + 10 * md[k][1] + md[k][2]; endfunction
  static function int qat(int k); return 100 * q[k][0] + 10 * q[k][1] + q[k][2]; endfunction
  static function void run(row_t r);
    automatic row_t y; automatic two_t t; automatic C #(W) c = new;
    y = twice(r); md.delete(); q.delete(); d = new[2]; q.push_back(twice(r)); md[4] = twice(r); d[1] = twice(r);
    $display("T|own %0d %0d %0d %0d", sum(y), q.size(), qat(0), 100 * d[1][0] + 10 * d[1][1] + d[1][2]);
    foreach (md[k, i]) $display("T|key %0d %0d %0d", k, i, md[k][i]);
    $display("T|arg %0d %0d %0d", sum(twice(r)), sum(twice(twice(r))), md.num());
    md[7] = own(r); md[8] = base(r); md[9] = c.outside(r); md[10] = c.over(r); md[11] = P::twice(r); md[12] = down(r); md[13] = off(r);
    $display("T|forms %0d %0d %0d %0d %0d %0d %0d", at(7), at(8), at(9), at(10), at(11), at(12), at(13));
    y = '{7, 8, 9}; y = some(r); md[7] = some(r); $display("T|some %0d %0d %0d %0d %0d", y[0], y[1], y[2], at(7), sum(some(twice(r))));
    $display("T|mixed %0d %0d %0d", sum(mixed(r, 1)), sum(mixed(r, 2)), sum(mixed(r, 3)));
    for (int i = 0; i < 40; i++) begin y = own(r); if (sum(y) != 123) $display("T|call %0d gives %0d", i, sum(y)); end
    y = rec(r, 2); $display("T|rec %0d %0d", sum(y), sum(rec(twice(r), 1)));
    t = two(r); m2[3] = two(r); $display("T|two %0d %0d %0d %0d %0d", t[0][0], t[1][2], m2.num(), m2[3][0][1], m2[3][1][0]);
    md = '{1: twice(r), 2: some(r), 3: r}; q = '{twice(r), r}; $display("T|items %0d %0d %0d %0d %0d %0d %0d", md.num(), at(1), at(2), at(3), q.size(), qat(0), qat(1));
  endfunction
endclass
function row_t C::outside(row_t x); foreach (x[i]) outside[i] = x[i] + 1; endfunction
module top;
  row_t r, y; C #(5) c; int md [int][3];
  initial begin
    r = '{1, 2, 3}; C #(5)::run(r); c = new;
    y = C #(5)::twice(r); md[4] = C #(5)::twice(r); md[6] = c.outside(r); md[7] = c.over(r); md[8] = P::twice(r);
    $display("T|module %0d %0d %0d %0d %0d %0d", y[2], md.num(), md[4][1], md[6][1], md[7][0], md[8][2]);
  end
endmodule
"#,
        &[
            "own 246 1 246 246",
            "key 4 0 2",
            "key 4 1 4",
            "key 4 2 6",
            "arg 246 492 1",
            "forms 123 321 234 523 246 321 123",
            "some 0 2 0 20 40",
            "mixed 123 526 576",
            "rec 456 357",
            "two 1 13 1 2 11",
            "items 3 246 20 123 2 246 123",
            "module 6 4 4 3 5 6",
        ],
    );
    check(
        r#"typedef struct { int a; string b; } st_t;
typedef string s_t [3]; typedef real r_t [2:4]; typedef st_t u_t [3]; typedef logic [7:0] l_t [3];
class C;
  static string ms [int][3]; static real mr [int][2:4]; static st_t mu [int][3]; static logic [7:0] ml [int][3];
  static string qs [$][3]; static real qr [$][2:4]; static st_t qu [$][3];
  static function s_t fs(string p); foreach (fs[i]) fs[i] = $sformatf("%s_of_the_row_%0d", p, i); endfunction
  static function r_t fr(real p); foreach (fr[i]) fr[i] = p + i; endfunction
  static function u_t fu(int p); foreach (fu[i]) begin fu[i].a = p + i; fu[i].b = $sformatf("u%0d", p + i); end endfunction
  static function l_t fl(int p); fl[1] = p; endfunction
  static function s_t gs(s_t x); foreach (x[i]) gs[i] = {x[i], "!"}; endfunction
  static function r_t gr(r_t x); foreach (x[i]) gr[i] = 2 * x[i]; endfunction
  static function void run();
    automatic s_t s; automatic r_t r; automatic u_t u; automatic l_t l;
    s = fs("a"); r = fr(1.5); u = fu(4); l = fl(6);
    $display("T|own %s %s %g %g %0d %s %0d %s", s[0], s[2], r[2], r[4], u[0].a, u[2].b, l[1], l[0] === 'x ? "x" : "?");
    ms[1] = fs("b"); mr[1] = fr(2.5); mu[1] = fu(5); ml[1] = fl(7);
    $display("T|key %0d %s %s %0d %g %g", ms.num(), ms[1][0], ms[1][2], mr.num(), mr[1][2], mr[1][4]);
    $display("T|key %0d %0d %s %0d %0d %s", mu.num(), mu[1][0].a, mu[1][2].b, ml.num(), ml[1][1], ml[1][2] === 'x ? "x" : "?");
    qr.push_back(fr(3.5)); r = gr(gr(fr(1))); $display("T|push %0d %g %g %g %g", qr.size(), qr[0][2], qr[0][4], r[2], r[4]);
    s = fs("c"); s = gs(s); s = gs(s); $display("T|nest %s %s", s[0], s[2]);
  endfunction
endclass
module top; initial C::run(); endmodule
"#,
        &[
            "own a_of_the_row_0 a_of_the_row_2 3.5 5.5 4 u6 6 x",
            "key 1 b_of_the_row_0 b_of_the_row_2 1 4.5 6.5",
            "key 1 5 u7 1 7 x",
            "push 1 5.5 7.5 12 20",
            "nest c_of_the_row_0!! c_of_the_row_2!!",
        ],
    );
}

/// §6.24.1, §7.6, §7.8.7, §11.4.11: an array from a cast, a conditional, a call,
/// or a member of an object, as an element of a collection.
#[test]
fn rows_from_casts_conditionals_and_calls() {
    check(
        r#"typedef int row_t [3];
class Ob; row_t r; endclass
function automatic row_t mine(row_t x); foreach (x[i]) mine[i] = 3 * x[i]; endfunction
class C #(int W = 8);
  static int md [int][3]; static int q [$][3]; static int d [][3]; int p [int][3]; static int n;
  static function bit up(bit x); n++; return x; endfunction
  static function row_t f(row_t x); automatic row_t y; y = x; y[0] = 0; return y; endfunction
  static function void show(string s);
    $write("T|%s %0d:", s, md.num()); foreach (md[k]) $write(" %0d=%0d,%0d,%0d", k, md[k][0], md[k][1], md[k][2]); $write("\n");
  endfunction
  static function void run();
    automatic row_t r = '{1, 2, 3}, o = '{7, 8, 9}; automatic Ob h = new; automatic bit b = 1; automatic row_t mq [$]; 
    h.r = r; mq.push_back(o);
    md = '{4: (r)}; show("paren"); md = '{4: row_t'(r), 7: o}; show("cast"); md = '{4: b ? r : o}; show("cond");
    md = '{4: f(r)}; show("call"); md = '{4: mine(r)}; show("mine"); md = '{5: h.r, 6: mq[0]}; show("part");
    md = '{4: b ? row_t'(f(r)) : o}; show("both");
    md.delete(); md[4] = row_t'(r); show("cast="); md[5] = !b ? r : row_t'(o); show("cond="); md[6] = h.r; show("part=");
    md.delete(); md[7] = o; md[4] = mine(r); show("call=");
    q.delete(); q.push_back(row_t'(r)); q[1] = row_t'(o); q[9] = b ? o : r; $display("T|queue %0d %0d %0d %0d", q.size(), q[0][0], q[0][2], q[1][1]);
    d = '{o, row_t'(r)}; $display("T|dynamic %0d %0d %0d", d.size(), d[0][0], d[1][2]); d[0] = row_t'(r); $display("T|dynamic %0d %0d", d[0][0], d[0][2]);
    q = '{up(b) ? r : o}; md[6] = up(b) ? md[7] : o; md[7] = md[7]; q[0] = up(!b) ? o : q[0]; $display("T|once %0d %0d %0d", n, q.size(), q[0][1]); show("self");
  endfunction
  function void prop(); automatic row_t r = '{1, 2, 3}; p = '{4: row_t'(r), 5: mine(r)}; $display("T|object %0d %0d %0d %0d", p.num(), p[4][0], p[4][2], p[5][2]); endfunction
endclass
module top; C #(5) c; initial begin C #(5)::run(); c = new; c.prop(); end endmodule
"#,
        &[
            "paren 1: 4=1,2,3",
            "cast 2: 4=1,2,3 7=7,8,9",
            "cond 1: 4=1,2,3",
            "call 1: 4=0,2,3",
            "mine 1: 4=3,6,9",
            "part 2: 5=1,2,3 6=7,8,9",
            "both 1: 4=0,2,3",
            "cast= 1: 4=1,2,3",
            "cond= 2: 4=1,2,3 5=7,8,9",
            "part= 3: 4=1,2,3 5=7,8,9 6=1,2,3",
            "call= 2: 4=3,6,9 7=7,8,9",
            "queue 2 1 3 8",
            "dynamic 2 7 3",
            "dynamic 1 3",
            "once 3 1 2",
            "self 3: 4=3,6,9 6=7,8,9 7=7,8,9",
            "object 2 1 3 9",
        ],
    );
}

/// §9.2.2.2.1, §10.3.2, §26.3: reads through `pkg::c_t::d` rerun after a write,
/// and all reads of an associative array after its first assignment.
#[test]
fn readers_of_package_statics_and_of_empty_arrays() {
    check(
        r#"package pk;
  class C #(int W = 8); static int q [$]; static int a [int]; static int f [4]; static int r [int][3]; static int s; endclass
  typedef C #(5) c_t; typedef C d_t;
endpackage
module top;
  int o [12]; wire [31:0] w;
  always_comb o[0] = pk::c_t::q[0];
  always_comb o[1] = pk::c_t::a[1];
  always_comb o[2] = pk::c_t::f[1];
  always_comb o[3] = pk::C #(5)::f[2];
  always_comb o[4] = pk::c_t::r[1][1];
  always_comb o[5] = pk::c_t::s;
  always_comb o[6] = pk::c_t::a.num();
  assign w = pk::c_t::q[1];
  initial begin
    #1; pk::c_t::q.push_back(1); pk::c_t::q.push_back(2);
    #1 pk::c_t::q[0] = 42; pk::c_t::q[1] = 43; pk::c_t::a[1] = 44; pk::c_t::f[1] = 45; pk::C #(5)::f[2] = 46; pk::c_t::r[1][1] = 47; pk::c_t::s = 48;
    #1 $display("T|package %0d %0d %0d %0d %0d %0d %0d %0d", o[0], w, o[1], o[2], o[3], o[4], o[5], o[6]);
  end
endmodule
"#,
        &["package 42 43 44 45 46 47 48 1"],
    );
    check(
        r#"class C #(int W = 8); static int a [int]; static int b [int]; static int e [int]; static int g [int]; endclass
class D; static int a [int]; endclass
typedef C #(5) c_t;
module top;
  int m [int], src [int], cp [int]; int o [8]; wire [31:0] w;
  always_comb o[0] = c_t::a[1];
  always_comb o[1] = c_t::b.num();
  always_comb o[2] = c_t::e[1];
  always_comb o[3] = D::a[1];
  always_comb o[4] = m[1];
  always_comb o[5] = cp[1];
  always_comb o[6] = c_t::g.exists(3);
  assign w = c_t::a[2];
  initial begin
    src[1] = 45;
    #1 c_t::a = '{1: 42, 2: 43}; c_t::b = '{1: 1, 5: 2}; c_t::e = src; D::a = '{1: 44}; m = '{1: 46}; cp = src; c_t::g = '{1: 1, 2: 2, 3: 3};
    #1 $display("T|first %0d %0d %0d %0d %0d %0d %0d %0d", o[0], w, o[1], o[2], o[3], o[4], o[5], o[6]);
    c_t::a = '{1: 52}; m = '{1: 56}; #1 $display("T|again %0d %0d %0d", o[0], w, o[4]);
  end
endmodule
"#,
        &["first 42 43 2 45 44 46 45 1", "again 52 0 56"],
    );
}

/// §8.23, §8.25, §26.3: rows written in another class or a module through a class,
/// a specialization, a typedef or a package. Rows of a descending range keep the
/// index of each element (§7.6, §7.10.2).
#[test]
fn rows_written_through_a_scope() {
    check(
        r#"package pk; class K #(int W = 8); static int md [int][3]; endclass typedef K #(4) k_t; endpackage
typedef int row_t [3];
class C #(int W = 8);
  static int md [int][3]; static int q [$][3];
  static function row_t f(row_t x); foreach (x[i]) f[i] = x[i] + W; endfunction
  static function void add(int k); automatic row_t r = '{k, 2, 3}; md[k] = r; endfunction
endclass
class N; static int md [int][3]; static function void add(int k); automatic row_t r = '{k, 2, 3}; md[k] = r; endfunction endclass
typedef C #(5) c_t; typedef N n_t;
class D;
  static task run(); automatic row_t r = '{7, 8, 9}; automatic bit b = 1;
    c_t::add(1); c_t::md[2] = r; C #(5)::md[3] = r; c_t::md[4] = c_t::f(r); c_t::md[5] = b ? r : c_t::f(r); c_t::md[6] = row_t'(r); c_t::md[7] = '{4, 5, 6}; c_t::add(8);
    N::add(1); N::md[2] = r; n_t::md[3] = c_t::f(r); N::md[4] = '{4, 5, 6}; N::add(5); pk::k_t::md[1] = r; pk::K #(4)::md[2] = c_t::f(r);
    c_t::q.push_back(r); c_t::q.push_back(c_t::f(r)); c_t::q[0] = c_t::f(r);
  endtask
endclass
module top;
  int n;
  task automatic run(); row_t r; r = '{3, 2, 1}; c_t::md[9] = r; N::md[9] = c_t::f(r); endtask
  initial begin
    D::run(); run();
    foreach (c_t::md[k]) begin n++; $display("T|c %0d %0d %0d %0d", k, c_t::md[k][0], c_t::md[k][1], c_t::md[k][2]); end
    foreach (N::md[k]) begin n++; $display("T|n %0d %0d %0d %0d", k, N::md[k][0], N::md[k][1], N::md[k][2]); end
    $display("T|total %0d %0d %0d %0d", n, pk::k_t::md.num(), pk::k_t::md[1][2], pk::k_t::md[2][0]);
    $display("T|queue %0d %0d %0d", c_t::q.size(), c_t::q[0][0], c_t::q[1][2]);
  end
endmodule
"#,
        &[
            "c 1 1 2 3",
            "c 2 7 8 9",
            "c 3 7 8 9",
            "c 4 12 13 14",
            "c 5 7 8 9",
            "c 6 7 8 9",
            "c 7 4 5 6",
            "c 8 8 2 3",
            "c 9 3 2 1",
            "n 1 1 2 3",
            "n 2 7 8 9",
            "n 3 12 13 14",
            "n 4 4 5 6",
            "n 5 5 2 3",
            "n 9 8 7 6",
            "total 15 2 9 12",
            "queue 2 12 14",
        ],
    );
    check(
        r#"`define NUM(row) 100 * row[2] + 10 * row[1] + row[0]
typedef int down_t [2:0];
class C #(int W = 8); static int q [$][2:0]; endclass
class N; static int q [$][2:0]; static int d [][2:0]; endclass
typedef C #(5) c_t;
module top;
  int mq [$][2:0];
  task automatic run(ref int fq [$][2:0]);
    automatic int lq [$][2:0];
    repeat (3) lq.push_back('{0, 0, 0});
    foreach (lq[i, j]) lq[i][j] = 3 * i + 3 - j;
    N::q.push_back(lq.pop_back()); N::q.push_back('{0, 0, 0}); N::q[1] = lq[1];
    N::d = new[2]; N::d[1] = lq[0]; N::d[0] = N::q[1];
    $display("T|static %0d %0d %0d %0d", `NUM(N::q[0]), `NUM(N::q[1]), `NUM(N::d[0]), `NUM(N::d[1]));
    c_t::q.push_back(lq.pop_front()); c_t::q.push_back(N::q.pop_front()); C #(5)::q[0] = N::d[0][2] == 4 ? N::q[0] : N::d[1];
    $display("T|specialization %0d %0d %0d", c_t::q.size(), `NUM(c_t::q[0]), `NUM(c_t::q[1]));
    fq.push_back(c_t::q.pop_back()); fq.push_back(lq.pop_back()); fq[1] = N::d[1]; lq.push_back('{0, 0, 0}); lq[0] = c_t::q[0];
    $display("T|formal %0d %0d %0d, local %0d", fq.size(), `NUM(fq[0]), `NUM(fq[1]), `NUM(lq[0]));
  endtask
  initial begin run(mq); $display("T|module %0d %0d", `NUM(mq[0]), `NUM(mq[1])); end
endmodule
"#,
        &[
            "static 789 456 456 123",
            "specialization 2 456 789",
            "formal 2 789 123, local 456",
            "module 789 123",
        ],
    );
}

/// §13.4.1: a method that returns an array of two dimensions, by `return` or
/// through its own name, does so on every one of its calls.
#[test]
fn arrays_of_two_dimensions_from_repeated_calls() {
    check(
        r#"typedef int two_t [2][3];
typedef string str_t [2][2];
class P;
  typedef int own_t [2:1][0:1];
  int m [2][3] = '{'{1, 2, 3}, '{4, 5, 6}};
  function two_t whole(); return m; endfunction
  static function two_t fill(int k); fill[1][2] = k; endfunction
  virtual function two_t next(two_t x); foreach (x[i, j]) next[i][j] = x[i][j] + 1; endfunction
  static function str_t names(string s); names[0][1] = s; names[1][0] = {s, s}; endfunction
  static function own_t own(int k); own_t x; foreach (x[i, j]) x[i][j] = 10 * i + j + k; return x; endfunction
  function int sum(int k); two_t x; x = fill(k); x = next(x); return x[0][0] + x[1][2]; endfunction
endclass
class D extends P; virtual function two_t next(two_t x); next = x; next[0][0] += 2; endfunction endclass
module top;
  P p = new; D d = new; P v; two_t a, b, c, e; str_t s; P::own_t o; int wrong [7];
  initial begin
    v = d;
    for (int i = 1; i <= 100; i++) begin
      a = p.whole(); foreach (a[x, y]) wrong[0] += a[x][y] != 3 * x + y + 1;
      b = P::fill(i); wrong[1] += b[1][2] != i || b[0][0] != 0;
      c = p.next(a); foreach (c[x, y]) wrong[2] += c[x][y] != 3 * x + y + 2;
      e = v.next(a); wrong[3] += e[0][0] != 3 || e[1][2] != 6;
      s = P::names("ab"); wrong[4] += s[0][1] != "ab" || s[1][0] != "abab" || s[0][0] != "";
      o = P::own(i); wrong[5] += o[2][1] != 21 + i || o[1][0] != 10 + i;
      wrong[6] += p.sum(i) != i + 2;
    end
    $display("T|wrong %0d %0d %0d %0d %0d %0d %0d", wrong[0], wrong[1], wrong[2], wrong[3], wrong[4], wrong[5], wrong[6]);
    $display("T|last %0d %0d %0d %0d %s %0d", a[1][2], b[1][2], c[1][2], e[0][0], s[1][0], o[2][1]);
  end
endmodule
"#,
        &["wrong 0 0 0 0 0 0 0", "last 6 100 7 3 abab 121"],
    );
}

/// §23.9: a local struct, a struct formal or a local array of structs hides
/// the object's own collection of its name, also when a variable outside the
/// class has that name.
#[test]
fn struct_locals_that_hide_an_objects_collection() {
    check(
        r#"typedef struct {int a; int b;} st_t;
int s[]; int q[$]; int m[string];
class C;
  int s[]; int q[$]; int m[string];
  function int members(); st_t s; s.a = 3; s.b = 4; return s.a * 10 + s.b; endfunction
  function int formal(st_t m); m.a = m.b; return m.a * 10 + m.b; endfunction
  function int rows(); st_t s[2]; s[1].a = 7; s[0] = '{1, 2}; return s[1].a * 100 + s[0].a * 10 + s[0].b; endfunction
  function void fill(); s = '{8, 9}; q.push_back(4); m["k"] = 2; endfunction
endclass
module top;
  C c = new; st_t v;
  initial begin
    v = '{1, 2}; s = '{1, 2, 3}; c.fill();
    $display("T|%0d %0d %0d", c.members(), c.formal(v), c.rows());
    $display("T|own %p %p %0d", c.s, c.q, c.m["k"]);
    $display("T|outside %p %0d %0d", s, q.size(), m.num());
    $finish;
  end
endmodule
"#,
        &["34 22 712", "own '{8, 9} '{4} 2", "outside '{1, 2, 3} 0 0"],
    );
}

/// §21.2.1.7: `%p` prints elements bound to a type parameter as their type has
/// them: an unsigned integer in decimal, a vector of any other form in hex.
#[test]
fn printed_elements_of_a_bound_type() {
    check(
        r#"class C #(type T = int); static T q [$]; endclass
module top;
  initial begin
    C#(int unsigned)::q = '{200, 1}; C#(bit [0:7])::q = '{200, 1}; C#(logic [7:0])::q = '{200, 1};
    $display("T|%p %p %p", C#(int unsigned)::q, C#(bit [0:7])::q, C#(logic [7:0])::q);
  end
endmodule
"#,
        &["'{200, 1} '{'hc8, 'h1} '{'hc8, 'h1}"],
    );
}

/// §7.6, §11.4.5: a row of a fixed-size static array has its declared direction
/// in a subroutine too, whichever name reaches it. So has a row of a collection
/// that is declared ascending. Assignments, comparisons, arguments and results
/// pair the elements from the left.
#[test]
fn rows_of_opposite_directions_in_subroutines() {
    check(
        r#"package pk;
  int pa [1][0:2];
  class C; static int a [1][0:2]; static int d [1][2:0]; endclass
endpackage
typedef int up_t [0:2]; typedef int down_t [2:0];
class S #(int W = 8); static int a [2][0:2]; static int d [2][3:1]; static int q [$][0:2]; endclass
typedef S#(5) s5;
class C;
  static int a [1][0:2]; static int d [1][2:0]; static int q [$][0:2]; static int m [int][1:3]; static int n [][0:2];
  int ia [1][0:2]; int id [1][2:0];
  static function int own(); int x [2:0]; x = C::a[0]; return x[2] * 100 + x[1] * 10 + x[0]; endfunction
  function int mine(); int x [2:0]; x = ia[0]; ia[0] = id[0]; return x[2] * 100 + ia[0][0]; endfunction
  static function down_t back(); back = C::a[0]; endfunction
endclass
module top;
  C o = new; int dst [2:0], up [0:2];
  function automatic int down(int x [2:0]); return x[2] * 100 + x[1] * 10 + x[0]; endfunction
  function automatic int asc(int x [0:2]); return x[0] * 100 + x[1] * 10 + x[2]; endfunction
  function automatic void copies();
    int x [2:0]; int y [0:2];
    x = C::a[0]; y = C::d[0]; $display("T|class %0d %0d", down(x), asc(y));
    x = pk::C::a[0]; y = pk::C::d[0]; $display("T|package %0d %0d", down(x), asc(y));
    x = pk::pa[0]; $display("T|variable %0d", down(x));
    x = s5::a[1]; y = s5::d[1]; $display("T|typedef %0d %0d", down(x), asc(y));
    x = C::q[0]; $display("T|queue %0d", down(x));
    x = C::m[7]; $display("T|associative %0d", down(x));
    x = C::n[0]; $display("T|dynamic %0d", down(x));
    x = s5::q[0]; $display("T|typedef queue %0d", down(x));
    x = o.ia[0]; y = o.id[0]; $display("T|object %0d %0d", down(x), asc(y));
    $display("T|own %0d %0d", C::own(), o.mine()); $display("T|after %0d", asc(o.ia[0]));
  endfunction
  function automatic void writes();
    int x [2:0]; int y [0:2];
    x = '{7, 8, 9}; y = '{4, 5, 6};
    C::a[0] = x; C::d[0] = y; $display("T|to class %0d %0d", asc(C::a[0]), C::d[0][2] * 10 + C::d[0][0]);
    s5::a[1] = x; s5::d[1] = y; $display("T|to typedef %0d %0d", s5::a[1][0] * 10 + s5::a[1][2], s5::d[1][3] * 10 + s5::d[1][1]);
    C::q[0] = x; C::m[7] = x; C::n[0] = x; $display("T|to rows %0d %0d %0d", C::q[0][0], C::m[7][1], C::n[0][0]);
    C::a[0] = C::d[0]; $display("T|class to class %0d", C::a[0][0]);
  endfunction
  function automatic void compares();
    int x [2:0]; int y [0:2];
    C::a[0] = '{1, 2, 3}; C::d[0] = '{1, 2, 3}; C::q[0] = '{1, 2, 3}; x = '{1, 2, 3}; y = '{3, 2, 1};
    $display("T|equal %b%b%b%b%b", x == C::a[0], C::a[0] == x, C::a[0] == C::d[0], x === C::q[0], C::d[0] == C::q[0]);
    $display("T|differ %b%b%b%b", y != C::a[0], y == C::d[0], y == C::q[0], x != C::a[0]);
  endfunction
  initial begin
    C::a[0] = '{1, 2, 3}; C::d[0] = '{4, 5, 6}; pk::C::a[0] = '{1, 2, 3}; pk::C::d[0] = '{4, 5, 6}; pk::pa[0] = '{1, 2, 3};
    s5::a[1] = '{1, 2, 3}; s5::d[1] = '{4, 5, 6}; up = '{1, 2, 3};
    C::q.push_back(up); C::m[7] = up; C::n = new[1]; C::n[0] = up; s5::q.push_back(up);
    o.ia[0] = '{1, 2, 3}; o.id[0] = '{4, 5, 6};
    copies(); C::a[0] = '{1, 2, 3}; dst = C::back(); $display("T|result %0d", down(dst));
    writes(); compares();
    C::a[0] = '{1, 2, 3}; dst = C::a[0]; $display("T|process %0d %b", down(dst), dst == C::a[0]);
  end
endmodule
"#,
        &[
            "class 123 456",
            "package 123 456",
            "variable 123",
            "typedef 123 456",
            "queue 123",
            "associative 123",
            "dynamic 123",
            "typedef queue 123",
            "object 123 456",
            "own 123 104",
            "after 456",
            "result 123",
            "to class 789 46",
            "to typedef 79 46",
            "to rows 7 7 7",
            "class to class 4",
            "equal 11111",
            "differ 1000",
            "process 123 1",
        ],
    );
}

/// §7.6: in a subroutine, rows declared `[2:0]` of a class's static collection
/// and of a fixed-size static array keep their indexes in every form of a copy,
/// also for a class in a package. A copy through a local queue keeps them too.
#[test]
fn descending_rows_of_static_collections() {
    check(
        r#"typedef int down_t [2:0];
package pk;
  class P; static int a [2][2:0]; static int m [int][2:0]; static int q [$][2:0]; endclass
endpackage
class C;
  static int a [2][2:0]; static int m [int][2:0]; static int q [$][2:0]; static int d [][2:0]; static down_t t [int];
  static function int by_index(int x [2:0]); return x[2] * 100 + x[1] * 10 + x[0]; endfunction
  static function void copies(bit c);
    int x [2:0]; down_t l [$];
    m[1] = C::a[1]; C::m[2] = c ? C::a[1] : C::a[0]; C::m[3] = down_t'(C::a[1]); C::t[1] = down_t'(c ? C::a[1] : C::a[0]);
    $display("T|m %0d%0d%0d %0d%0d%0d", C::m[1][2], C::m[1][1], C::m[1][0], C::m[2][2], C::m[2][1], C::m[2][0]);
    $display("T|m %0d%0d%0d %0d%0d%0d", C::m[3][2], C::m[3][1], C::m[3][0], C::t[1][2], C::t[1][1], C::t[1][0]);
    C::q = {C::q, C::a[1]}; C::d = {C::a[0], C::a[1]};
    $display("T|q %0d %0d%0d%0d", C::q.size(), C::q[1][2], C::q[1][1], C::q[1][0]);
    $display("T|d %0d %0d%0d%0d", C::d.size(), C::d[1][2], C::d[1][1], C::d[1][0]);
    x = C::m[2]; $display("T|x %0d %b%b", by_index(x), C::m[2] == C::a[1], C::a[1] != C::m[1]);
    l.push_back(C::a[0]); l[0] = C::a[1]; x = l[0]; $display("T|local %0d %b", by_index(x), l[0] == C::a[1]);
    x = pk::P::m[7]; $display("T|package %0d", by_index(x));
    C::a[0] = pk::P::m[7]; C::m[4] = c ? pk::P::a[1] : pk::P::a[0];
    $display("T|package %0d %0d%0d%0d", by_index(C::a[0]), C::m[4][2], C::m[4][1], C::m[4][0]);
  endfunction
endclass
module top;
  down_t row;
  initial begin
    row = '{0, 0, 0}; C::q.push_back(row);
    for (int i = 0; i < 3; i++) begin
      C::a[0][i] = 9; C::a[1][i] = 3 - i; pk::P::a[0][i] = 8; pk::P::a[1][i] = 6 - i; pk::P::m[7][i] = 7 - i;
    end
    C::copies(1);
  end
endmodule
"#,
        &[
            "m 123 123",
            "m 123 123",
            "q 2 123",
            "d 2 123",
            "x 123 10",
            "local 123 1",
            "package 567",
            "package 567 456",
        ],
    );
}

/// §7.6, §26.3: two packages can each have a class of the same name whose
/// collection has the same name. Each keeps the direction of its own rows.
#[test]
fn rows_of_classes_with_one_name_in_two_packages() {
    check(
        r#"package p1; class C; static int q [$][2:0]; static int m [int][2:0]; endclass endpackage
package p2; class C; static int q [$][0:2]; static int m [int][0:2]; endclass endpackage
module top;
  int z [2:0], w [0:2];
  function automatic void down(); int x [2:0];
    x = p1::C::q[0]; $display("T|p1 q %0d%0d%0d %0d", x[2], x[1], x[0], x == p1::C::q[0]);
    x = p1::C::m[4]; $display("T|p1 m %0d%0d%0d", x[2], x[1], x[0]);
    x = p2::C::q[0]; $display("T|p2 q %0d%0d%0d %0d", x[2], x[1], x[0], x == p2::C::q[0]);
    x = p2::C::m[4]; $display("T|p2 m %0d%0d%0d", x[2], x[1], x[0]);
  endfunction
  function automatic void up(); int x [0:2];
    x = p2::C::q[0]; $display("T|p2 q %0d%0d%0d %0d", x[0], x[1], x[2], x == p2::C::q[0]);
    x = p2::C::m[4]; $display("T|p2 m %0d%0d%0d", x[0], x[1], x[2]);
  endfunction
  initial begin
    p1::C::q.push_back(z); p1::C::q[0][2] = 1; p1::C::q[0][1] = 2; p1::C::q[0][0] = 3;
    p1::C::m[4][2] = 1; p1::C::m[4][1] = 3; p1::C::m[4][0] = 5;
    p2::C::q.push_back(w); p2::C::q[0][0] = 4; p2::C::q[0][1] = 5; p2::C::q[0][2] = 6;
    p2::C::m[4][0] = 4; p2::C::m[4][1] = 6; p2::C::m[4][2] = 8;
    repeat (2) down(); up();
    $finish;
  end
endmodule
"#,
        &[
            "p1 q 123 1",
            "p1 m 135",
            "p2 q 456 1",
            "p2 m 468",
            "p1 q 123 1",
            "p1 m 135",
            "p2 q 456 1",
            "p2 m 468",
            "p2 q 456 1",
            "p2 m 468",
        ],
    );
}

/// §8.13, §8.25: in a module's function, `E::m[i]` of a class that inherits
/// from a specialization is the element that the methods of that one use.
#[test]
fn inherited_collection_in_a_module_function() {
    check(
        r#"class C #(int W = 8);
  static int m [int][0:2];
  static function void set(int k); m[k][0] = k; m[k][1] = k + 1; m[k][2] = k + 2; endfunction
  static function int get(int k); return m[k][0] * 100 + m[k][1] * 10 + m[k][2]; endfunction
endclass
class E extends C#(5); endclass
module top;
  function automatic int read(int k); return E::m[k][0] * 100 + E::m[k][1] * 10 + E::m[k][2]; endfunction
  function automatic void write(int k); E::m[k][0] = k; E::m[k][1] = k + 1; E::m[k][2] = k + 2; endfunction
  initial begin
    E::set(1); $display("T|read %0d %0d", read(1), E::m.num());
    write(4); $display("T|write %0d %0d %0d", E::get(4), C#(5)::get(4), C#(5)::m.num());
    C#(8)::set(6); $display("T|other %0d %0d %0d", read(6), E::m.num(), C#(8)::m.num());
  end
endmodule
"#,
        &["read 123 1", "write 456 456 2", "other 0 2 1"],
    );
}

/// §8.9, §8.25: in an object's method, the elements of a static collection of
/// struct rows are in the class's store, as the whole rows are. §23.9: a
/// struct that the method declares hides the collection.
#[test]
fn struct_rows_in_an_objects_method() {
    check(
        r#"typedef struct {int a; bit [7:0] b;} s_t; typedef s_t row_t [0:2];
class C #(int W = 8);
  static s_t q [$][0:2]; static s_t d [][0:2]; static s_t m [int][0:2]; static s_t p [$];
  function void set(int k);
    s_t v; v = '{k + 2, 8'(k + 3)};
    q[k][0] = '{k, 8'(k + 1)}; q[k][1] = v; d[k][0] = '{k, 8'(k + 1)}; d[k][1] = v; m[k][0] = '{k, 8'(k + 1)}; m[k][1] = v;
  endfunction
  function void hidden(int k, s_t q); s_t p; p.a = k; p.b = 9; q.a = k + 1; $display(" %0d:%0d %0d:%0d", p.a, p.b, q.a, q.b); endfunction
  function void row(int k); row_t x; x = q[k]; show(x); x = d[k]; show(x); x = m[k]; show(x); $write("\n"); endfunction
  static function void srow(int k); row_t x; x = q[k]; show(x); x = d[k]; show(x); x = m[k]; show(x); $write("\n"); endfunction
  function void elem(int k); $display(" %0d:%0d %0d:%0d %0d:%0d", q[k][0].a, q[k][1].b, d[k][0].a, d[k][1].b, m[k][0].a, m[k][1].b); endfunction
  static function void show(row_t x); $write(" %0d:%0d %0d:%0d", x[0].a, x[0].b, x[1].a, x[1].b); endfunction
endclass
module top;
  C#(5) c = new; C#(6) o = new; row_t x; s_t v;
  initial begin
    repeat (2) begin C#(5)::q.push_back(x); C#(6)::q.push_back(x); end C#(5)::p.push_back('{0, 0});
    C#(5)::d = new[2]; C#(6)::d = new[2];
    c.set(1); o.set(0);
    $write("T|object"); c.row(1); $write("T|static"); C#(5)::srow(1); $write("T|element"); c.elem(1); $write("T|other"); o.row(0);
    $display("T|process %0d:%0d %0d:%0d %0d:%0d", C#(5)::q[1][0].a, C#(5)::q[1][1].b, C#(5)::d[1][0].a, C#(5)::d[1][1].b, C#(5)::m[1][0].a, C#(5)::m[1][1].b);
    x[0] = '{21, 22}; x[1] = '{23, 24}; C#(5)::q[0] = x; C#(5)::d[0] = x; C#(5)::m[0] = x;
    $write("T|copied"); c.elem(0); $write("T|copied"); c.row(0);
    v = '{3, 4}; $write("T|local"); c.hidden(7, v);
    $finish;
  end
endmodule
"#,
        &[
            "object 1:2 3:4 1:2 3:4 1:2 3:4",
            "static 1:2 3:4 1:2 3:4 1:2 3:4",
            "element 1:4 1:4 1:4",
            "other 0:1 2:3 0:1 2:3 0:1 2:3",
            "process 1:4 1:4 1:4",
            "copied 21:24 21:24 21:24",
            "copied 21:22 23:24 21:22 23:24 21:22 23:24",
            "local 7:9 8:4",
        ],
    );
}

/// §6.24.3, §11.4.11: a cast of a value of as many bits as the row, in the
/// selected arm of a conditional, keeps the value. With an x condition each
/// element that both arms agree on stays, and any other is the type's default.
#[test]
fn casts_in_the_arms_of_a_conditional() {
    check(
        r#"typedef bit [7:0] row_t [2]; typedef logic [7:0] log_t [2];
class C;
  static row_t cm [int]; static row_t cq [$];
  static function void f(bit c, row_t x); cm[1] = c ? row_t'(16'h1234) : x; cq[0] = c ? x : row_t'(16'h5678); endfunction
  static function void g(bit c, row_t x); C::cm[2] = c ? x : row_t'(16'h5678); endfunction
endclass
typedef struct {int z; log_t f;} st_t;
module top;
  row_t m [int], q [$], d [], x; log_t l [int], y; bit c; logic u = 1'bx; int calls; st_t st, sa [2];
  function automatic bit cond(bit b); calls++; return b; endfunction
  function automatic log_t lf(int v); calls++; lf[0] = v; lf[1] = 8'h34; endfunction
  initial begin
    x = '{8'h12, 8'hbb}; y = '{8'h12, 8'hbb}; q.push_back(x); d = new[1]; C::cq.push_back(x); c = 1;
    m[0] = c ? row_t'(16'h1234) : x; m[1] = !c ? row_t'(16'h1234) : x; $display("T|then %h%h %h%h", m[0][0], m[0][1], m[1][0], m[1][1]);
    m[2] = c ? x : row_t'(16'h1234); m[3] = !c ? x : row_t'(16'h1234); $display("T|else %h%h %h%h", m[2][0], m[2][1], m[3][0], m[3][1]);
    m[4] = c ? row_t'(16'h1234) : row_t'(16'h5678); m[5] = !c ? row_t'(16'h1234) : row_t'(16'h5678); $display("T|both %h%h %h%h", m[4][0], m[4][1], m[5][0], m[5][1]);
    m[6] = c ? (!c ? x : row_t'(16'h1234)) : x; m[7] = (!c ? x : c ? (row_t'(16'h4321)) : x); $display("T|nested %h%h %h%h", m[6][0], m[6][1], m[7][0], m[7][1]);
    m[8] = row_t'(c ? row_t'(16'h1234) : x); m[9] = cond(1) ? row_t'(16'h1234) : x; $display("T|once %h%h %h%h %0d", m[8][0], m[8][1], m[9][0], m[9][1], calls);
    q[0] = c ? row_t'(16'h1234) : x; d[0] = c ? row_t'(16'h5678) : x; $display("T|stores %h%h %h%h", q[0][0], q[0][1], d[0][0], d[0][1]);
    q.push_back(c ? row_t'(16'h1234) : x); q.push_front(row_t'(16'h5678)); $display("T|pushed %0d %h%h %h%h", q.size(), q[2][0], q[2][1], q[0][0], q[0][1]);
    m = '{3: c ? row_t'(16'h1234) : x}; $display("T|item %0d %h%h", m.num(), m[3][0], m[3][1]);
    C::f(1, x); C::cq.push_back(x); $display("T|methods %h%h %h%h", C::cm[1][0], C::cm[1][1], C::cq[0][0], C::cq[0][1]);
    C::f(0, x); $display("T|methods %h%h %h%h", C::cm[1][0], C::cm[1][1], C::cq[0][0], C::cq[0][1]);
    C::g(1, x); $display("T|scoped %h%h", C::cm[2][0], C::cm[2][1]);
    C::g(0, x); $display("T|scoped %h%h", C::cm[2][0], C::cm[2][1]);
    l[0] = u ? log_t'(16'h1234) : y; l[1] = u ? y : log_t'(16'h34bb); l[2] = u ? log_t'(16'h1234) : log_t'(16'h1234); $display("T|x %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1]);
    l[3] = log_t'(u ? 16'h1234 : 16'h1235); l[4] = c ? (u ? log_t'(16'h1234) : y) : y; l[5] = u ? (c ? log_t'(16'h1234) : y) : y; $display("T|x inside %h%b %h%h %h%h", l[3][0], l[3][1], l[4][0], l[4][1], l[5][0], l[5][1]);
    calls = 0; l[6] = u ? lf(8'h12) : log_t'(16'h1234); l[7] = u ? '{8'h12, 8'h34} : log_t'(16'h12ff); $display("T|x arms %h%h %h%h %0d", l[6][0], l[6][1], l[7][0], l[7][1], calls);
    m[4] = u ? row_t'(16'h1234) : x; l[8] = u ? y : l[6]; $display("T|x default %h%h %h%h", m[4][0], m[4][1], l[8][0], l[8][1]);
    st.f = y; sa[1].f = '{8'h12, 8'h34}; l[9] = u ? st.f : sa[1].f; l[10] = u ? log_t'(16'h34bb) : st.f; l[11] = u ? log_t'(st.f) : (u ? sa[1].f : st.f); $display("T|x members %h%h %h%h %h%h", l[9][0], l[9][1], l[10][0], l[10][1], l[11][0], l[11][1]);
    $finish;
  end
endmodule
"#,
        &[
            "then 1234 12bb",
            "else 12bb 1234",
            "both 1234 5678",
            "nested 1234 4321",
            "once 1234 1234 1",
            "stores 1234 5678",
            "pushed 3 1234 5678",
            "item 1 1234",
            "methods 1234 12bb",
            "methods 12bb 5678",
            "scoped 12bb",
            "scoped 5678",
            "x 12xx xxbb 1234",
            "x inside 120011010x 12xx 12xx",
            "x arms 1234 12xx 1",
            "x default 1200 12xx",
            "x members 12xx xxbb 12xx",
        ],
    );
}

/// §6.24.3, §11.4.11, §11.6.1: a conditional between values, as the operand of a
/// cast, is one value: its arms are extended to the width of the wider one, with
/// their sign if both are signed. One between arrays selects an array.
#[test]
fn conditionals_inside_a_cast() {
    check(
        r#"typedef bit [7:0] row_t [2]; typedef logic [7:0] log_t [2];
class C;
  static log_t cq [$]; static log_t cm [int]; logic signed [7:0] b;
  static function log_t mk(int v); mk[0] = v; mk[1] = v + 1; endfunction
  function void f(bit c, logic [7:0] h); cq[0] = log_t'(c ? h : 16'h0); cm[1] = log_t'(c ? 16'sh0 : b); C::cm[2] = log_t'(c ? b : 16'sh0); endfunction
endclass
typedef string str_t [2];
class H; logic [7:0] x = 8'h12, y = 8'h34; endclass
class N; H h = new; endclass
class G #(type T = int); T v; function T get(); return v; endfunction function G #(T) me(); return this; endfunction endclass
class D;
  logic [15:0] w = 16'h1234, aa [int]; logic [7:0] n = 8'h56, nq [$]; static logic [15:0] s = 16'h1234; log_t a, rq [$], oq [$]; logic [7:0] r4 [4] = '{8'h61, 8'h62, 8'h63, 8'h64};
  function D me(); return this; endfunction
  function void own(bit c); oq.push_back(log_t'(c ? {w[15:8], n} : 16'h0)); C::cm[7] = log_t'(c ? r4[1:2] : a); endfunction
endclass
module top;
  row_t q [$], m [int], d [], x; log_t l [int], y, lq [$]; bit c; logic u = 1'bx; logic [7:0] h, s [$]; int calls; C o; D e; G #(logic [15:0]) gv; logic [15:0] wq [$]; N na, nb, nq [$]; logic signed [7:0] sq [$]; str_t ta, tb, tq [$], td [];
  function automatic D get(); calls++; return e; endfunction
  function automatic G #(logic [15:0]) getv(); return gv; endfunction
  function automatic logic cond(logic v); calls++; return v; endfunction
  function automatic logic signed [15:0] fs(int k); calls++; return 16'(k); endfunction
  function automatic void g(bit c, logic [7:0] h); row_t r [$]; r.push_back(row_t'(c ? h : 16'h0)); m[5] = row_t'(c ? 16'h0 : h); $display("T|function %h%h %h%h", r[0][0], r[0][1], m[5][0], m[5][1]); endfunction
  initial begin
    x = '{8'h55, 8'h66}; y = '{8'h77, 8'h88}; q.push_back(x); d = new[1]; C::cq.push_back(y); lq.push_back(y); lq.push_back('{8'h21, 8'h22}); lq.push_back('{8'h31, 8'h32}); o = new; o.b = 8'h83; c = 1; h = 8'hf1; s.push_back(8'he2);
    q[0] = row_t'(c ? h : 16'h0); d[0] = row_t'(!c ? 16'h0 : h); $display("T|unsigned %h%h %h%h", q[0][0], q[0][1], d[0][0], d[0][1]);
    m[0] = row_t'(c ? 8'sh81 : 16'sh0); m[1] = row_t'(c ? 8'sh81 : 16'h0); m[2] = row_t'(!c ? 16'sh0 : o.b); $display("T|signed %h%h %h%h %h%h", m[0][0], m[0][1], m[1][0], m[1][1], m[2][0], m[2][1]);
    m[3] = row_t'(c ? (!c ? 16'h0 : h) : 8'h0); m[4] = row_t'(c ? s[0] + h : 16'h0); $display("T|nested %h%h %h%h", m[3][0], m[3][1], m[4][0], m[4][1]);
    l[0] = c ? log_t'(c ? h : 16'h0) : y; l[1] = !c ? y : log_t'(!c ? 16'h0 : h); l[2] = log_t'(log_t'(c ? h : 16'h0)); $display("T|in an arm %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1]);
    l[3] = log_t'(cond(u) ? h : 16'h00f0); q.push_back(row_t'(cond(1) ? h : 16'h0)); q.push_front(row_t'(cond(0) ? 16'h0 : 8'sh82)); $display("T|once %h%b %h%h %h%h %0d", l[3][0], l[3][1], q[2][0], q[2][1], q[0][0], q[0][1], calls);
    l = '{4: log_t'(c ? h : 16'h0), 5: y}; $display("T|item %0d %h%h", l.num(), l[4][0], l[4][1]);
    o.f(1, 8'h91); $display("T|method %h%h %h%h %h%h", C::cq[0][0], C::cq[0][1], C::cm[1][0], C::cm[1][1], C::cm[2][0], C::cm[2][1]);
    o.f(0, 8'h91); $display("T|method %h%h %h%h %h%h", C::cq[0][0], C::cq[0][1], C::cm[1][0], C::cm[1][1], C::cm[2][0], C::cm[2][1]);
    g(1, 8'h92); g(0, 8'h92);
    l[0] = log_t'(c ? lq[1] : lq[2]); l[1] = log_t'(!c ? l[5] : lq[2]); l[2] = log_t'(c ? C::mk(8'h41) : C::mk(8'h51)); $display("T|rows %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1]);
    l[3] = log_t'(c ? lq.pop_back() : lq.pop_front()); lq.push_back(log_t'(u ? lq[1] : l[3])); $display("T|rows %h%h %0d %h%h", l[3][0], l[3][1], lq.size(), lq[2][0], lq[2][1]);
    e = new; e.a = '{8'h21, 8'h32}; e.aa[5] = 16'h1234; e.nq = '{8'h57, 8'h58, 8'h59}; e.rq.push_back('{8'h41, 8'h42}); e.rq.push_back('{8'h43, 8'h44}); gv = new; gv.v = 16'h1234;
    l[0] = log_t'(u ? get().w : 16'h1234); l[1] = log_t'(u ? 16'h1235 : (get().w)); l[2] = log_t'(u ? get().me().w : 16'h1234); l[3] = log_t'(u ? get().s : 16'h1234); l[4] = log_t'(u ? getv().v : getv().me().v); $display("T|members of a call %h%h %h%b %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1], l[3][0], l[3][1], l[4][0], l[4][1]);
    l[0] = log_t'(c ? h[3:0] : 16'h0); l[1] = log_t'(c ? get().w : 8'h0); l[2] = log_t'(!c ? get().w : 8'hf5); $display("T|widths %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1]);
    l[0] = log_t'(c ? e.aa[5] : 16'h0); l[1] = log_t'(!c ? 16'h0 : e.aa[5]); l[2] = log_t'(c ? gv.get() : 16'h0); l[3] = log_t'(!c ? gv.get() : 16'h1235); $display("T|elements and type parameters %h%h %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1], l[3][0], l[3][1]);
    l[0] = log_t'(c ? get().a : y); l[1] = log_t'(u ? get().a : get().me().a); l[2] = log_t'(u ? get().a : y); $display("T|arrays of a call %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], l[2][0], l[2][1]);
    calls = 0; l[0] = log_t'(c ? get().rq.pop_front() : y); l[1] = log_t'(!c ? get().rq.pop_front() : y); l[2] = log_t'(!c ? get().nq.pop_front() : 16'h0); $display("T|pops of a call %h%h %h%h %0d %0d", l[0][0], l[0][1], l[1][0], l[1][1], e.rq.size(), e.nq.size());
    calls = 0; l[1] = log_t'(!c ? get().rq.pop_front() : y); l[2] = log_t'(!c ? get().nq.pop_front() : 16'h0); $display("T|not selected %0d", calls);
    e.own(1); $display("T|method of an object %h%h %h%h", e.oq[0][0], e.oq[0][1], C::cm[7][0], C::cm[7][1]);
    ta = '{"ab", "cde"}; tq.push_back(ta); td = new[2]; tq[0] = c ? ta : tb; tq.push_back(tb); tq[1] = str_t'(ta); td[0] = !c ? tb : ta; td[1] = u ? ta : tb; $display("T|strings [%s][%s] [%s][%s] [%s][%s] [%s]", tq[0][0], tq[0][1], tq[1][0], tq[1][1], td[0][0], td[0][1], td[1][0]);
    l[0] = log_t'({e.w}); lq[0] = log_t'({4'h1, 12'h234}); lq.push_back(log_t'({e.w})); $display("T|concatenations %h%h %h%h %h%h", l[0][0], l[0][1], lq[0][0], lq[0][1], lq[$][0], lq[$][1]);
    l[0] = log_t'(c ? {4'h1, 12'h235} : 16'h0); lq[0] = log_t'(!c ? 16'h0 : {e.w}); lq.push_back(log_t'(cond(1) ? {4'h1, 12'h236} : 16'h0)); $display("T|concatenations %h%h %h%h %h%h", l[0][0], l[0][1], lq[0][0], lq[0][1], lq[$][0], lq[$][1]);
    l[0] = log_t'({h, 8'h34}); l[1] = log_t'(c ? {h, 8'h35} : 16'h0); lq.push_back(log_t'({h, 8'h36})); $display("T|elements %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1]);
    l[0] = log_t'(c ? o.b + 16'sh0 : 16'h0); l[1] = log_t'(!c ? 16'h0 : o.b + 16'sh0); lq.push_back(log_t'(c ? o.b + 16'sh0 : 16'sh0)); $display("T|full width %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1]);
    l[0] = log_t'(c ? (u ? 8'h12 : 8'h13) : 16'h0); l[1] = log_t'(!c ? 16'sh0 : (u ? o.b : o.b)); lq.push_back(log_t'(!c ? 16'h0 : (u ? h : 8'hf0))); $display("T|x in an arm %h%b %h%h %h%b", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1]);
    calls = 0; l[0] = log_t'(c ? o.b : fs(3) + 16'sd1); l[1] = log_t'(!c ? -fs(3) : o.b); lq.push_back(log_t'(c ? o.b : 16'(fs(3)))); $display("T|calls in an arm %h%h %h%h %h%h %0d", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1], calls);
    l[0] = log_t'(c ? 8'(fs(-3)) - 8'sd1 : 16'sh0); lq.push_back(log_t'(!c ? 16'sh0 : 8'(fs(-3)) - 8'sd1)); $display("T|calls in an arm %h%h %h%h %0d", l[0][0], l[0][1], lq[$][0], lq[$][1], calls);
    wq = '{16'h1232, 16'h1233, 16'h1234}; l[0] = log_t'(c ? wq[$] : 16'h0); l[1] = log_t'(!c ? 16'h0 : wq[$-1]); lq.push_back(log_t'(c ? (wq[$]) : 16'h0)); $display("T|last element %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1]);
    l[0] = log_t'(c ? o.b : get().r4[1]); l[1] = log_t'(!c ? e.r4[cond(1)] : o.b); lq.push_back(log_t'(c ? o.b : 16'($urandom))); $display("T|unknown sign %h%h %h%h %h%h", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1]);
    na = new; nb = new; nb.h.y = 8'h35; nq = '{na, nb}; l[0] = log_t'(c ? nq[$].h : na.h); lq.push_back(log_t'(!c ? na.h : nq[$].h)); $display("T|object of the last element %h%h %h%h", l[0][0], l[0][1], lq[$][0], lq[$][1]);
    sq = '{8'sh83, 8'sh84, 8'sh85}; l[0] = log_t'(c ? sq.pop_front() : 16'sh5); l[1] = log_t'(!c ? 16'sh5 : sq.pop_back()); lq.push_back(log_t'(c ? o.b : sq.pop_front())); $display("T|signed pops %h%h %h%h %h%h %0d", l[0][0], l[0][1], l[1][0], l[1][1], lq[$][0], lq[$][1], sq.size());
    l[0] = log_t'(c ? o.b : s.pop_front()); lq.push_back(log_t'(!c ? s.pop_back() : o.b)); $display("T|unsigned pops %h%h %h%h %0d", l[0][0], l[0][1], lq[$][0], lq[$][1], s.size());
    $finish;
  end
endmodule
"#,
        &[
            "unsigned 00f1 00f1",
            "signed ff81 0081 ff83",
            "nested 00f1 01d3",
            "in an arm 00f1 00f1 00f1",
            "once 001111000x 00f1 0082 3",
            "item 2 00f1",
            "method 0091 0000 ff83",
            "method 0000 ff83 0000",
            "function 0092 0000",
            "function 0000 0092",
            "rows 2122 3132 4142",
            "rows 3132 3 xxxx",
            "members of a call 1234 120011010x 1234 1234 1234",
            "widths 0001 1234 00f5",
            "elements and type parameters 1234 1234 1234 1235",
            "arrays of a call 2132 2132 xxxx",
            "pops of a call 4142 7788 1 3",
            "not selected 0",
            "method of an object 1256 6263",
            "strings [ab][cde] [ab][cde] [ab][cde] []",
            "concatenations 1234 1234 1234",
            "concatenations 1235 1234 1236",
            "elements f134 f135 f136",
            "full width 0083 0083 ff83",
            "x in an arm 000001001x ff83 001111000x",
            "calls in an arm ff83 ff83 ff83 0",
            "calls in an arm fffc fffc 2",
            "last element 1234 1233 1234",
            "unknown sign 0083 0083 0083",
            "object of the last element 1235 1235",
            "signed pops ff83 ff85 ff83 1",
            "unsigned pops 0083 0083 1",
        ],
    );
}

/// §6.3.1, §6.24.3: a cast gives each element of a row the row's element type,
/// whatever names it and in every collection: an x or z bit is 0 in a 2-state
/// element, and the element has the sign of its type.
#[test]
fn elements_of_a_cast_row_have_its_element_type() {
    check(
        r#"typedef bit [7:0] b8_t; typedef enum b8_t {A = 0, B = 1} en_t; typedef struct packed {bit [3:0] a; b8_t [0:0] b; bit [3:0] c;} ps_t;
typedef b8_t bit_t [2]; typedef byte byte_t [2]; typedef logic [7:0] log_t [2]; typedef en_t enu_t [2]; typedef ps_t str_t [1];
class C;
  static bit_t m [int]; static byte_t q [$]; static log_t l [int];
  static function void f(logic [15:0] w); m[2] = bit_t'(w); q.push_back(byte_t'(w)); endfunction
endclass
class P #(type T = logic [7:0]); typedef T row_t [2]; static T m [int][2]; endclass
typedef logic [7:0] src_t [2]; typedef P #(byte) p_t; typedef P #(en_t) pe_t; typedef P #() pl_t;
module top;
  bit_t m [int], q [$], z; byte_t b [int], bs [$]; log_t l [int]; enu_t e [int]; str_t s [int]; src_t sv, sw; logic [15:0] w; logic u = 1'bx;
  function automatic src_t mk(); return sv; endfunction
  function automatic void f(); bit_t lq [$], la [int]; byte_t bq [$]; log_t ll [$]; la[0] = bit_t'(w); lq.push_back(bit_t'(w)); bq.push_back(z); bq[0] = byte_t'(w); ll.push_back(log_t'(w)); $display("T|own %b %b %b %b", lq[0][1], bq[0][1], ll[0][1], la[0][1]); lq.push_back(bit_t'(sv)); lq[0] = bit_t'(sw); $display("T|own copies %b %b", lq[1][1], lq[0][1]); endfunction
  initial begin
    w = 16'b0001x01z_001xz010; z = '{1, 2}; q.push_back(z);
    m[0] = bit_t'(w); b[0] = byte_t'(w); l[0] = log_t'(w); q[0] = bit_t'(w); $display("T|assoc %b %b %b %b", m[0][1], b[0][1], l[0][1], q[0][1]);
    C::m[1] = bit_t'(w); C::l[1] = log_t'(w); C::f(w); $display("T|static %b %b %b %b", C::m[1][0], C::l[1][0], C::m[2][0], C::q[0][0]);
    p_t::m[1] = p_t::row_t'(w); pe_t::m[1] = enu_t'(w); pl_t::m[1] = log_t'(w); $display("T|parameter %b %b %b", p_t::m[1][0], pe_t::m[1][0], pl_t::m[1][0]);
    e[0] = enu_t'(w); s[0] = str_t'(w); $display("T|types %b %b", e[0][1], s[0][0]);
    l[1] = log_t'(bit_t'(w)); m[1] = bit_t'(log_t'(w)); $display("T|nested casts %b %b", l[1][1], m[1][1]);
    f(); m = '{3: bit_t'(w)}; b = '{3: byte_t'(w)}; l = '{3: log_t'(w)}; $display("T|item %b %b %b", m[3][1], b[3][1], l[3][1]);
    m[4] = bit_t'(u ? 16'h1234 : 16'h1235); m[5] = u ? bit_t'(w) : bit_t'(16'h1220); $display("T|x condition %h%h %h%h", m[4][0], m[4][1], m[5][0], m[5][1]);
    sv = '{8'hx1, 8'h2z}; sw = '{8'hz1, 8'h30}; m[6] = bit_t'(sv); C::m[6] = bit_t'(sv); C::q[0] = byte_t'(sv); C::q.push_back(byte_t'(sw)); l[6] = log_t'(sv); $display("T|copies %h%h %h%h %h%h %h%h %h%h", m[6][0], m[6][1], C::m[6][0], C::m[6][1], C::q[0][0], C::q[0][1], C::q[$][0], C::q[$][1], l[6][0], l[6][1]);
    m = '{7: bit_t'(sv), 8: bit_t'(mk())}; $display("T|copied items %h%h %h%h", m[7][0], m[7][1], m[8][0], m[8][1]);
    m[9] = u ? bit_t'(sv) : bit_t'(sw); $display("T|merged copies %h%h", m[9][0], m[9][1]); f();
    w = 16'hf0f1; sv = '{8'hf2, 8'hf3}; C::q = '{byte_t'(w), byte_t'(sv)}; C::q.push_back(byte_t'(sv)); m[1] = bit_t'(C::q[0]); $display("T|signs %0d %0d %0d %0d", C::q[0][0], C::q[1][1], C::q[2][0], m[1][0]);
    b[1] = byte_t'(sv); p_t::m[2] = p_t::row_t'(w); bs.push_back(byte_t'(w)); bs.push_back(byte_t'(sv)); $display("T|signs %0d %0d %0d %0d", b[1][1], p_t::m[2][0], bs[0][1], bs[1][1]);
    $finish;
  end
endmodule
"#,
        &[
            "assoc 00100010 00100010 001xz010 00100010",
            "static 00010010 0001x01z 00010010 00010010",
            "parameter 00010010 00010010 0001x01z",
            "types 00100010 0001001000100010",
            "nested casts 00100010 00100010",
            "own 00100010 00100010 001xz010 00100010",
            "own copies 00000000 00000000",
            "item 00100010 00100010 001xz010",
            "x condition 1234 1200",
            "copies 0120 0120 0120 0130 x12z",
            "copied items 0120 0120",
            "merged copies 0100",
            "own 00100010 00100010 001xz010 00100010",
            "own copies 00100000 00110000",
            "signs -16 -13 -14 240",
            "signs -13 -16 -15 -13",
        ],
    );
}
