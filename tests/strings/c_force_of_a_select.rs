//! IEEE 1800-2023 §10.6.2, §38.34: a force from C of a select
//! (`vpi_put_value` with `vpiForceFlag` on a bit or part handle) names the
//! signal, wherever the call comes from; it publishes one value, holds the
//! bits it names beside the drivers and deposits on the other bits, and its
//! release gives the bits back to the drivers.

use std::path::{Path, PathBuf};
use std::process::Command;

const C: &str = r#"
#include "vpi_user.h"
#include <string.h>

static void put(const char *name, const char *bits, int value, int flag) {
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h) {
        vpi_printf("VPI FAIL: missing %s\n", name);
        return;
    }
    s_vpi_value v = { .format = vpiIntVal, .value.integer = value };
    if (bits) {
        v.format = vpiBinStrVal;
        v.value.str = (PLI_BYTE8 *)bits;
    }
    vpi_put_value(h, &v, NULL, flag);
    vpi_free_object(h);
}

void vf(const char *name, int value) { put(name, NULL, value, vpiForceFlag); }

void vfb(const char *name, const char *bits) { put(name, bits, 0, vpiForceFlag); }

void vd(const char *name, const char *bits) { put(name, bits, 0, vpiNoDelay); }

void vr(const char *name) { put(name, NULL, 0, vpiReleaseFlag); }

static char names[8][32];
static int watched;

static PLI_INT32 show(p_cb_data data) {
    vpi_printf("T| cb %s = %s\n", (char *)data->user_data, data->value->value.str);
    return 0;
}

/* Prints each value change of `name`. */
void vcp(const char *name) {
    static s_vpi_time t = { .type = vpiSuppressTime };
    static s_vpi_value v = { .format = vpiBinStrVal };
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h || watched == 8) {
        vpi_printf("VPI FAIL: missing %s\n", name);
        return;
    }
    strncpy(names[watched], name, 31);
    s_cb_data cb = { .reason = cbValueChange, .cb_rtn = show, .obj = h, .time = &t, .value = &v,
                     .user_data = names[watched++] };
    vpi_register_cb(&cb);
}
"#;

/// A VPI library that forces bits of `top.w` and `top.v` at
/// `cbStartOfSimulation`.
const START: &str = r#"
#include "vpi_user.h"

/* Forces bit 3 of top.w and top.v before time 0. */
static PLI_INT32 start(p_cb_data data) {
    (void)data;
    s_vpi_value v = { .format = vpiIntVal, .value.integer = 1 };
    vpi_put_value(vpi_handle_by_name("top.w[3]", NULL), &v, NULL, vpiForceFlag);
    vpi_put_value(vpi_handle_by_name("top.v[3]", NULL), &v, NULL, vpiForceFlag);
    return 0;
}

