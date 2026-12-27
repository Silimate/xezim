//! IEEE 1800-2023 §11.8: signed X/Z sign-extension and signedness
//! preservation across width conversion, arithmetic, and constant size casts.
//!
//! §11.8.2 / §11.8.4: when a signed operand is extended to a wider context,
//! its MOST SIGNIFICANT BIT is replicated; when that MSB is X or Z the
//! extension fills with the same X/Z rather than a known zero. §11.8.1 keeps
//! the both-signed flag on the arithmetic X result, and §6.24.1/§11.7 keeps
//! the operand's signedness on a constant-sized cast `N'(v)` (issue #2028 #11).
//! A cast to an integral type (`shortint'(v)`) has that type's width and sign
//! in the expression around it (§6.24.1, §11.6.1).

use crate::harness::{Order, check};

#[test]
fn c11_8_signed_x_extends_x_not_zero() {
    check(
        "signed_x_sign_extension",
        r#"
module top;
    logic signed [3:0] a = 4'sbx001;
    logic signed [7:0] r1;
    logic signed [7:0] P;
    // A signed X MSB must X-extend in a widening context, not zero-extend.
    initial begin
        r1 = a | 8'sb0;
        $display("T|r1=%b", r1);
    end
    // §6.24.1 / §11.7: a constant-sized cast likewise X-extends.
    localparam signed [7:0] Q = 8'(4'sbx001);
    initial begin
        P = Q;
        $display("T|P=%b", P);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &["T|r1=xxxxx001", "T|P=xxxxx001"],
        &[],
    );
}

#[test]
fn c11_8_signed_z_arith_shift_and_widen() {
    check(
        "signed_z_sign_extension",
        r#"
module top;
    logic signed [3:0] b = 4'sbz001;
    logic signed [7:0] r2;
    initial begin
        // `>>` on a signed LHS fills with the Z sign bit; the 8-bit result
        // X/Z-extends to 0zzzzz00.
        r2 = b >> 1;
        $display("T|r2=%b", r2);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &["T|r2=0zzzzz00"],
        &[],
    );
}

#[test]
fn c11_8_signed_arith_x_keeps_signedness() {
    check(
        "signed_arith_x_keeps_signedness",
        r#"
module top;
    logic signed [3:0] s1 = 4'sb1000, s2 = 4'sbx000;
    logic signed [0:0] sh = 1'bx;
    logic signed [7:0] r3, r4;
    initial begin
        r3 = 4'(s1 + s2);       // X result keeps both-signed -> X-extends to 8 bits
        r4 = 4'(s1 << sh);      // X shift amount likewise
        $display("T|r3=%b r4=%b", r3, r4);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &["T|r3=xxxxxxxx r4=xxxxxxxx"],
        &[],
    );
}

#[test]
fn c11_7_const_sized_cast_keeps_signedness() {
    check(
        "const_sized_cast_keeps_signedness",
        r#"
module top;
    localparam int N = 8;
    localparam bit LT = (N'(-4'sd1) < 0);
    initial begin
        $display("T|LT=%b", LT);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &["T|LT=1"],
        &[],
    );
}

/// §6.24.1, §11.6.1, §11.8.1: a cast to an integral type is as wide as that
/// type, and has its sign, in the expression around it, in a clocked block,
/// `always_comb` and a continuous assignment. Each bit of `f` compares the
/// 9-bit `s` with `|` or `?:` over a wider cast, whose top bits (`8000`,
/// `18000`, `ff80`) make it greater than `s` extended with zeros. `fs` shifts
/// the cast's top byte down, and `time'(u)` is unsigned, so the signed `sb`
/// is extended with zeros.
#[test]
fn c6_24_1_type_cast_sizes_the_expression_around_it() {
    check(
        "type_cast_sizes_its_context",
        r#"
module top;
    logic clk = 0;
    logic signed [8:0] s = -9'sd2;
    logic signed [4:0] sb = -5'sd3;
    logic [16:0] u = 17'h18000;
    logic [16:0] v = 17'h00080;
    logic c = 0;
    logic [3:0] f, m;
    logic [8:0] fs, ms;
    logic [63:0] ft, mt;
    wire [3:0] w;
    wire [8:0] ws;
    wire [63:0] wt;
    always @(posedge clk) begin
        f = {s > (1'b0 | shortint'(u)), s > (c ? 1'b0 : shortint'(u)),
             s > (1'b0 | int'(u)), s > (c ? 1'b0 : shortint'(byte'(v)))};
        fs = (1'b0 | shortint'(u)) >> 8;
        ft = sb + time'(u);
    end
    always_comb begin
        m = {s > (1'b0 | shortint'(u)), s > (c ? 1'b0 : shortint'(u)),
             s > (1'b0 | int'(u)), s > (c ? 1'b0 : shortint'(byte'(v)))};
        ms = (1'b0 | shortint'(u)) >> 8;
        mt = sb + time'(u);
    end
    assign w = {s > (1'b0 | shortint'(u)), s > (c ? 1'b0 : shortint'(u)),
                s > (1'b0 | int'(u)), s > (c ? 1'b0 : shortint'(byte'(v)))};
    assign ws = (1'b0 | shortint'(u)) >> 8;
    assign wt = sb + time'(u);
    initial begin
        #1 clk = 1;
        #1 $display("T|f=%b fs=%h ft=%h", f, fs, ft);
        $display("T|m=%b ms=%h mt=%h", m, ms, mt);
        $display("T|w=%b ws=%h wt=%h", w, ws, wt);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &[
            "T|f=0000 fs=080 ft=000000000001801d",
            "T|m=0000 ms=080 mt=000000000001801d",
            "T|w=0000 ws=080 wt=000000000001801d",
        ],
        &[],
    );
}

#[test]
fn c11_8_unsigned_x_still_zero_extends() {
    check(
        "unsigned_x_zero_extends",
        r#"
module top;
    // Negative control: an UNSIGNED X MSB still zero-extends.
    logic [3:0] u = 4'bx001;
    logic [7:0] r;
    initial begin
        r = u | 8'b0;
        $display("T|r=%b", r);
    end
endmodule
"#,
        "top",
        Order::Exact,
        &["T|r=0000x001"],
        &[],
    );
}