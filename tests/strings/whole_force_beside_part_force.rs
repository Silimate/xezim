//! IEEE 1800-2023 §10.6.2: a force of a whole signal, from a `force`
//! statement or from C (`vpi_put_value` with `vpiForceFlag`, §38.34, or
//! `uvm_hdl_force`), replaces every force on the signal, whole or in part,
//! and a later force of part of the signal leaves its other bits forced.

use std::path::{Path, PathBuf};
use std::process::Command;

const C: &str = r#"
#include "vpi_user.h"

static int counts[8];

static PLI_INT32 count(p_cb_data data) {
    counts[data->reason & 7]++;
    return 0;
}

static void put(const char *name, int value, int flag) {
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h) {
        vpi_printf("VPI FAIL: missing %s\n", name);
        return;
    }
    s_vpi_value v = { .format = vpiIntVal, .value.integer = value };
    vpi_put_value(h, &v, NULL, flag);
    vpi_free_object(h);
}

void vf(const char *name, int value) { put(name, value, vpiForceFlag); }

void vr(const char *name) { put(name, 0, vpiReleaseFlag); }

/* Counts the cbForce and cbRelease callbacks on `name`. */
void cbon(const char *name) {
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h) {
        vpi_printf("VPI FAIL: missing %s\n", name);
        return;
    }
    s_vpi_time t = { .type = vpiSuppressTime };
    s_vpi_value v = { .format = vpiSuppressVal };
    s_cb_data cb = { .cb_rtn = count, .obj = h, .time = &t, .value = &v };
    cb.reason = cbForce;
    vpi_register_cb(&cb);
    cb.reason = cbRelease;
    vpi_register_cb(&cb);
}

int cbn(int reason) { return counts[reason & 7]; }

/* Releases `name` and gives its value read in the same call. */
int vrr(const char *name) {
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h) {
        vpi_printf("VPI FAIL: missing %s\n", name);
        return -1;
    }
    s_vpi_value v = { .format = vpiIntVal };
    vpi_put_value(h, &v, NULL, vpiReleaseFlag);
    vpi_get_value(h, &v);
    vpi_free_object(h);
    return v.value.integer;
}
"#;

const PART_THEN_C: &str = r#"
`timescale 1ns/1ns
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic clk = 0;
  logic [7:0] d = 8'h10, v = 8'h10, q, c;
  wire [7:0] w = d;
  wire [7:0] r = w;
  int ok;
  always #5 clk = ~clk;
  always_ff @(posedge clk) q <= d;
  always_comb c = d;
  task show(string s);
    $display("T| %s v=%h q=%h c=%h w=%h r=%h", s, v, q, c, w, r);
  endtask
  initial begin
    #6 force v[0] = 1; force q[0] = 1; force c[0] = 1; force w[0] = 1;
    vf("top.v", 8'h55); vf("top.q", 8'h55); vf("top.c", 8'h55); vf("top.w", 8'h55);
    v = 8'hf0; d = 8'hf0;
    #10 show("vpi over part");
    vr("top.v"); vr("top.q"); vr("top.c"); vr("top.w");
    #1 show("vpi released");
    v = 8'h0e; d = 8'h0e;
    #10 show("written 0e");
    force v[0] = 1; force q[0] = 1; force c[0] = 1; force w[0] = 1;
    ok = uvm_hdl_force("top.v", 8'h66); ok = uvm_hdl_force("top.q", 8'h66);
    ok = uvm_hdl_force("top.c", 8'h66); ok = uvm_hdl_force("top.w", 8'h66);
    v = 8'hf0; d = 8'hf0;
    #10 show("uvm over part");
    ok = uvm_hdl_release("top.v"); ok = uvm_hdl_release("top.q");
    ok = uvm_hdl_release("top.c"); ok = uvm_hdl_release("top.w");
    v = 8'h0c; d = 8'h0c;
    #10 show("uvm released");
    $finish;
  end
endmodule
"#;

const C_THEN_PART: &str = r#"
`timescale 1ns/1ns
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic clk = 0;
  logic [7:0] d = 8'h10, v = 8'h10, q, c;
  wire [7:0] w = d;
  wire [7:0] r = w;
  int ok;
  always #5 clk = ~clk;
  always_ff @(posedge clk) q <= d;
  always_comb c = d;
  task show(string s);
    $display("T| %s v=%h q=%h c=%h w=%h r=%h", s, v, q, c, w, r);
  endtask
  initial begin
    #6 vf("top.v", 8'h66); vf("top.q", 8'h66); vf("top.c", 8'h66); vf("top.w", 8'h66);
    force v[0] = 1; force q[0] = 1; force c[0] = 1; force w[0] = 1;
    v = 8'h80; d = 8'h80;
    #10 show("part over vpi");
    release v[0]; release q[0]; release c[0]; release w[0];
    v = 8'h82; d = 8'h82;
    #10 show("part released");
    vr("top.v"); vr("top.q"); vr("top.c"); vr("top.w");
    v = 8'h13; d = 8'h13;
    #10 show("vpi released");
    ok = uvm_hdl_force("top.v", 8'h66); ok = uvm_hdl_force("top.q", 8'h66);
    ok = uvm_hdl_force("top.c", 8'h66); ok = uvm_hdl_force("top.w", 8'h66);
    force v[0] = 1; force q[0] = 1; force c[0] = 1; force w[0] = 1;
    v = 8'h80; d = 8'h80;
    #10 show("part over uvm");
    release v[0]; release q[0]; release c[0]; release w[0];
    v = 8'h82; d = 8'h82;
    #10 show("part released");
    ok = uvm_hdl_release("top.v"); ok = uvm_hdl_release("top.q");
    ok = uvm_hdl_release("top.c"); ok = uvm_hdl_release("top.w");
    v = 8'h14; d = 8'h14;
    #10 show("uvm released");
    $finish;
  end
endmodule
"#;