static void reg(void) {
    s_cb_data cb = { .reason = cbStartOfSimulation, .cb_rtn = start };
    vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = { reg, 0 };
"#;

/// A force from C of `top.v[3]` and `top.z[3]` made by a task with its own
/// `v`, a task whose formal is `v`, an automatic function with its own `z`
/// and a task of a module with its own `v`, beside a `force` of `v[0]`.
const SCOPE: &str = r#"
module caller;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  logic [7:0] v = 8'hee;
  task f(string n, int x);
    vf(n, x);
  endtask
  task r(string n);
    vr(n);
  endtask
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  logic [7:0] v = 0, z = 0, lk, lk2;
  int got;
  caller k();
  task lf();
    logic [7:0] v;
    v = 8'haa;
    vf("top.v[3]", 1);
    lk = v;
    vr("top.v[3]");
    lk2 = v;
  endtask
  task fm(logic [7:0] v);
    vf("top.v[2]", 1);
    lk = v;
    vr("top.v[2]");
    lk2 = v;
  endtask
  function automatic int au();
    logic [7:0] z = 8'h11;
    vf("top.z[3]", 1);
    return z;
  endfunction
  initial begin
    force v[0] = 1;
    v = 8'h10;
    #1 lf();
    $display("T| local %h %h, top.v %h", lk, lk2, v);
    v = 8'h20;
    #1 $display("T| store 20, top.v %h", v);
    fm(8'hc0);
    $display("T| formal %h %h, top.v %h", lk, lk2, v);
    got = au();
    $display("T| automatic %h, top.z %h", got, z);
    vr("top.z[3]");
    k.f("top.v[4]", 1);
    $display("T| from a module with its own v: top.v %h k.v %h", v, k.v);
    v = 8'h40;
    #1 $display("T| store 40, top.v %h", v);
    k.r("top.v[4]");
    v = 8'h40;
    #1 $display("T| released, store 40, top.v %h k.v %h", v, k.v);
    $finish;
  end
endmodule
"#;

/// Forces of `w[5]` and `x[5]` made while `always_comb` blocks settle, from
/// C and by `force`.
const SETTLE: &str = r#"
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vr(input string n);
  logic [7:0] d = 8'h08;
  wire [7:0] w = d, x = d;
  logic t = 0, s = 0;
  int ew = 0, ex = 0;
  always @(posedge w[3]) ew++;
  always @(posedge x[3]) ex++;
  // Forces made while the processes settle: from C and by `force`.
  always_comb if (t) vf("top.w[5]", 1);
  always_comb if (s) force x[5] = 1;
  initial begin
    #1 $display("T| start w=%b x=%b ew=%0d ex=%0d", w, x, ew, ex);
    t = 1; s = 1;
    #1 $display("T| forced in a settle w=%b x=%b ew=%0d ex=%0d", w, x, ew, ex);
    t = 0; s = 0; vr("top.w[5]"); release x[5];
    #1 $display("T| released w=%b x=%b ew=%0d ex=%0d", w, x, ew, ex);
    $finish;
  end
endmodule
"#;

/// Value-change callbacks on a net and a variable whose bits C forces, and
/// forces from C of bits of 2-state variables.
const CHANGE: &str = r#"
module top;
  import "DPI-C" context function void vfb(input string n, input string b);
  import "DPI-C" context function void vr(input string n);
  import "DPI-C" context function void vcp(input string n);
  logic [7:0] d = 8'h00, v = 0;
  wire [7:0] w = d;
  bit [7:0] b2 = 0;
  int ii = 0;
  task st(string s);
    #1 $display("T| %s w=%b v=%b b2=%b ii=%h", s, w, v, b2, ii);
  endtask
  initial begin
    #1 vcp("top.w"); vcp("top.v");
    st("start");
    vfb("top.w[3]", "1"); st("w3=1");
    vfb("top.w[3]", "1"); st("w3=1 again");
    vfb("top.w[3]", "x"); st("w3=x");
    vfb("top.w[3]", "0"); st("w3=0");
    vr("top.w[3]"); st("released");
    vfb("top.v[3]", "1"); st("v3=1");
    vfb("top.v[2]", "1"); st("v2=1");
    vfb("top.v[3]", "1"); st("v3=1 again");
    vr("top.v[3]"); vr("top.v[2]"); st("released v");
    // A 2-state variable holds no x or z.
    vfb("top.b2[3]", "x"); vfb("top.ii[4]", "z"); b2 = 8'h30; ii = 32'h30; st("2-state");
    $finish;
  end
endmodule
"#;

/// Deposits from C on driven nets, on a net nothing drives and on a net a
/// tri-state drives, then forces and releases from C of their bits.
const DEPOSIT: &str = r#"
module nul(inout wire [7:0] p);
endmodule
module drv(inout wire [7:0] p, input logic en, input logic [7:0] x);
  assign p = en ? x : 8'bz;
endmodule
module leaf(output wire [7:0] o, input wire [7:0] d);
  assign o = d;
endmodule
module top;
  import "DPI-C" context function void vf(input string n, input int v);
  import "DPI-C" context function void vd(input string n, input string b);
  import "DPI-C" context function void vr(input string n);
  logic [7:0] d = 8'h10;
  logic en = 0;
  wire [7:0] w = d, pw, un, pp;
  leaf u(pw, d);
  nul n1(un);
  drv n2(pp, en, d);
  task st(string s);
    #1 $display("T| %s w=%b pw=%b un=%b pp=%b", s, w, pw, un, pp);
  endtask
  initial begin
    // A deposit on a bit of a driven net, under one name and two: its
    // release from C gives the bit back to the driver.
    vd("top.w[0]", "1"); vd("top.pw[0]", "1"); vd("top.u.o[1]", "1");
    st("deposits");
    vr("top.w[0]"); vr("top.pw[0]"); vr("top.u.o[1]");
    st("released");
    // Deposits on nets nothing or a tri-state drives.
    vd("top.n1.p", "10101010"); vd("top.n2.p", "10101010");
    st("deposit ports");
    vr("top.n1.p[7]"); vr("top.n2.p[7]");
    st("release bit 7");
    vr("top.n1.p"); vr("top.n2.p");
    vd("top.un", "11001100"); vd("top.pp", "11001100");
    st("deposit");
    vf("top.un[0]", 1); vf("top.pp[0]", 1);
    st("force bit 0");
    vr("top.un[0]"); vr("top.pp[0]");
    st("release bit 0");
    $finish;
  end
endmodule
"#;

/// `$past` of a net and a variable whose bit 3 C forced at
/// `cbStartOfSimulation`.
const PAST: &str = r#"
module top;
  logic clk = 0;
  logic [7:0] d = 8'h11;
  wire [7:0] w = d;
  logic [7:0] v = 8'h21;
  logic [7:0] pw, pv;
  always @(posedge clk) begin
    pw <= $past(w);
    pv <= $past(v);
  end
  initial begin
    $display("T| t0 w=%b v=%b", w, v);
    clk = 1;
    #1 $display("T| past w=%b v=%b", pw, pv);
    clk = 0;
    #1 clk = 1;
    #1 $display("T| past w=%b v=%b", pw, pv);
    $finish;
  end
endmodule
"#;

fn scratch(tag: &str) -> PathBuf {
    let made = Command::new("mktemp")
        .arg("-d")
        .arg(std::env::temp_dir().join(format!("xezim-c-force-select-{tag}.XXXXXX")))
        .output()
        .expect("failed to launch mktemp");
    assert!(made.status.success(), "{made:?}");
    PathBuf::from(String::from_utf8(made.stdout).unwrap().trim_end())
}

/// Builds the C source `src` in `dir` as the shared library `lib`.
fn build(dir: &Path, src: &str, lib: &str) {
    let c = format!("{lib}.c");
    std::fs::write(dir.join(&c), src).unwrap();
    let mut cc = Command::new(std::env::var_os("CC").unwrap_or_else(|| "clang".into()));
    cc.args(["-shared", "-fPIC"]);
    if cfg!(target_os = "macos") {
        cc.arg("-Wl,-undefined,dynamic_lookup");
    }
    let built = cc
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("include"))
        .arg(&c)
        .arg("-o")
        .arg(lib)
        .current_dir(dir)
        .output()
        .expect("failed to launch C compiler");
    assert!(built.status.success(), "{built:?}");
}

/// Runs `sv` with the library loaded by `lib_flag`, `XEZIM_DEPOSIT_STICKY`
/// set to `sticky`, and returns its `T| ` lines.
fn run(tag: &str, sv: &str, lib_flag: &str, sticky: &str) -> Vec<String> {
    let dir = scratch(tag);
    let (src, lib) = match lib_flag {
        "--vpi-lib" => (START, "start.so"),
        _ => (C, "force.so"),
    };
    build(&dir, src, lib);
    std::fs::write(dir.join("top.sv"), sv).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args([
            "--no-cache",
            lib_flag,
            &format!("./{lib}"),
            "-s",
            "top",
            "top.sv",
        ])
        .env("XEZIM_DEPOSIT_STICKY", sticky)
        .current_dir(&dir)
        .output()
        .expect("failed to run xezim");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("VPI FAIL:"), "{text}");
    text.lines()
        .filter(|l| l.starts_with("T| "))
        .map(str::to_string)
        .collect()
}

