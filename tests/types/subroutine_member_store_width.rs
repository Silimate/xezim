//! §7.2, §23.6, §11.6.1: a subroutine that writes a member of an unpacked
//! struct variable, or a signal of an instance or interface, stores its whole
//! width. A subroutine body names both as a member access, and compiled code
//! sized the right-hand side at 32 bits.

use super::check_output::check;

/// §10.4.1, §13.4: widths around 32 and 64, 2- and 4-state, signed, from a
/// function and a task, automatic and static, called from an `always` block.
#[test]
fn members_of_every_width_from_an_always_block() {
    check(
        r#"
module top;
  typedef struct {
    byte unsigned b; bit [31:0] w32; bit [32:0] w33; logic [35:0] w36; bit [63:0] w64;
    logic [64:0] w65; bit [129:0] w130; bit signed [35:0] s36; longint l; time t;
  } r_t;
  r_t lv, other;
  bit [129:0] src;
  bit tick;
  function automatic void run();
    lv.b = src; lv.w32 = src; lv.w33 = src; lv.w36 = src; lv.w64 = src;
  endfunction
  task run_task();
    lv.w65 = src; lv.w130 = src; lv.s36 = src; lv.l = lv.s36; lv.t = src;
  endtask
  function void run_formal(input bit [35:0] v);
    other.w36 = v; other.w64 = '1; other.w65 = 65'h1_0000_0000_0000_0001;
  endfunction
  always @(tick) if ($time > 0) begin
    run();
    run_task();
    run_formal(src[39:4]);
    $display("%h %h %h %h %h", lv.b, lv.w32, lv.w33, lv.w36, lv.w64);
    $display("%h %h %h %h %h", lv.w65, lv.w130, lv.s36, lv.l, lv.t);
    $display("%h %h %h", other.w36, other.w64, other.w65);
  end
  initial begin
    #1 src = 130'h2_fedc_ba98_7654_3211_89ab_cdef_0123_4567; tick = !tick;
    #1 src = ~src; tick = !tick;
    #1;
  end
endmodule
"#,
        &[
            "67 01234567 101234567 f01234567 89abcdef01234567",
            "189abcdef01234567 2fedcba987654321189abcdef01234567 f01234567 ffffffff01234567 89abcdef01234567",
            "ef0123456 ffffffffffffffff 10000000000000001",
            "98 fedcba98 0fedcba98 0fedcba98 76543210fedcba98",
            "076543210fedcba98 10123456789abcdee76543210fedcba98 0fedcba98 00000000fedcba98 76543210fedcba98",
            "10fedcba9 ffffffffffffffff 10000000000000001",
        ],
    );
}