const SAME: &str = r#"
`timescale 1ns/1ns
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function void cbon(input string n);
  import "DPI-C" context function int cbn(input int r);
  logic [7:0] v = 8'h10, d = 8'h10;
  wire [7:0] w = d;
  int vpe = 0, vch = 0, wpe = 0, wch = 0;
  always @(posedge v[0]) vpe++;
  always @(v) vch++;
  always @(posedge w[0]) wpe++;
  always @(w) wch++;
  task show(string s);
    $display("T| %s v=%h %0d %0d w=%h %0d %0d cb=%0d/%0d", s, v, vpe, vch, w, wpe, wch, cbn(3), cbn(4));
  endtask
  initial begin
    cbon("top.v"); cbon("top.w");
    #1 force v[0] = 1; force w[0] = 1;
    #1 show("part");
    vf("top.v", 8'h11); vf("top.w", 8'h11);
    #1 show("vpi, same value");
    v = 8'h20; d = 8'h20;
    #1 show("written");
    force v[0] = 1; force w[0] = 1;
    #1 show("part again");
    vf("top.v", 8'h11); vf("top.w", 8'h11);
    #1 show("vpi again");
    vr("top.v"); vr("top.w");
    #1 show("vpi released");
    v = 8'h30;
    #1 show("written");
    $finish;
  end
endmodule
"#;

const MEMBERS: &str = r#"
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  typedef struct packed { logic [3:0] a; logic [3:0] b; } p_t;
  p_t ps = 0;
  logic [7:0] arr [2];
  logic [7:0] e = 0, a = 1;
  initial begin
    ps = 8'h12;
    force ps.a[0] = 1'b0;
    vf("top.ps", 8'h55);
    ps = 8'hff;
    #1 $display("T| member, vpi ps=%h", ps);
    vr("top.ps");
    ps = 8'h0e;
    #1 $display("T| released ps=%h", ps);
    vf("top.ps", 8'h66);
    force ps.b = 4'h0;
    ps = 8'h99;
    #1 $display("T| vpi, member ps=%h", ps);
    release ps.b;
    ps = 8'h99;
    #1 $display("T| member released ps=%h", ps);
    vr("top.ps");
    ps = 8'h13;
    #1 $display("T| released ps=%h", ps);
    arr[0] = 8'h01; arr[1] = 8'h10;
    force arr[1][0] = 1'b1;
    vf("top.arr[1]", 8'h55);
    arr[1] = 8'hf0;
    #1 $display("T| element part, vpi arr=%h %h", arr[1], arr[0]);
    vr("top.arr[1]");
    arr[1] = 8'h0e;
    #1 $display("T| released arr=%h", arr[1]);
    vf("top.arr[1]", 8'h66);
    force arr[1][0] = 1'b1;
    arr[1] = 8'h80;
    #1 $display("T| vpi, element part arr=%h", arr[1]);
    release arr[1][0];
    arr[1] = 8'h80;
    #1 $display("T| part released arr=%h", arr[1]);
    vr("top.arr[1]");
    arr[1] = 8'h13;
    #1 $display("T| released arr=%h", arr[1]);
    force e = a;
    vf("top.e", 8'h55);
    a = 3;
    #1 $display("T| vpi over force e = a: e=%h", e);
    vr("top.e");
    a = 4;
    #1 $display("T| released e=%h", e);
    e = 9;
    #1 $display("T| written e=%h", e);
  end
endmodule
"#;

const PORTS: &str = r#"
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module rd(input wire [7:0] i, output wire [7:0] y);
  assign y = i;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic [7:0] d = 8'h10;
  wire [7:0] w, y;
  int ok, pe = 0, ch = 0;
  leaf u(w, d);
  rd r(w, y);
  always @(posedge w[0]) pe++;
  always @(w) ch++;
  task st(string s);
    #1 $display("T| %s w=%h r.i=%h y=%h pe=%0d ch=%0d", s, w, r.i, y, pe, ch);
  endtask
  // A force from C, by vpi_put_value or by uvm_hdl_force.
  task cf(int uvm, string n, logic [7:0] v);
    if (uvm) ok = uvm_hdl_force(n, v); else vf(n, v);
  endtask
  task cr(int uvm, string n);
    if (uvm) ok = uvm_hdl_release(n); else vr(n);
  endtask
  initial begin
    for (int k = 0; k < 2; k++) begin
      d = 8'h10; st(k ? "uvm_hdl_force" : "vpi_put_value");
      force u.o[0] = 1; d = 8'h20; st("u.o[0]");
      cf(k, "top.w", 8'h55); st("C on w"); d = 8'h30; st("d=30");
      cr(k, "top.w"); st("C released"); d = 8'h40; st("d=40");
      force w[0] = 1; d = 8'h50; st("w[0]");
      cf(k, "top.u.o", 8'h66); st("C on u.o"); d = 8'h60; st("d=60");
      cr(k, "top.u.o"); st("C released"); d = 8'h70; st("d=70");
      force r.i[0] = 1; d = 8'h80; st("r.i[0]");
      cf(k, "top.w", 8'h77); st("C on w"); d = 8'h90; st("d=90");
      cr(k, "top.w"); st("C released"); d = 8'ha0; st("d=a0");
      force w[0] = 1; d = 8'hb0; st("w[0]");
      cf(k, "top.r.i", 8'h88); st("C on r.i"); d = 8'hc0; st("d=c0");
      cr(k, "top.r.i"); st("C released"); d = 8'hd0; st("d=d0");
      cf(k, "top.r.i", 8'h66); force w[0] = 1; st("C on r.i, w[0]"); d = 8'h80; st("d=80");
      release w[0]; st("w[0] released"); d = 8'h91; st("d=91");
      cr(k, "top.r.i"); st("C released"); d = 8'ha0; st("d=a0");
      cf(k, "top.u.o", 8'h66); force w[0] = 1; st("C on u.o, w[0]"); d = 8'h50; st("d=50");
      release w[0]; st("w[0] released"); d = 8'h60; st("d=60");
      cr(k, "top.u.o"); st("C released"); d = 8'h70; st("d=70");
      force u.o[0] = 1; d = 8'h20; st("u.o[0]");
      cf(k, "top.w", 8'h21); st("C on w, same value"); d = 8'h30; st("d=30");
      cr(k, "top.w"); st("C released"); d = 8'h40; st("d=40");
    end
  end
endmodule
"#;

const ASSIGN: &str = r#"
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic [7:0] v = 0, a = 8'h11;
  int ok;
  initial begin
    assign v = a;
    vf("top.v", 8'h55);
    a = 8'h22;
    #1 $display("T| vpi over assign v=%h", v);
    vr("top.v");
    #1 $display("T| vpi released v=%h", v);
    a = 8'h33;
    #1 $display("T| assign drives v=%h", v);
    ok = uvm_hdl_force("top.v", 8'h66);
    a = 8'h44;
    #1 $display("T| uvm over assign v=%h", v);
    ok = uvm_hdl_release("top.v");
    #1 $display("T| uvm released v=%h", v);
    a = 8'h55;
    #1 $display("T| assign drives v=%h", v);
    deassign v;
    a = 8'h66;
    #1 $display("T| deassigned v=%h", v);
  end
endmodule
"#;

const USTRUCT: &str = r#"
module top;
  typedef struct { logic [3:0] a; logic [3:0] b; } s_t;
  s_t s;
  initial begin
    s.a = 4'h1; s.b = 4'h2;
    force s = '{a: 4'h5, b: 4'h6};
    force s.a[0] = 1'b0;
    s.a = 4'hf; s.b = 4'hf;
    #1 $display("T| part over whole a=%h b=%h", s.a, s.b);
    release s.a[0];
    s.a = 4'h9;
    #1 $display("T| part released a=%h b=%h", s.a, s.b);
    release s;
    s.a = 4'h3; s.b = 4'h4;
    #1 $display("T| released a=%h b=%h", s.a, s.b);
  end
endmodule
"#;

const READERS: &str = r#"
module sub(input wire [7:0] i, output wire [7:0] o);
  assign o = i;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic [7:0] d = 8'h10, cz;
  wire [7:0] w = d;
  wire [7:0] z = w;
  wire [7:0] y;
  int ok;
  sub u(.i(w), .o(y));
  always_comb cz = w;
  task show(string s);
    #1 $display("T| %s w=%h z=%h y=%h cz=%h", s, w, z, y, cz);
  endtask
  initial begin
    #1 vf("top.w", 8'h55); show("vpi on w");
    d = 8'h20; show("driver changed");
    vr("top.w"); show("released");
    vf("top.u.i", 8'h66); show("vpi on u.i");
    vr("top.u.i"); show("released");
    force w = 8'h11; vf("top.w", 8'h77); show("vpi over force");
    vr("top.w"); show("released");
    ok = uvm_hdl_force("top.w", 8'h88); show("uvm on w");
    d = 8'h30; show("driver changed");
    ok = uvm_hdl_release("top.w"); show("released");
    ok = uvm_hdl_force("top.u.i", 8'h99); show("uvm on u.i");
    ok = uvm_hdl_release("top.u.i"); show("released");
  end
endmodule
"#;

const SLICES: &str = r#"
`timescale 1ns/1ns
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  logic clk = 0;
  logic [7:0] d = 8'h10;
  // A bit from C is `x[3]`; a range is a member of a packed struct:
  // `x.b` (bits 5:4) or `x.c` (bits 3:2).
  typedef struct packed { logic [1:0] a, b, c, e; } s_t;
  s_t v = 8'h10, q;
  wire s_t w = d;
  wire [7:0] r = w;
  wire s_t pw;
  logic [7:0] mem [1:3];
  logic [7:0] dm [3:0];
  int ok;
  leaf u(pw, d);
  always #5 clk = ~clk;
  always_ff @(posedge clk) q <= d;
  task show(string s);
    $display("T| %s v=%h q=%h w=%h r=%h pw=%h", s, v, q, w, r, pw);
  endtask
  task cf(string x, int val);
    vf({"top.v", x}, val); vf({"top.q", x}, val); vf({"top.w", x}, val); vf({"top.pw", x}, val);
  endtask
  task cr(string x);
    vr({"top.v", x}); vr({"top.q", x}); vr({"top.w", x}); vr({"top.pw", x});
  endtask
  task sv_release;
    release v; release q; release w; release u.o; release pw;
  endtask
  initial begin
    // A bit from C beside a part force of another bit.
    #6 force v[0] = 1; force q[0] = 1; force w[0] = 1; force u.o[0] = 1;
    cf("[3]", 1);
    v = 8'h20; d = 8'h20;
    #10 show("bit beside part");
    cr("[3]");
    #1 show("bit released");
    v = 8'h30; d = 8'h30;
    #10 show("stores 30");
    sv_release; v = 8'h00; d = 8'h00;
    // A range from C over part of a part force.
    #10 force v[5:2] = 4'h5; force q[5:2] = 4'h5; force w[5:2] = 4'h5; force pw[5:2] = 4'h5;
    cf(".c", 2'b10);
    v = 8'hc0; d = 8'hc0;
    #10 show("range over part");
    cr(".c");
    v = 8'hfc; d = 8'hfc;
    #10 show("range released");
    sv_release; v = 8'h00; d = 8'h00;
    // A range from C over a whole force from SV, from C and by
    // uvm_hdl_force; the release of the range leaves the rest forced.
    #10 force v = 8'h55; force q = 8'h55; force w = 8'h55; force pw = 8'h55;
    cf(".b", 2'b10);
    v = 8'h00; d = 8'h00;
    #10 show("range over sv whole");
    cr(".b");
    v = 8'hff; d = 8'hff;
    #10 show("range released");
    sv_release; v = 8'h00; d = 8'h00;
    #10 cf("", 8'h55);
    cr(".b");
    v = 8'hff; d = 8'hff;
    #10 show("vpi whole, range released");
    cr(""); v = 8'h00; d = 8'h00;
    #10 ok = uvm_hdl_force("top.v", 8'h55); ok = uvm_hdl_force("top.q", 8'h55);
    ok = uvm_hdl_force("top.w", 8'h55); ok = uvm_hdl_force("top.pw", 8'h55);
    cr(".b");
    v = 8'hff; d = 8'hff;
    #10 show("uvm whole, range released");
    cr(""); v = 8'h00; d = 8'h00;
    // The other name of the port-joined net forced whole, then in part.
    #10 force u.o = 8'h0f; vf("top.pw.b", 2'b11); d = 8'h80;
    #10 show("pw.b over u.o whole");
    vr("top.pw.b"); d = 8'h20;
    #10 show("released, d=20");
    release u.o; d = 8'h00;
    #10 force u.o[1:0] = 2'b11; vf("top.pw[1]", 0); d = 8'h46;
    #10 show("pw[1] over u.o[1:0]");
    vr("top.pw[1]"); d = 8'h02;
    #10 show("released, d=02");
    release u.o; d = 8'h00;
    // Elements of unpacked arrays, ascending from 1 and descending.
    mem[2] = 8'h10; dm[1] = 8'h10;
    force mem[2][0] = 1; force dm[1][7:6] = 2'b11;
    vf("top.mem[2][3]", 1); vf("top.dm[1][4]", 1);
    mem[2] = 8'h20; dm[1] = 8'h01;
    #1 $display("T| elements mem2=%h dm1=%h", mem[2], dm[1]);
    vr("top.mem[2][3]"); vr("top.dm[1][4]");
    mem[2] = 8'h30; dm[1] = 8'h02;
    #1 $display("T| element bits released mem2=%h dm1=%h", mem[2], dm[1]);
    release mem[2]; release dm[1]; mem[2] = 8'h40; dm[1] = 8'h03;
    #1 $display("T| elements released mem2=%h dm1=%h", mem[2], dm[1]);
    $finish;
  end
endmodule
"#;

const HIER: &str = r#"
`timescale 1ns/1ns
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module mid(output wire [7:0] m, input wire [7:0] d);
  leaf l(m, d);
endmodule
module holder;
  logic [7:0] r = 8'h10;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  logic [7:0] d = 8'h10;
  wire [7:0] pw, x;
  logic [7:0] mm [0:1][0:2];
  leaf u(pw, d);
  mid m(x, d);
  holder h();
  task show(string s);
    $display("T| %s pw=%h x=%h h.r=%h mm12=%h", s, pw, x, h.r, mm[1][2]);
  endtask
  initial begin
    mm[1][2] = 8'h10;
    // A bit from C under a name inside an instance, beside a part force of
    // another bit; an element of a two-dimensional unpacked array.
    #1 force pw[0] = 1; force x[0] = 1; force h.r[0] = 1; force mm[1][2][0] = 1;
    vf("top.u.o[3]", 1); vf("top.m.l.o[3]", 1); vf("top.h.r[3]", 1); vf("top.mm[1][2][3]", 1);
    d = 8'h20; h.r = 8'h20; mm[1][2] = 8'h20;
    #1 show("bit beside part");
    vr("top.u.o[3]"); vr("top.m.l.o[3]"); vr("top.h.r[3]"); vr("top.mm[1][2][3]");
    #1 show("bit released");
    d = 8'h30; h.r = 8'h30; mm[1][2] = 8'h30;
    #1 show("30");
    release pw; release x; release h.r; release mm[1][2];
    d = 8'h40; h.r = 8'h40; mm[1][2] = 8'h40;
    #1 show("all released");
    $finish;
  end
endmodule
"#;

const REL_READ: &str = r#"
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module mid(output wire [7:0] m, input wire [7:0] d);
  leaf l(m, d);
endmodule
module nd(output wire [7:0] o);
endmodule
module top;
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  import "DPI-C" context function int uvm_hdl_release_and_read(string path, inout logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_read(string path, output logic [1023:0] value);
  logic [7:0] d = 8'h10;
  wire [7:0] w, x, y = w, un;
  logic [1023:0] r, q;
  int ok, n = 0;
  leaf u(w, d);
  mid m(x, d);
  nd nx(un);
  always @(w) n++;
  initial begin
    #1 force u.o = 8'hff;
    #1 ok = uvm_hdl_force("top.w", 8'h88);
    #1 n = 0; r = 0; ok = uvm_hdl_release_and_read("top.w", r);
    $display("T| release_and_read w r=%h w=%h", r[7:0], w);
    #1 $display("T| later w=%h y=%h n=%0d", w, y, n);
    force u.o[0] = 1;
    #1 ok = uvm_hdl_force("top.w", 8'h88);
    #1 n = 0; ok = uvm_hdl_release("top.w"); ok = uvm_hdl_read("top.w", q);
    $display("T| part, release then read r=%h", q[7:0]);
    #1 $display("T| later w=%h y=%h n=%0d", w, y, n);
    force w = 8'hee;
    #1 ok = uvm_hdl_force("top.u.o", 8'h77);
    #1 r = 0; ok = uvm_hdl_release_and_read("top.u.o", r); ok = uvm_hdl_read("top.w", q);
    $display("T| other order r=%h w=%h", r[7:0], q[7:0]);
    #1 $display("T| later w=%h y=%h", w, y);
    force m.l.o = 8'hf1;
    #1 ok = uvm_hdl_force("top.x", 8'h66);
    #1 r = 0; ok = uvm_hdl_release_and_read("top.x", r);
    $display("T| two levels r=%h", r[7:0]);
    #1 $display("T| later x=%h m=%h", x, m.l.o);
    // Nothing drives the net: its release leaves it z (§6.6.1).
    force nx.o = 8'h33;
    #1 ok = uvm_hdl_force("top.un", 8'h44);
    #1 r = 0; ok = uvm_hdl_release_and_read("top.un", r);
    $display("T| undriven r=%h", r[7:0]);
    #1 $display("T| later un=%h o=%h", un, nx.o);
    $finish;
  end
endmodule
"#;

const SAVED: &str = r#"
`timescale 1ns/1ns
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function int uvm_hdl_force(string path, logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_release(string path);
  logic clk = 0;
  logic [7:0] v = 0, d = 0, q, c, a = 8'h11, pv = 0;
  wire [7:0] w = d;
  int ok;
  always #5 clk = ~clk;
  always_ff @(posedge clk) q <= d;
  always_comb c = d;
  initial begin
    #1 force v[0] = 1; vf("top.v", 8'h55);
    vf("top.w", 8'h66); force w[1] = 0;
    force q[0] = 1; ok = uvm_hdl_force("top.q", 8'h77);
    ok = uvm_hdl_force("top.c", 8'h33); force c[7] = 1;
    assign pv = a; vf("top.pv", 8'h99);
    #9 v = 8'hf0; d = 8'hf0; a = 8'h22;
    #10 $display("T| t20 v=%h w=%h q=%h c=%h pv=%h", v, w, q, c, pv);
    vr("top.v"); release w[1]; release c[7]; vr("top.pv");
    #10 $display("T| t30 v=%h w=%h q=%h c=%h pv=%h", v, w, q, c, pv);
    v = 8'h0e; d = 8'h0e; a = 8'h44;
    #10 $display("T| t40 v=%h w=%h q=%h c=%h pv=%h", v, w, q, c, pv);
    vr("top.w"); ok = uvm_hdl_release("top.q"); ok = uvm_hdl_release("top.c"); d = 8'h13;
    #10 $display("T| t50 v=%h w=%h q=%h c=%h pv=%h", v, w, q, c, pv);
    $finish;
  end
endmodule
"#;

const SLICES_SAVED: &str = r#"
`timescale 1ns/1ns
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  logic clk = 0;
  logic [7:0] d = 8'h10;
  typedef struct packed { logic [1:0] a, b, c, e; } s_t;
  s_t v = 8'h10, q;
  wire s_t w = d;
  wire s_t pw;
  leaf u(pw, d);
  always #5 clk = ~clk;
  always_ff @(posedge clk) q <= d;
  initial begin
    #1 force v[0] = 1; vf("top.v[3]", 1);
    force q = 8'h55; vf("top.q.b", 2'b10);
    vf("top.w", 8'h55); force w.e = 2'b10;
    force u.o[0] = 1; vf("top.pw.c", 2'b11);
    #9 v = 8'h20; d = 8'h20;
    #10 $display("T| t20 v=%h q=%h w=%h pw=%h", v, q, w, pw);
    vr("top.v[3]"); vr("top.q.b"); release w.e; vr("top.pw.c");
    #10 $display("T| t30 v=%h q=%h w=%h pw=%h", v, q, w, pw);
    v = 8'hf0; d = 8'hf0;
    #10 $display("T| t40 v=%h q=%h w=%h pw=%h", v, q, w, pw);
    release v; release q; vr("top.w"); release u.o; v = 8'h13; d = 8'h13;
    #10 $display("T| t50 v=%h q=%h w=%h pw=%h", v, q, w, pw);
    $finish;
  end
endmodule
"#;

/// Releases, by `uvm_hdl_release_and_read` and from C, of a name of a
/// port-joined net when only another name of it holds the force: an output
/// port's net, through one and two levels of ports, and the force on the
/// outer name with the release of the inner one.
const REL_PEER: &str = r#"
module cn(input logic [7:0] d, output wire [7:0] o);
  assign o = d;
endmodule
module cw(input logic [7:0] d, output wire [7:0] o);
  cn u(d, o);
endmodule
module top;
  import "DPI-C" context function int uvm_hdl_release_and_read(string path, inout logic [1023:0] value);
  import "DPI-C" context function int uvm_hdl_read(string path, output logic [1023:0] value);
  import "DPI-C" context function int vrr(input string n);
  logic [7:0] d = 8'h11;
  wire [7:0] x, p;
  logic [1023:0] r, q1, q2;
  int ok, c, nx = 0, np = 0;
  cn v(d, x);
  cw m(d, p);
  always @(x) nx++;
  always @(p) np++;
  initial begin
    #1 force v.o = 8'hff;
    #1 nx = 0; r = 0; ok = uvm_hdl_release_and_read("top.x", r); ok = uvm_hdl_read("top.v.o", q1);
    $display("T| uvm x r=%h v.o=%h x=%h", r[7:0], q1[7:0], x);
    #1 $display("T| later x=%h nx=%0d", x, nx);
    force m.u.o = 8'hff;
    #1 np = 0; r = 0; ok = uvm_hdl_release_and_read("top.p", r);
    ok = uvm_hdl_read("top.m.o", q1); ok = uvm_hdl_read("top.m.u.o", q2);
    $display("T| uvm p r=%h m.o=%h m.u.o=%h p=%h", r[7:0], q1[7:0], q2[7:0], p);
    #1 $display("T| later p=%h np=%0d", p, np);
    force p = 8'hee;
    #1 np = 0; r = 0; ok = uvm_hdl_release_and_read("top.m.u.o", r);
    ok = uvm_hdl_read("top.p", q1); ok = uvm_hdl_read("top.m.o", q2);
    $display("T| uvm up r=%h p=%h m.o=%h", r[7:0], q1[7:0], q2[7:0]);
    #1 $display("T| later p=%h np=%0d", p, np);
    force v.o = 8'hff;
    #1 nx = 0; c = vrr("top.x");
    $display("T| vpi x c=%h x=%h v.o=%h", c[7:0], x, v.o);
    #1 $display("T| later x=%h nx=%0d", x, nx);
    force m.u.o = 8'hff;
    #1 np = 0; c = vrr("top.p");
    $display("T| vpi p c=%h p=%h m.o=%h m.u.o=%h", c[7:0], p, m.o, m.u.o);
    #1 $display("T| later p=%h np=%0d", p, np);
    $finish;
  end
endmodule
"#;

fn scratch(tag: &str) -> PathBuf {
    let made = Command::new("mktemp")
        .arg("-d")
        .arg(std::env::temp_dir().join(format!("xezim-whole-force-{tag}.XXXXXX")))
        .output()
        .expect("failed to launch mktemp");
    assert!(made.status.success(), "{made:?}");
    PathBuf::from(String::from_utf8(made.stdout).unwrap().trim_end())
}

/// A scratch directory holding `top.sv` and the C library built as
/// `force.so`.
fn setup(tag: &str, sv: &str) -> PathBuf {
    let dir = scratch(tag);
    std::fs::write(dir.join("force.c"), C).unwrap();
    std::fs::write(dir.join("top.sv"), sv).unwrap();
    let mut cc = Command::new(std::env::var_os("CC").unwrap_or_else(|| "clang".into()));
    cc.args(["-shared", "-fPIC"]);
    if cfg!(target_os = "macos") {
        cc.arg("-Wl,-undefined,dynamic_lookup");
    }
    let built = cc
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("include"))
        .args(["force.c", "-o", "force.so"])
        .current_dir(&dir)
        .output()
        .expect("failed to launch C compiler");
    assert!(built.status.success(), "{built:?}");
    dir
}

fn xezim(dir: &Path, extra: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--no-cache", "--dpi-lib", "./force.so", "-s", "top"])
        .args(extra)
        .arg("top.sv")
        .current_dir(dir)
        .output()
        .expect("failed to run xezim");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("VPI FAIL:"), "{text}");
    text
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("T| ")).collect()
}

fn check(tag: &str, sv: &str, expected: &[&str]) {
    let dir = setup(tag, sv);
    let text = xezim(&dir, &[]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(lines(&text), expected, "{text}");
}

/// §10.6.2, §38.34: a force from C (`vpi_put_value` with `vpiForceFlag`, then
/// `uvm_hdl_force`) of a variable, a flop's output, an `always_comb` output
/// and a net replaces the force of bit 0 on each: writes and drivers leave
/// all eight bits alone. Its release lifts bit 0 too, so the next writes and
/// drivers reach every bit.
#[test]
fn a_force_from_c_replaces_a_part_force_whole() {
    let expected = [
        "T| vpi over part v=55 q=55 c=55 w=55 r=55",
        "T| vpi released v=55 q=55 c=f0 w=f0 r=f0",
        "T| written 0e v=0e q=0e c=0e w=0e r=0e",
        "T| uvm over part v=66 q=66 c=66 w=66 r=66",
        "T| uvm released v=0c q=0c c=0c w=0c r=0c",
    ];
    check("part-then-c", PART_THEN_C, &expected);
}

/// §10.6.2: a force of bit 0 on top of a force from C leaves the other bits
/// forced, on a variable, a flop's output, an `always_comb` output and a net.
/// The release of bit 0 gives that bit back to the writes and drivers while
/// the other seven stay forced, and the release from C lifts the rest.
#[test]
fn a_part_force_keeps_the_rest_of_a_force_from_c() {
    let expected = [
        "T| part over vpi v=67 q=67 c=67 w=67 r=67",
        "T| part released v=66 q=66 c=66 w=66 r=66",
        "T| vpi released v=13 q=13 c=13 w=13 r=13",
        "T| part over uvm v=67 q=67 c=67 w=67 r=67",
        "T| part released v=66 q=66 c=66 w=66 r=66",
        "T| uvm released v=14 q=14 c=14 w=14 r=14",
    ];
    check("c-then-part", C_THEN_PART, &expected);
}

/// §10.6.2, §38.36.1: a force from C that replaces a part force with the
/// value the signal already has is one change, and no change of value:
/// `@(posedge v[0])` and `@(v)` do not wake, only cbForce runs, and the
/// signal stays forced against later writes and drivers.
#[test]
fn a_force_from_c_over_a_part_force_of_the_same_value_changes_nothing() {
    let expected = [
        "T| part v=11 1 1 w=11 1 2 cb=0/0",
        "T| vpi, same value v=11 1 1 w=11 1 2 cb=2/0",
        "T| written v=11 1 1 w=11 1 2 cb=2/0",
        "T| part again v=11 1 1 w=11 1 2 cb=2/0",
        "T| vpi again v=11 1 1 w=11 1 2 cb=4/0",
        "T| vpi released v=11 1 1 w=20 1 3 cb=4/2",
        "T| written v=30 1 2 w=20 1 3 cb=4/2",
    ];
    check("same", SAME, &expected);
}

/// §10.6.2: the same holds for a packed struct forced from C beside a force
/// of one member, and for an array element beside a force of one of its
/// bits. A force from C also replaces a `force e = a;` whose expression
/// would otherwise keep driving `e`.
#[test]
fn forces_from_c_beside_forces_of_members_elements_and_expressions() {
    let expected = [
        "T| member, vpi ps=55",
        "T| released ps=0e",
        "T| vpi, member ps=60",
        "T| member released ps=69",
        "T| released ps=13",
        "T| element part, vpi arr=55 01",
        "T| released arr=0e",
        "T| vpi, element part arr=67",
        "T| part released arr=66",
        "T| released arr=13",
        "T| vpi over force e = a: e=55",
        "T| released e=55",
        "T| written e=09",
    ];
    check("members", MEMBERS, &expected);
}

/// §10.6.2, §23.3.3.7: an output port joins `w` and `u.o`, and an input
/// port `w` and `r.i`, into one net. A force from C (`vpi_put_value`, then
/// `uvm_hdl_force`) through one name replaces a part force made through
/// another: the net holds the forced value while its driver changes, its
/// release gives the whole net back to the driver, and a replacement with
/// the same value wakes nothing. A part force after a force from C on
/// another name leaves the other bits forced, and its release gives its
/// bit back to the driver.
#[test]
fn a_force_from_c_replaces_forces_under_both_names_of_a_port_net() {
    let expected = [
        "T| vpi_put_value w=10 r.i=10 y=10 pe=0 ch=1",
        "T| u.o[0] w=21 r.i=21 y=21 pe=1 ch=2",
        "T| C on w w=55 r.i=55 y=55 pe=1 ch=3",
        "T| d=30 w=55 r.i=55 y=55 pe=1 ch=3",
        "T| C released w=30 r.i=30 y=30 pe=1 ch=4",
        "T| d=40 w=40 r.i=40 y=40 pe=1 ch=5",
        "T| w[0] w=51 r.i=51 y=51 pe=2 ch=6",
        "T| C on u.o w=66 r.i=66 y=66 pe=2 ch=7",
        "T| d=60 w=66 r.i=66 y=66 pe=2 ch=7",
        "T| C released w=60 r.i=60 y=60 pe=2 ch=8",
        "T| d=70 w=70 r.i=70 y=70 pe=2 ch=9",
        "T| r.i[0] w=81 r.i=81 y=81 pe=3 ch=10",
        "T| C on w w=77 r.i=77 y=77 pe=3 ch=11",
        "T| d=90 w=77 r.i=77 y=77 pe=3 ch=11",
        "T| C released w=90 r.i=90 y=90 pe=3 ch=12",
        "T| d=a0 w=a0 r.i=a0 y=a0 pe=3 ch=13",
        "T| w[0] w=b1 r.i=b1 y=b1 pe=4 ch=14",
        "T| C on r.i w=88 r.i=88 y=88 pe=4 ch=15",
        "T| d=c0 w=88 r.i=88 y=88 pe=4 ch=15",
        "T| C released w=c0 r.i=c0 y=c0 pe=4 ch=16",
        "T| d=d0 w=d0 r.i=d0 y=d0 pe=4 ch=17",
        "T| C on r.i, w[0] w=67 r.i=67 y=67 pe=5 ch=18",
        "T| d=80 w=67 r.i=67 y=67 pe=5 ch=18",
        "T| w[0] released w=66 r.i=66 y=66 pe=5 ch=19",
        "T| d=91 w=67 r.i=67 y=67 pe=6 ch=20",
        "T| C released w=91 r.i=91 y=91 pe=6 ch=21",
        "T| d=a0 w=a0 r.i=a0 y=a0 pe=6 ch=22",
        "T| C on u.o, w[0] w=67 r.i=67 y=67 pe=7 ch=23",
        "T| d=50 w=67 r.i=67 y=67 pe=7 ch=23",
        "T| w[0] released w=66 r.i=66 y=66 pe=7 ch=24",
        "T| d=60 w=66 r.i=66 y=66 pe=7 ch=24",
        "T| C released w=60 r.i=60 y=60 pe=7 ch=25",
        "T| d=70 w=70 r.i=70 y=70 pe=7 ch=26",
        "T| u.o[0] w=21 r.i=21 y=21 pe=8 ch=27",
        "T| C on w, same value w=21 r.i=21 y=21 pe=8 ch=27",
        "T| d=30 w=21 r.i=21 y=21 pe=8 ch=27",
        "T| C released w=30 r.i=30 y=30 pe=8 ch=28",
        "T| d=40 w=40 r.i=40 y=40 pe=8 ch=29",
        "T| uvm_hdl_force w=10 r.i=10 y=10 pe=8 ch=30",
        "T| u.o[0] w=21 r.i=21 y=21 pe=9 ch=31",
        "T| C on w w=55 r.i=55 y=55 pe=9 ch=32",
        "T| d=30 w=55 r.i=55 y=55 pe=9 ch=32",
        "T| C released w=30 r.i=30 y=30 pe=9 ch=33",
        "T| d=40 w=40 r.i=40 y=40 pe=9 ch=34",
        "T| w[0] w=51 r.i=51 y=51 pe=10 ch=35",
        "T| C on u.o w=66 r.i=66 y=66 pe=10 ch=36",
        "T| d=60 w=66 r.i=66 y=66 pe=10 ch=36",
        "T| C released w=60 r.i=60 y=60 pe=10 ch=37",
        "T| d=70 w=70 r.i=70 y=70 pe=10 ch=38",
        "T| r.i[0] w=81 r.i=81 y=81 pe=11 ch=39",
        "T| C on w w=77 r.i=77 y=77 pe=11 ch=40",
        "T| d=90 w=77 r.i=77 y=77 pe=11 ch=40",
        "T| C released w=90 r.i=90 y=90 pe=11 ch=41",
        "T| d=a0 w=a0 r.i=a0 y=a0 pe=11 ch=42",
        "T| w[0] w=b1 r.i=b1 y=b1 pe=12 ch=43",
        "T| C on r.i w=88 r.i=88 y=88 pe=12 ch=44",
        "T| d=c0 w=88 r.i=88 y=88 pe=12 ch=44",
        "T| C released w=c0 r.i=c0 y=c0 pe=12 ch=45",
        "T| d=d0 w=d0 r.i=d0 y=d0 pe=12 ch=46",
        "T| C on r.i, w[0] w=67 r.i=67 y=67 pe=13 ch=47",
        "T| d=80 w=67 r.i=67 y=67 pe=13 ch=47",
        "T| w[0] released w=66 r.i=66 y=66 pe=13 ch=48",
        "T| d=91 w=67 r.i=67 y=67 pe=14 ch=49",
        "T| C released w=91 r.i=91 y=91 pe=14 ch=50",
        "T| d=a0 w=a0 r.i=a0 y=a0 pe=14 ch=51",
        "T| C on u.o, w[0] w=67 r.i=67 y=67 pe=15 ch=52",
        "T| d=50 w=67 r.i=67 y=67 pe=15 ch=52",
        "T| w[0] released w=66 r.i=66 y=66 pe=15 ch=53",
        "T| d=60 w=66 r.i=66 y=66 pe=15 ch=53",
        "T| C released w=60 r.i=60 y=60 pe=15 ch=54",
        "T| d=70 w=70 r.i=70 y=70 pe=15 ch=55",
        "T| u.o[0] w=21 r.i=21 y=21 pe=16 ch=56",
        "T| C on w, same value w=21 r.i=21 y=21 pe=16 ch=56",
        "T| d=30 w=21 r.i=21 y=21 pe=16 ch=56",
        "T| C released w=30 r.i=30 y=30 pe=16 ch=57",
        "T| d=40 w=40 r.i=40 y=40 pe=16 ch=58",
    ];
    check("ports", PORTS, &expected);
}

/// §10.6.1, §10.6.2: a force from C overrides a procedural `assign` below
/// it, and once released the `assign` drives the variable again until
/// `deassign`.
#[test]
fn a_procedural_assign_drives_again_after_a_release_from_c() {
    let expected = [
        "T| vpi over assign v=55",
        "T| vpi released v=22",
        "T| assign drives v=33",
        "T| uvm over assign v=66",
        "T| uvm released v=44",
        "T| assign drives v=55",
        "T| deassigned v=55",
    ];
    check("assign", ASSIGN, &expected);
}

/// §10.6.2, §7.2: each member of an unpacked struct forced whole stays
/// forced beside a later force of one of its bits, and the release of that
/// bit lifts it alone.
#[test]
fn a_part_force_keeps_the_rest_of_a_forced_unpacked_struct() {
    let expected = [
        "T| part over whole a=4 b=6",
        "T| part released a=5 b=6",
        "T| released a=3 b=4",
    ];
    check("ustruct", USTRUCT, &expected);
}

/// §10.6.2, §38.34: the readers of a net forced from C, through a continuous
/// assignment, a module's port and an `always_comb`, see the forced value
/// and keep it while the driver changes, as they see a deposit, for a force
/// by `vpi_put_value` under either name of the net, over a `force`
/// statement, and by `uvm_hdl_force`. The release gives them the driven
/// value back.
#[test]
fn a_force_from_c_reaches_the_readers_of_a_net() {
    let expected = [
        "T| vpi on w w=55 z=55 y=55 cz=55",
        "T| driver changed w=55 z=55 y=55 cz=55",
        "T| released w=20 z=20 y=20 cz=20",
        "T| vpi on u.i w=66 z=66 y=66 cz=66",
        "T| released w=20 z=20 y=20 cz=20",
        "T| vpi over force w=77 z=77 y=77 cz=77",
        "T| released w=20 z=20 y=20 cz=20",
        "T| uvm on w w=88 z=88 y=88 cz=88",
        "T| driver changed w=88 z=88 y=88 cz=88",
        "T| released w=30 z=30 y=30 cz=30",
        "T| uvm on u.i w=99 z=99 y=99 cz=99",
        "T| released w=30 z=30 y=30 cz=30",
    ];
    check("readers", READERS, &expected);
}

/// §10.6.2, §38.34: a force from C through a handle to a bit (`x[3]`) or
/// a range (`x.b`, a packed struct member) holds those bits only, on a
/// variable, a flop's output, a net and a port-joined net: beside a part
/// force of other bits, over part of a part force, and over a whole force
/// from SV, from C or by `uvm_hdl_force`, whose other bits stay forced when
/// the range is released. On a port-joined net it replaces a force of
/// those bits under the other name and leaves the rest of that force. An
/// element of an unpacked array, ascending from 1 or descending, takes it
/// the same way.
#[test]
fn a_force_from_c_of_a_select_holds_those_bits_only() {
    let expected = [
        "T| bit beside part v=29 q=29 w=29 r=29 pw=29",
        "T| bit released v=29 q=29 w=21 r=21 pw=21",
        "T| stores 30 v=31 q=31 w=31 r=31 pw=31",
        "T| range over part v=d8 q=d8 w=d8 r=d8 pw=d8",
        "T| range released v=dc q=dc w=dc r=dc pw=dc",
        "T| range over sv whole v=65 q=65 w=65 r=65 pw=65",
        "T| range released v=75 q=75 w=75 r=75 pw=75",
        "T| vpi whole, range released v=75 q=75 w=75 r=75 pw=75",
        "T| uvm whole, range released v=75 q=75 w=75 r=75 pw=75",
        "T| pw.b over u.o whole v=00 q=80 w=80 r=80 pw=3f",
        "T| released, d=20 v=00 q=20 w=20 r=20 pw=2f",
        "T| pw[1] over u.o[1:0] v=00 q=46 w=46 r=46 pw=45",
        "T| released, d=02 v=00 q=02 w=02 r=02 pw=03",
        "T| elements mem2=29 dm1=d1",
        "T| element bits released mem2=31 dm1=c2",
        "T| elements released mem2=40 dm1=03",
    ];
    check("slices", SLICES, &expected);
}

/// §10.6.2, §38.34: a force from C of a bit holds that bit only under a
/// name inside an instance, of a net through one and two levels of output
/// ports and of a variable, and in an element of a two-dimensional unpacked
/// array, beside a `force` of another bit.
#[test]
fn a_force_from_c_of_a_select_reaches_names_in_instances_and_arrays() {
    let expected = [
        "T| bit beside part pw=29 x=29 h.r=29 mm12=29",
        "T| bit released pw=21 x=21 h.r=29 mm12=29",
        "T| 30 pw=31 x=31 h.r=31 mm12=31",
        "T| all released pw=40 x=40 h.r=40 mm12=40",
    ];
    check("hier", HIER, &expected);
}

/// §10.6.2, §23.3.3.7: `uvm_hdl_release_and_read` and `uvm_hdl_read` after
/// `uvm_hdl_release` give the driven value at once when the older force was
/// made under another name of the port-joined net, whole or in part, in
/// either order, and through two levels of output ports; `z` when nothing
/// drives the net (§6.6.1).
#[test]
fn a_release_by_uvm_gives_the_driven_value_at_once() {
    let expected = [
        "T| release_and_read w r=10 w=10",
        "T| later w=10 y=10 n=1",
        "T| part, release then read r=10",
        "T| later w=10 y=10 n=1",
        "T| other order r=10 w=10",
        "T| later w=10 y=10",
        "T| two levels r=10",
        "T| later x=10 m=10",
        "T| undriven r=zz",
        "T| later un=zz o=zz",
    ];
    check("rel-read", REL_READ, &expected);
}

/// §10.6.2, §23.3.3.7: the release of a port-joined net under one name,
/// by `uvm_hdl_release_and_read` or from C (§38.34), when another name
/// holds the force, gives every name the driven value at once: the value
/// read back, `uvm_hdl_read` and the design's reads of the other names, in
/// either direction and through two levels of ports. Each release is one
/// change of each name.
#[test]
fn a_release_of_one_name_of_a_port_net_gives_every_name_the_driven_value() {
    let expected = [
        "T| uvm x r=11 v.o=11 x=11",
        "T| later x=11 nx=1",
        "T| uvm p r=11 m.o=11 m.u.o=11 p=11",
        "T| later p=11 np=1",
        "T| uvm up r=11 p=11 m.o=11",
        "T| later p=11 np=1",
        "T| vpi x c=11 x=11 v.o=11",
        "T| later x=11 nx=1",
        "T| vpi p c=11 p=11 m.o=11 m.u.o=11",
        "T| later p=11 np=1",
    ];
    check("rel-peer", REL_PEER, &expected);
}

/// Runs `sv` uninterrupted, then saved at 15 ns and restored, and checks
/// that each run prints `expected`.
fn check_checkpoint(tag: &str, sv: &str, expected: &[&str]) {
    let dir = setup(tag, sv);
    let full = xezim(&dir, &[]);
    assert_eq!(lines(&full), expected, "{full}");
    let ck = dir.join("ck");
    let spec = format!("15ns,{}", ck.display());
    let saved = xezim(&dir, &["--save-at", &spec]);
    assert!(saved.contains("at time 15"), "{saved}");
    assert_eq!(lines(&saved), expected, "{saved}");
    let restored = xezim(&dir, &["--restore", ck.to_str().unwrap()]);
    assert!(restored.contains("restored"), "{restored}");
    assert_eq!(lines(&restored), expected, "{restored}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// §10.6.2: a checkpoint saved while forces from C and part forces are
/// active on a variable, a net, a flop's output and an `always_comb` output,
/// and a force from C holds a procedural `assign` below it, restores them all:
/// the restored run prints what the uninterrupted run prints.
#[test]
fn a_checkpoint_keeps_forces_from_c_beside_part_forces() {
    let expected = [
        "T| t20 v=55 w=64 q=77 c=b3 pv=99",
        "T| t30 v=55 w=64 q=77 c=b3 pv=22",
        "T| t40 v=0e w=66 q=77 c=33 pv=44",
        "T| t50 v=0e w=13 q=13 c=13 pv=44",
    ];
    check_checkpoint("saved", SAVED, &expected);
}

/// §10.6.2: the same for forces from C of a bit and of ranges beside part
/// forces from SV, over a whole force and on a port-joined net.
#[test]
fn a_checkpoint_keeps_forces_from_c_of_selects() {
    let expected = [
        "T| t20 v=29 q=65 w=56 pw=2d",
        "T| t30 v=29 q=65 w=54 pw=21",
        "T| t40 v=f1 q=75 w=54 pw=f1",
        "T| t50 v=13 q=13 w=13 pw=13",
    ];
    check_checkpoint("slices-saved", SLICES_SAVED, &expected);
}