fn check(tag: &str, sv: &str, expected: &[&str]) {
    assert_eq!(run(tag, sv, "--dpi-lib", "0"), expected);
}

/// §23.8, §38.34: the name `top.v[3]` given to C names the bit of `top.v`,
/// not a `v` of the task, function or module that calls C. The force holds
/// that bit only, beside the `force` of `v[0]`, and leaves the caller's
/// variables alone.
#[test]
fn a_force_from_c_of_a_select_names_the_signal_not_the_callers_variable() {
    let expected = [
        "T| local aa aa, top.v 19",
        "T| store 20, top.v 21",
        "T| formal c0 c0, top.v 25",
        "T| automatic 00000011, top.z 08",
        "T| from a module with its own v: top.v 35 k.v ee",
        "T| store 40, top.v 51",
        "T| released, store 40, top.v 41 k.v ee",
    ];
    check("scope", SCOPE, &expected);
}

/// §10.6.2: a force of a bit of a net made while the processes settle, from
/// C or by `force`, holds that bit and leaves the driven value on the other
/// bits; its release adds no edge.
#[test]
fn a_force_of_a_bit_made_while_processes_settle_keeps_the_driven_bits() {
    let expected = [
        "T| start w=00001000 x=00001000 ew=1 ex=1",
        "T| forced in a settle w=00101000 x=00101000 ew=1 ex=1",
        "T| released w=00001000 x=00001000 ew=1 ex=1",
    ];
    check("settle", SETTLE, &expected);
}