/// §11.4.1, §11.4.2, §11.4.12, §11.6.1: the member's width is the context of
/// an operator's operands and splits a concatenation target.
#[test]
fn operators_and_concatenation_targets() {
    check(
        r#"
module top;
  typedef struct { bit [7:0] a; bit [35:0] m; bit [39:0] n; } r_t;
  typedef struct packed { bit [7:0] x; bit [39:0] y; } p_t;
  typedef struct { p_t p; bit k; } q_t;
  r_t lv;
  q_t q;
  bit [35:0] src, got;
  bit [3:0] nib;
  bit tick;
  function automatic void ops();
    lv.m = src; lv.m += 36'h1_0000_00ff; $display("%h", lv.m);
    lv.m <<= 3; $display("%h", lv.m);
    lv.m >>= 5; $display("%h", lv.m);
    lv.m = 36'h0_ffff_ffff; lv.m++; $display("%h", lv.m);
    --lv.m; $display("%h", lv.m);
    lv.m = src[31:0] + src[31:0]; $display("%h", lv.m);
    lv.m = ~nib; $display("%h", lv.m);
    lv.m = nib[0] ? '1 : src; $display("%h", lv.m);
  endfunction
  function automatic void parts();
    {lv.m, nib} = 40'hfe_dcba_9875; $display("%h %h", lv.m, nib);
    {nib, lv.m} = 40'h12_3456_789a; $display("%h %h", nib, lv.m);
    {lv.m, lv.n} = {src, 40'hab_cdef_0123}; $display("%h %h", lv.m, lv.n);
    got = (lv.n = 40'h98_7654_3210); $display("%h %h", got, lv.n);
    q.p = {8'h5a, 40'hfe_dcba_9876}; $display("%h", q.p);
  endfunction
  always @(posedge tick) begin
    ops();
    parts();
  end
  initial begin
    nib = 4'h5; src = 36'h9_8765_4321;
    #1 tick = 1;
    #1;
  end
endmodule
"#,
        &[
            "a87654420",
            "43b2a2100",
            "021d95108",
            "100000000",
            "0ffffffff",
            "10eca8642",
            "ffffffffa",
            "fffffffff",
            "fedcba987 5",
            "1 23456789a",
            "987654321 abcdef0123",
            "876543210 9876543210",
            "5afedcba9876",
        ],
    );
}

/// §6.12.1, §6.16, §10.7: a string member keeps its text, which was cut to
/// four characters, and a real member its fraction.
#[test]
fn string_and_real_members() {
    check(
        r#"
module top;
  typedef struct { byte b; string s; real r; longint l; } r_t;
  r_t lv, other;
  string names [2];
  bit [7:0] u = 8'hff;
  int unsigned one = 1;
  bit tick;
  function automatic void text();
    lv.s = other.s; $display("%s", lv.s);
    lv.s = names[1]; $display("%s", lv.s);
    lv.s = {lv.s, " and more"}; $display("%s", lv.s);
    lv.s = names[0].substr(4, 11); $display("%s", lv.s);
    lv.s = "a literal string"; $display("%s", lv.s);
  endfunction
  function automatic void reals();
    lv.r = 1.0 / 8.0; $display("%f", lv.r);
    lv.r = other.r; $display("%f", lv.r);
    lv.r += 0.25; $display("%f", lv.r);
    lv.r = u + u; $display("%f", lv.r);
    lv.r = one - 2; $display("%f", lv.r);
    lv.l = other.r; $display("%0d", lv.l);
  endfunction
  always @(posedge tick) begin
    text();
    reals();
  end
  initial begin
    names[0] = "the first name"; names[1] = "the second name";
    other.s = "the other struct"; other.r = 7.0e9;
    #1 tick = 1;
    #1;
  end
endmodule
"#,
        &[
            "the other struct",
            "the second name",
            "the second name and more",
            "first na",
            "a literal string",
            "0.125000",
            "7000000000.000000",
            "7000000000.250000",
            "254.000000",
            "4294967295.000000",
            "7000000000",
        ],
    );
}

/// §9.2.2.2, §9.2.2.4, §13.3: from `always_comb` and `always_ff`, blocking
/// and nonblocking.
#[test]
fn members_written_from_always_comb_and_always_ff() {
    check(
        r#"
module top;
  typedef struct { bit [3:0] a; logic [99:0] m; } r_t;
  r_t c, f;
  bit [99:0] src;
  bit clk;
  function automatic void comb(); c.a = 4'h3; c.m = ~src; endfunction
  task automatic seq(); f.a <= 4'h4; f.m <= src; endtask
  always_comb comb();
  always_ff @(posedge clk) seq();
  initial begin
    src = 100'h1_2345_6789_abcd_ef01_2345_6789;
    #1 clk = 1;
    #1 $display("%h %h", c.a, c.m);
    $display("%h %h", f.a, f.m);
  end
endmodule
"#,
        &["3 edcba9876543210fedcba9876", "4 123456789abcdef0123456789"],
    );
}

/// §8.6, §13.4, §26.2: a function called often from an `initial` block, a
/// class method and a package function compile on their own after some calls.
#[test]
fn members_written_by_subroutines_called_often() {
    check(
        r#"
package pk;
  typedef struct { byte b; bit [63:0] m; string s; real r; } r_t;
  r_t pv;
  class worker;
    static function void put_static(bit [63:0] v);
      pv.m = v; pv.s = $sformatf("value %h", v); pv.r = v[7:0] * 0.5;
    endfunction
  endclass
  function automatic void put_package(bit [63:0] v); pv.m = v; endfunction
endpackage
module top;
  import pk::*;
  r_t lv;
  class C;
    function void put(bit [63:0] v); lv.m = v; lv.m += 64'h1_0000_0000; endfunction
  endclass
  C c = new;
  bit [63:0] v = 64'hfedc_ba98_7654_3210;
  int bad [4];
  function automatic void put_module(); lv.m = v; lv.r = v[7:0] * 0.25; endfunction
  initial begin
    for (int i = 0; i < 100; i++) begin
      v = {v[62:0], v[63] ^ v[5]};
      put_module();
      if (lv.m !== v || lv.r != v[7:0] * 0.25) bad[0]++;
      c.put(v);
      if (lv.m !== v + 64'h1_0000_0000) bad[1]++;
      pk::put_package(v);
      if (pv.m !== v) bad[2]++;
      worker::put_static(~v);
      if (pv.m !== ~v || pv.s != $sformatf("value %h", ~v) || pv.r != (~v & 64'hff) * 0.5) bad[3]++;
    end
    $display("%0d %0d %0d %0d", bad[0], bad[1], bad[2], bad[3]);
  end
endmodule
"#,
        &["0 0 0 0"],
    );
}

/// §6.21, §13.4, §23.9: a formal or a local hides the module's variable of its
/// name, and an instance's variable is not that of the top module.
#[test]
fn hidden_and_instance_variables() {
    check(
        r#"
module child(input bit tick, input bit [35:0] src);
  typedef struct { bit a; bit [35:0] m; } r_t;
  r_t lv;
  function automatic void run(); lv.m = src; endfunction
  always @(posedge tick) run();
endmodule
module top;
  typedef struct { bit a; bit [35:0] m; } r_t;
  typedef struct { bit a; bit [69:0] m; } w_t;
  r_t lv;
  bit [35:0] src;
  bit [69:0] got;
  bit tick;
  child u(tick, ~src);
  function automatic void local_one(); w_t lv; lv.m = {src, src[35:2]}; got = lv.m; endfunction
  function automatic void formal_one(w_t lv); lv.m = {src, src[33:0]}; got = lv.m; endfunction
  always @(posedge tick) begin
    w_t w;
    local_one(); $display("%h %h", lv.m, got);
    formal_one(w); $display("%h %h", lv.m, got);
  end
  initial begin
    lv.m = 36'h1_2345_6789; src = 36'h9_8765_4321;
    #1 tick = 1;
    #1 $display("%h %h", lv.m, u.lv.m);
  end
endmodule
"#,
        &[
            "123456789 261d950c8661d950c8",
            "123456789 261d950c8587654321",
            "123456789 6789abcde",
        ],
    );
}

/// §11.6.1, §11.8.1: a member narrower than 32 bits is the context too, so a
/// carry or an inverted bit above it does not come back in a right shift.
#[test]
fn members_narrower_than_an_int() {
    check(
        r#"
module top;
  typedef struct { bit [7:0] a; bit [15:0] h; bit signed [7:0] s; } r_t;
  r_t lv;
  bit [7:0] x = 8'hf0, y = 8'h33;
  bit tick;
  function automatic void run();
    lv.a = (x + y) >> 1; $display("%h", lv.a);
    lv.a = ~x >> 4; $display("%h", lv.a);
    lv.h = x * 16'h1234 / 16'h7; $display("%h", lv.h);
    lv.s = (x + y) >>> 1; $display("%h", lv.s);
  endfunction
  always @(posedge tick) run();
  initial begin
    #1 tick = 1;
    #1;
  end
endmodule
"#,
        &["11", "00", "0264", "11"],
    );
}

/// §23.6, §25.3: signals of an instance and of an interface, from a function,
/// a task and a task with delays called from `always` blocks.
#[test]
fn instance_and_interface_signals_from_always_blocks() {
    check(
        r#"
interface bus_if;
  logic [63:0] data; logic [7:0] low; string s; real r; shortreal q;
endinterface
module child;
  bit [99:0] data; bit [7:0] low; string s; real r; shortreal q;
endmodule
module top;
  bus_if bus();
  child u();
  bit [99:0] v = 100'h1_2345_6789_abcd_ef01_2345_6789;
  bit [7:0] x = 8'hf0, y = 8'h33;
  bit clk;
  string text = "a longer text";
  function automatic void f();
    bus.data = v; bus.low = (x + y) >> 1; bus.s = text; bus.r = 2.75; bus.q = 2.75;
  endfunction
  task automatic t();
    u.data = v; u.low = (x + y) >> 1; u.s = {text, "!"}; u.r = 0.75; u.q = 1.5;
  endtask
  task automatic slow(input bit [99:0] a);
    #1 bus.data = a; u.data = ~a;
    #1 bus.data += 64'h1_0000_0000; u.r = 3.5;
  endtask
  always @(posedge clk) begin f(); t(); end
  always begin @(negedge clk); slow(v); end
  initial begin
    #5 clk = 1;
    #1 $display("%h %h %s %f %f", bus.data, bus.low, bus.s, bus.r, bus.q);
    $display("%h %h %s %f %f", u.data, u.low, u.s, u.r, u.q);
    #5 clk = 0;
    #5 $display("%h %h %f", bus.data, u.data, u.r);
    $finish;
  end
endmodule
"#,
        &[
            "abcdef0123456789 11 a longer text 2.750000 2.750000",
            "123456789abcdef0123456789 11 a longer text! 0.750000 1.500000",
            "abcdef0223456789 edcba9876543210fedcba9876 3.500000",
        ],
    );
}

/// §23.6, §25.3, §8.6: the same signals from a function and a class method
/// that an `initial` block calls often.
#[test]
fn instance_and_interface_signals_from_subroutines_called_often() {
    check(
        r#"
interface bus_if; logic [63:0] data; string s; real r; shortreal q; endinterface
module child; bit [35:0] data; bit [7:0] low; endmodule
module top;
  bus_if bus();
  child u();
  class driver;
    function void drive(bit [63:0] v);
      bus.data = v; bus.s = $sformatf("%h", v); bus.r = 2.75; bus.q = 1.75;
    endfunction
  endclass
  driver d = new;
  bit [63:0] v = 64'hfedc_ba98_7654_3210;
  int bad [3];
  function automatic void put(bit [63:0] a);
    u.data = a; u.low = (a[7:0] + a[15:8]) >> 1;
  endfunction
  function automatic void put_bus(); bus.data = ~v; bus.r = v[7:0] + 0.5; endfunction
  function automatic bit [7:0] half(bit [7:0] a, bit [7:0] b); half = a + b; return half >> 1; endfunction
  initial begin
    for (int i = 0; i < 60; i++) begin
      v = {v[62:0], v[63] ^ v[5]};
      #1 put(v);
      if (u.data !== v[35:0] || u.low !== half(v[7:0], v[15:8])) bad[0]++;
      put_bus();
      #1 if (bus.data !== ~v || bus.r != v[7:0] + 0.5) bad[1]++;
      d.drive(v);
      #1 if (bus.data !== v || bus.s != $sformatf("%h", v) || bus.r != 2.75 || bus.q != 1.75) bad[2]++;
    end
    $display("%0d %0d %0d", bad[0], bad[1], bad[2]);
  end
endmodule
"#,
        &["0 0 0"],
    );
}

/// §10.4.2, §25.9, §13.3: neighbours of these stores that keep their value: a
/// nonblocking assignment, a virtual interface, a plain variable, a 32-bit
/// signal, and a task called from an `initial` block, with and without delays.
#[test]
fn neighbouring_stores_called_often() {
    check(
        r#"
interface bus_if; logic [63:0] data, vdata; real r; endinterface
module child; int w; bit [63:0] data; endmodule
module top;
  typedef struct { byte b; bit [63:0] m; string s; } r_t;
  r_t lv;
  bus_if bus();
  virtual bus_if vif = bus;
  child u();
  bit [63:0] plain, v = 64'h0123_4567_89ab_cdef;
  real plain_real;
  int bad [5];
  task automatic nonblocking(); bus.data <= v; endtask
  function automatic void through_vif(); vif.vdata = v; vif.r = 2.75; endfunction
  function automatic void variables(); plain = v; plain_real = 2.75; u.w = v; endfunction
  task automatic at_once(); lv.m = v; lv.s = "longer than four"; u.data = v; endtask
  task automatic delayed(bit [63:0] a); #1 lv.m = a; u.data = ~a; #1 lv.s = "after a delay"; endtask
  initial begin
    for (int i = 0; i < 60; i++) begin
      v = {v[62:0], v[63] ^ v[5]};
      nonblocking();
      #1 if (bus.data !== v) bad[0]++;
      through_vif();
      #1 if (bus.vdata !== v || bus.r != 2.75) bad[1]++;
      variables();
      #1 if (plain !== v || plain_real != 2.75 || u.w !== int'(v)) bad[2]++;
      at_once();
      if (lv.m !== v || lv.s != "longer than four" || u.data !== v) bad[3]++;
      delayed(~v);
      if (lv.m !== ~v || lv.s != "after a delay" || u.data !== v) bad[4]++;
    end
    $display("%0d %0d %0d %0d %0d", bad[0], bad[1], bad[2], bad[3], bad[4]);
  end
endmodule
"#,
        &["0 0 0 0 0"],
    );
}
