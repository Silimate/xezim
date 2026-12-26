//! IEEE 1800-2023 §8.25, §10.9: an assignment pattern for a static collection
//! of a parameterized class stores its items in the element type of the
//! specialization it names, not in that of the parameters' defaults.
//!
//! `C#(128)::s = '{...}` cut every item to the 8 bits of `C#()::s`, and a
//! string or a real bound to a type parameter was stored as a byte.
//!
//! Every case runs with compiled methods, with methods compiled from their
//! first call, and interpreted. The expected values are those of Verilator
//! 5.046.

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

/// §10.9: the items are evaluated before the first one is stored.
#[test]
fn items_that_read_the_collection() {
    check(
        r#"typedef struct { int a; string n; } rec_t;
class C #(int W = 8);
  static bit [W-1:0] s []; static bit [W-1:0] q [$]; static bit [W-1:0] a [int];
  static function void swap(); s = '{s[1], s[0]}; endfunction
endclass
class D #(type T = byte); static T s []; endclass
module top;
  function automatic int sum(); return C#(16)::q.size() * 1000 + C#(16)::q[1]; endfunction
  initial begin
    C#(40)::s = '{40'h12_3456_789a, 2}; C#(40)::s = '{C#(40)::s[1], C#(40)::s[0]}; $display("T|a %h %h", C#(40)::s[0], C#(40)::s[1]);
    C#(40)::swap(); $display("T|b %h %h", C#(40)::s[0], C#(40)::s[1]);
    C#(16)::q = '{7, 8}; C#(16)::q = '{1, sum(), sum()}; $display("T|c %0d %0d %0d", C#(16)::q[0], C#(16)::q[1], C#(16)::q[2]);
    C#(40)::a = '{1: 40'h12_3456_789a, 2: 6}; C#(40)::a = '{1: C#(40)::a[2], 2: C#(40)::a[1]}; $display("T|d %h %h", C#(40)::a[1], C#(40)::a[2]);
    D#(rec_t)::s = '{'{1, "one"}, '{2, "two"}}; D#(rec_t)::s = '{D#(rec_t)::s[1], D#(rec_t)::s[0]}; $display("T|e %0d %s %0d %s", D#(rec_t)::s[0].a, D#(rec_t)::s[0].n, D#(rec_t)::s[1].a, D#(rec_t)::s[1].n);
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