/// §38.36.1: a force from C of a bit calls `cbValueChange` once when the
/// value changes and not at all when it does not, with the forced value
/// only. §6.11: a bit of a 2-state variable forced to `x` or `z` holds 0.
#[test]
fn a_force_from_c_of_a_bit_reports_each_change_once() {
    let expected = [
        "T| start w=00000000 v=00000000 b2=00000000 ii=00000000",
        "T| cb top.w = 00001000",
        "T| w3=1 w=00001000 v=00000000 b2=00000000 ii=00000000",
        "T| w3=1 again w=00001000 v=00000000 b2=00000000 ii=00000000",
        "T| cb top.w = 0000x000",
        "T| w3=x w=0000x000 v=00000000 b2=00000000 ii=00000000",
        "T| cb top.w = 00000000",
        "T| w3=0 w=00000000 v=00000000 b2=00000000 ii=00000000",
        "T| released w=00000000 v=00000000 b2=00000000 ii=00000000",
        "T| cb top.v = 00001000",
        "T| v3=1 w=00000000 v=00001000 b2=00000000 ii=00000000",
        "T| cb top.v = 00001100",
        "T| v2=1 w=00000000 v=00001100 b2=00000000 ii=00000000",
        "T| v3=1 again w=00000000 v=00001100 b2=00000000 ii=00000000",
        "T| released v w=00000000 v=00001100 b2=00000000 ii=00000000",
        "T| 2-state w=00000000 v=00001100 b2=00110000 ii=00000020",
    ];
    check("change", CHANGE, &expected);
}

/// §38.34: a release from C of a bit deposited on a driven net, under one
/// name or two, gives the bit back to the driver. A force from C of a bit
/// of a net nothing drives keeps the deposit on the other bits, and so does
/// its release; a release of a bit nothing forced keeps a net nothing drives
/// as it is, and re-drives a net a tri-state drives, which keeps the
/// deposit only with `XEZIM_DEPOSIT_STICKY=1`.
#[test]
fn a_force_and_release_from_c_of_a_bit_keep_the_deposits_beside_it() {
    for sticky in ["0", "1"] {
        let bit7 = if sticky == "1" {
            "z0101010"
        } else {
            "zzzzzzzz"
        };
        let expected = [
            "T| deposits w=00010001 pw=00010011 un=zzzzzzzz pp=zzzzzzzz".to_string(),
            "T| released w=00010000 pw=00010000 un=zzzzzzzz pp=zzzzzzzz".to_string(),
            "T| deposit ports w=00010000 pw=00010000 un=10101010 pp=10101010".to_string(),
            format!("T| release bit 7 w=00010000 pw=00010000 un=10101010 pp={bit7}"),
            "T| deposit w=00010000 pw=00010000 un=11001100 pp=zzzzzzzz".to_string(),
            "T| force bit 0 w=00010000 pw=00010000 un=11001101 pp=zzzzzzz1".to_string(),
            "T| release bit 0 w=00010000 pw=00010000 un=11001101 pp=zzzzzzzz".to_string(),
        ];
        assert_eq!(
            run("deposit", DEPOSIT, "--dpi-lib", sticky),
            expected,
            "sticky={sticky}"
        );
    }
}

/// §38.34, §16.9.3: a force from C of a bit at `cbStartOfSimulation` is in
/// place before time 0, so `$past` samples it.
#[test]
fn a_force_from_c_of_a_bit_at_start_of_simulation_is_sampled() {
    let expected = [
        "T| t0 w=00011001 v=00101001",
        "T| past w=xxxx1xxx v=00101001",
        "T| past w=xxxx1xxx v=00101001",
    ];
    assert_eq!(run("start", PAST, "--vpi-lib", "0"), expected);
}
