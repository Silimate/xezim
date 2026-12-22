//! IEEE 1800-2023 §10.6.2: `force` / `release` of a bit- or part-select of
//! a variable, a member of a packed struct variable, or a bit of an unpacked
//! array element. The forced bits hold against every store; the other bits
//! take stores as usual; a release leaves the variable's value until its
//! next store. §10.6.2 says such a target "shall not be a bit-select or a
//! part-select of a variable"; xezim, like the reference simulators,
//! accepts it, and these tests pin that extension to their values. Such a
//! force used to be held only against the next store, or not at all.
use xezim::simulate;

fn t_lines(sim: &xezim::compiler::Simulator) -> Vec<String> {
    sim.output
        .iter()
        .map(|o| o.message.trim_end().to_string())
        .filter(|l| l.starts_with("T|"))
        .collect()
}

fn check(src: &str, expected: &[&str]) {
    let sim = simulate(src, 1_000_000).expect("sim");
    assert_eq!(t_lines(&sim), expected);
}

/// Members of a packed struct variable, nested members, a bit and a part of a
/// member, a member reached by a hierarchical name, a member of a struct net,
/// two members forced and released separately, 2-state members, parts of
/// vectors and a force with no other store. Icarus and Verilator agree.
#[test]
fn force_struct_member_shapes_hold_and_release() {
    const SRC: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
typedef struct packed { logic a; struct packed { logic [1:0] b; logic c; } n; } nest_t;
typedef struct packed { logic [7:4] hi; logic [3:0] lo; } r_t;
typedef struct packed { bit [1:0] x; logic [1:0] y; } t2_t;
typedef struct packed { bit [1:0] x, y; } b2_t;
module sub(input logic clk, input logic [3:0] d);
  p_t st = 0;
  always @(posedge clk) st <= d;
endmodule
module top;
  logic clk = 0; logic [3:0] d = 0; logic [7:0] d8 = 0; logic [1:0] fx = 2'b01;
  p_t st = 0, bm = 0, tm = 0, fe = 0, bs = 0, s3 = 0, iw = 0;
  nest_t nv = 0; r_t pm = 0; t2_t ts = 0; b2_t tb = 0;
  logic [3:0] v = 0, w2 = 0;
  wire p_t sn;
  assign sn = d;
  sub u(clk, d);
  always @(posedge clk) st <= d;
  always @(posedge clk) nv <= d;
  always @(posedge clk) bm <= d;
  always @(posedge clk) pm <= d8;
  always @(posedge clk) tm <= d;
  always @(posedge clk) fe <= d;
  always @(posedge clk) bs = d;
  always @(posedge clk) s3.x <= d[3:2];
  always @(posedge clk) ts <= d;
  always @(posedge clk) tb <= d;
  always @(posedge clk) v <= d;
  always @(posedge clk) w2 <= d;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s);
    $display("T|%s st=%b nv=%b bm=%b pm=%h u.st=%b sn=%b tm=%b fe=%b bs=%b s3=%b ts=%b tb=%b v=%b w2=%b iw=%b",
             s, st, nv, bm, pm, u.st, sn, tm, fe, bs, s3, ts, tb, v, w2, iw);
  endtask
  initial begin
    tick;
    force st.x = 2'b10; force nv.n.b = 2'b01; force bm.x[1] = 1'b1; force pm.hi[6:5] = 2'b11;
    force u.st.y = 2'b11; force sn.x = 2'b01; force tm.x = 2'b11; force tm.y = 2'b00;
    force fe.x = 2'b01; force bs.y = 2'b10; force s3.x = 2'b10; force ts.x = 2'b11; force tb.y = 2'b10;
    force v[3:2] = 2'b10; force w2[1] = 1'b1; force iw.y = 2'b01;
    #0 show("forced");
    tick; show("held0");
    d = 4'h5; d8 = 8'h5a; tick; show("held5");
    fx = 2'b10; #0 show("fxchg");
    iw = 4'hf; #0 show("iwrite");
    iw.y = 2'b10; iw.x = 2'b00; #0 show("iwrite2");
    d = 4'ha; d8 = 8'ha5; tick; show("helda");
    release tm.x; #0 show("reltmx");

    d = 4'h3; tick; show("reltmx_d3");
    release st.x; release nv.n.b; release bm.x[1]; release pm.hi[6:5]; release u.st.y; release sn.x;
    release tm.y; release fe.x; release bs.y; release s3.x; release ts.x; release tb.y;
    release v[3:2]; release w2[1]; release iw.y;
    #0 show("released");
    tick; show("rel_t");
    d = 4'hc; d8 = 8'h3c; tick; show("rel_c");
    $finish;
  end
endmodule
"#;
    check(
        SRC,
        &[
            "T|forced st=1000 nv=0010 bm=1000 pm=60 u.st=0011 sn=0100 tm=1100 fe=0100 bs=0010 s3=1000 ts=1100 tb=0010 v=1000 w2=0010 iw=0001",
            "T|held0 st=1000 nv=0010 bm=1000 pm=60 u.st=0011 sn=0100 tm=1100 fe=0100 bs=0010 s3=1000 ts=1100 tb=0010 v=1000 w2=0010 iw=0001",
            "T|held5 st=1001 nv=0011 bm=1101 pm=7a u.st=0111 sn=0101 tm=1100 fe=0101 bs=0110 s3=1000 ts=1101 tb=0110 v=1001 w2=0111 iw=0001",
            "T|fxchg st=1001 nv=0011 bm=1101 pm=7a u.st=0111 sn=0101 tm=1100 fe=0101 bs=0110 s3=1000 ts=1101 tb=0110 v=1001 w2=0111 iw=0001",
            "T|iwrite st=1001 nv=0011 bm=1101 pm=7a u.st=0111 sn=0101 tm=1100 fe=0101 bs=0110 s3=1000 ts=1101 tb=0110 v=1001 w2=0111 iw=1101",
            "T|iwrite2 st=1001 nv=0011 bm=1101 pm=7a u.st=0111 sn=0101 tm=1100 fe=0101 bs=0110 s3=1000 ts=1101 tb=0110 v=1001 w2=0111 iw=0001",
            "T|helda st=1010 nv=1010 bm=1010 pm=e5 u.st=1011 sn=0110 tm=1100 fe=0110 bs=1010 s3=1000 ts=1110 tb=1010 v=1010 w2=1010 iw=0001",
            "T|reltmx st=1010 nv=1010 bm=1010 pm=e5 u.st=1011 sn=0110 tm=1100 fe=0110 bs=1010 s3=1000 ts=1110 tb=1010 v=1010 w2=1010 iw=0001",
            "T|reltmx_d3 st=1011 nv=0011 bm=1011 pm=e5 u.st=0011 sn=0111 tm=0000 fe=0111 bs=0010 s3=1000 ts=1111 tb=0010 v=1011 w2=0011 iw=0001",
            "T|released st=1011 nv=0011 bm=1011 pm=e5 u.st=0011 sn=0011 tm=0000 fe=0111 bs=0010 s3=1000 ts=1111 tb=0010 v=1011 w2=0011 iw=0001",
            "T|rel_t st=0011 nv=0011 bm=0011 pm=a5 u.st=0011 sn=0011 tm=0011 fe=0011 bs=0011 s3=0000 ts=0011 tb=0011 v=0011 w2=0011 iw=0001",
            "T|rel_c st=1100 nv=1100 bm=1100 pm=3c u.st=1100 sn=1100 tm=1100 fe=1100 bs=1100 s3=1100 ts=1100 tb=1100 v=1100 w2=1100 iw=0001",
        ],
    );
}

/// A forced part follows a change of its forcing expression. Expected values
/// from Verilator (Icarus does not force a part-select of a variable).
#[test]
fn forced_part_follows_its_expression() {
    const SRC: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
module top;
  logic clk = 0; logic [3:0] d = 0; logic [1:0] fx = 2'b01, gx = 2'b10;
  p_t fe = 0, fg = 0; logic [3:0] fv = 0;
  always @(posedge clk) fe <= d;
  always @(posedge clk) fg = d;
  always @(posedge clk) fv <= d;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s); $display("T|%s fe=%b fg=%b fv=%b", s, fe, fg, fv); endtask
  initial begin
    tick;
    force fe.x = fx; force fg.y = fx ^ gx; force fv[2:1] = gx;
    #0 show("forced");
    d = 4'h5; tick; show("held5");
    fx = 2'b10; #0 show("fxchg");
    gx = 2'b11; #0 show("gxchg");
    d = 4'ha; tick; show("helda");
    fx = 2'b00; tick; show("fx0");
    release fe.x; release fg.y; release fv[2:1]; #0 show("released");
    d = 4'h3; tick; show("rel3");
    $finish;
  end
endmodule
"#;
    check(
        SRC,
        &[
            "T|forced fe=0100 fg=0011 fv=0100",
            "T|held5 fe=0101 fg=0111 fv=0101",
            "T|fxchg fe=1001 fg=0100 fv=0101",
            "T|gxchg fe=1001 fg=0101 fv=0111",
            "T|helda fe=1010 fg=1001 fv=1110",
            "T|fx0 fe=0010 fg=1011 fv=1110",
            "T|released fe=0010 fg=1011 fv=1110",
            "T|rel3 fe=0011 fg=0011 fv=0011",
        ],
    );
}

/// x and z forced into a 2-state member (or 2-state vector) read as 0; a
/// 4-state member keeps them. Expected values from Icarus (Verilator is
/// 2-state).
#[test]
fn forced_two_state_member_holds_no_x_or_z() {
    const SRC: &str = r#"
typedef struct packed { bit [1:0] x; logic [1:0] y; } t2_t;
typedef struct packed { bit [1:0] x, y; } b2_t;
typedef struct packed { logic [1:0] x, y; } p_t;
module top;
  logic clk = 0; logic [3:0] d = 0;
  t2_t ts = 0; b2_t tb = 0; p_t tl = 0; bit [3:0] bv = 0;
  always @(posedge clk) ts <= d;
  always @(posedge clk) tb <= d;
  always @(posedge clk) tl <= d;
  always @(posedge clk) bv <= d;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s); $display("T|%s ts=%b tb=%b tl=%b bv=%b", s, ts, tb, tl, bv); endtask
  initial begin
    tick;
    force ts.x = 2'bx1; force ts.y = 2'bz0; force tb.y = 2'b1z; force tl.x = 2'bxz; force bv[2:1] = 2'bx1;
    #0 show("forced");
    d = 4'h5; tick; show("held5");
    d = 4'ha; tick; show("helda");
    release ts.x; release ts.y; release tb.y; release tl.x; release bv[2:1]; #0 show("released");
    d = 4'h3; tick; show("rel3");
    $finish;
  end
endmodule
"#;
    check(
        SRC,
        &[
            "T|forced ts=01z0 tb=0010 tl=xz00 bv=0010",
            "T|held5 ts=01z0 tb=0110 tl=xz01 bv=0011",
            "T|helda ts=01z0 tb=1010 tl=xz10 bv=1010",
            "T|released ts=01z0 tb=1010 tl=xz10 bv=1010",
            "T|rel3 ts=0011 tb=0011 tl=0011 bv=0011",
        ],
    );
}

/// Parts of plain vector variables. Icarus and Verilator agree.
#[test]
fn forced_vector_part_holds_against_its_flop() {
    const SRC: &str = r#"
module top;
  logic clk = 0; logic [3:0] d = 0; logic [3:0] v = 0, w2 = 0; logic [1:0] fx = 2'b10;
  always @(posedge clk) v <= d;
  always @(posedge clk) w2 <= d;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  initial begin
    tick; force v[3:2] = 2'b10; force w2[1] = 1'b1; tick; $display("T|held d=0 v=%b w2=%b", v, w2);
    d = 4'h5; tick; $display("T|held d=5 v=%b w2=%b", v, w2);
    release v[3:2]; release w2[1]; tick; $display("T|released v=%b w2=%b", v, w2); $finish;
  end
endmodule
"#;
    check(
        SRC,
        &[
            "T|held d=0 v=1000 w2=0010",
            "T|held d=5 v=1001 w2=0111",
            "T|released v=0101 w2=0101",
        ],
    );
}

/// The repro: a member and a part of struct variables written by flops.
/// Expected values from Icarus.
#[test]
fn forced_member_holds_against_its_flop() {
    const SRC: &str = r#"
module top;
  logic clk = 0; logic [3:0] d = 0; struct packed { logic [1:0] x, y; } st = 0, s2 = 0; typedef struct packed { logic [1:0] x, y; } t_t; t_t s3 = 0;
  always @(posedge clk) st <= d; always @(posedge clk) s2 <= d; always @(posedge clk) s3.x <= d[3:2];
  task tick; #1 clk = 1; #1 clk = 0; endtask
  initial begin tick; force st.x = 2'b10; force s2[3:2] = 2'b10; force s3.x = 2'b10; tick; $display("T|held d=0 st=%b s2=%b s3=%b", st, s2, s3); d = 4'h5; tick; $display("T|held d=5 st=%b s2=%b s3=%b", st, s2, s3);
    release st.x; release s2[3:2]; release s3.x; tick; $display("T|released st=%b s2=%b s3=%b", st, s2, s3); $finish; end
endmodule
"#;
    check(
        SRC,
        &[
            "T|held d=0 st=1000 s2=1000 s3=1000",
            "T|held d=5 st=1001 s2=1001 s3=1000",
            "T|released st=0101 s2=0101 s3=0100",
        ],
    );
}

/// Every kind of store into a variable forced in part keeps the forced bits
/// and lands on the others: blocking stores of parts and run-time bits, a
/// run-time indexed part-select, a task's store, a whole store, a continuous
/// assignment to a variable and an output port. Only a change of an
/// unforced bit wakes a process waiting on the variable, a member or an edge
/// of a bit. After the release a variable keeps its value until its next
/// store; a continuously assigned variable takes its driver at once.
/// Expected values from Icarus (Verilator agrees but for its own time-0
/// wakeup and the output port after the release).
#[test]
fn part_forced_variable_store_paths_and_wakeups() {
    const SRC: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
module src2(input logic clk, input logic [3:0] d, output p_t o);
  always @(posedge clk) o <= d;
endmodule
module top;
  logic clk = 0; logic [3:0] d = 0; int j = 1;
  // Store paths into a variable forced in part.
  logic [7:0] bc = 0, bd = 0, br = 0, iv = 0, tk = 0, cm = 0;
  logic [3:0] ca;
  p_t po;
  assign ca = d;
  src2 u2(clk, d, po);
  always @(posedge clk) begin bc[1:0] = d[1:0]; bc[7:6] = d[3:2]; end
  always @(posedge clk) bd[j] = d[0];
  always @(posedge clk) br[j +: 3] = d[2:0];
  task automatic wr(input logic [3:0] v); tk[3:0] = v; tk[7] = v[3]; endtask
  // Sensitivity: only bits that change may wake a process.
  p_t ev = 0; int nev = 0, nevx = 0, nevy = 0; logic [1:0] sy;
  always @(ev) nev++;
  always @(posedge ev.x[1]) nevx++;
  always @(ev.y) nevy++;
  always @* sy = ev.y;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s);
    $display("T|%s bc=%h bd=%h br=%h iv=%h tk=%h cm=%h ca=%h po=%b ev=%b sy=%b n=%0d %0d %0d",
             s, bc, bd, br, iv, tk, cm, ca, po, ev, sy, nev, nevx, nevy);
  endtask
  initial begin
    tick;
    force bc[3:0] = 4'ha; force bd[2:1] = 2'b01; force br[2] = 1'b1; force iv[5:2] = 4'h5;
    force tk[1:0] = 2'b10; force cm[7:4] = 4'h3; force ca[1] = 1'b0; force po.x = 2'b11;
    force ev.x = 2'b10;
    #0 show("forced");
    d = 4'hf; tick; show("df");
    j = 3; d = 4'h6; tick; show("d6");
    iv = 8'hff; #0 show("ivff"); iv[3] = 1'b0; iv[0] = 1'b0; #0 show("iv3"); iv[j] = 1'b0; iv[j +: 4] = 4'h9; #0 show("ivj");
    wr(4'h9); cm = {4'hc, 4'hc}; #0 show("calls");
    ev.x = 2'b00; #0 show("evx"); ev = 4'b0110; #0 show("ev6"); ev.y = 2'b01; #0 show("evy");
    release bc[3:0]; release bd[2:1]; release br[2]; release iv[5:2]; release tk[1:0]; release cm[7:4];
    release ca[1]; release po.x; release ev.x;
    #0 show("released");
    ev.y = 2'b11; #0 show("evy2");
    d = 4'h1; tick; show("rel1");
    $finish;
  end
endmodule
"#;
    check(
        SRC,
        &[
            "T|forced bc=0a bd=02 br=04 iv=14 tk=02 cm=30 ca=0 po=1100 ev=1000 sy=00 n=1 1 0",
            "T|df bc=ca bd=02 br=0e iv=14 tk=02 cm=30 ca=d po=1111 ev=1000 sy=00 n=1 1 0",
            "T|d6 bc=4a bd=02 br=36 iv=14 tk=02 cm=30 ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|ivff bc=4a bd=02 br=36 iv=d7 tk=02 cm=30 ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|iv3 bc=4a bd=02 br=36 iv=d6 tk=02 cm=30 ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|ivj bc=4a bd=02 br=36 iv=d6 tk=02 cm=30 ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|calls bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|evx bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=4 po=1110 ev=1000 sy=00 n=1 1 0",
            "T|ev6 bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=4 po=1110 ev=1010 sy=10 n=2 1 1",
            "T|evy bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=4 po=1110 ev=1001 sy=01 n=3 1 2",
            "T|released bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=6 po=0110 ev=1001 sy=01 n=3 1 2",
            "T|evy2 bc=4a bd=02 br=36 iv=d6 tk=8a cm=3c ca=6 po=0110 ev=1011 sy=11 n=4 1 3",
            "T|rel1 bc=09 bd=0a br=0e iv=d6 tk=8a cm=3c ca=1 po=0001 ev=1011 sy=11 n=4 1 3",
        ],
    );
}

/// A whole force over part forces, part forces over a whole force (a release
/// of the part leaves the rest forced), overlapping parts (the later one
/// wins on the overlap; a release frees all of its bits), wide and signed
/// structs, on variables and nets. Expected values from Icarus (Verilator
/// does not re-drive the net after the releases).
#[test]
fn whole_and_part_forces_in_either_order() {
    const SRC1: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
typedef struct packed signed { logic [39:0] a; logic [39:0] b; } w_t;
typedef struct packed signed { logic [3:0] h; logic [3:0] l; } s_t;
module top;
  logic clk = 0; logic [3:0] d = 0; logic [79:0] d80 = 0; logic [7:0] d8 = 0;
  // Whole over part, part over whole, overlapping parts.
  p_t wp = 0, pw = 0; logic [7:0] ov = 0;
  always @(posedge clk) wp <= d;
  always @(posedge clk) pw <= d;
  always @(posedge clk) ov <= {d, d};
  // Wide and signed structs.
  w_t wv = 0; s_t sv = 0;
  always @(posedge clk) wv <= d80;
  always @(posedge clk) sv <= d8;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s);
    $display("T|%s wp=%b pw=%b ov=%h wv=%h sv=%0d sv.h=%0d", s, wp, pw, ov, wv, sv, $signed(sv.h));
  endtask
  initial begin
    tick;
    force wp.x = 2'b11; force wp = 4'b0000;
    force pw = 4'b1111; force pw.x = 2'b00;
    force ov[7:2] = 6'h3f; force ov[4:0] = 5'h00;
    force wv.a[38:35] = 4'hf; force wv.b[3:0] = 4'h5;
    force sv.h = 4'b1000;
    #0 show("forced");
    d = 4'h5; d80 = {40'h12_3456_789a, 40'hbc_def0_1234}; d8 = 8'h3c; tick; show("held5");
    release ov[4:0]; #0 show("relov");
    d = 4'ha; tick; show("helda");
    release pw.x; #0 show("relpwx");
    d = 4'h6; tick; show("held6");
    release wp; release pw; release ov[7:2]; release wv.a[38:35]; release wv.b[3:0]; release sv.h;
    #0 show("released");
    d = 4'h3; d80 = 0; d8 = 8'h81; tick; show("rel3");
    $finish;
  end
endmodule
"#;
    check(
        SRC1,
        &[
            "T|forced wp=0000 pw=0011 ov=e0 wv=78000000000000000005 sv=-128 sv.h=-8",
            "T|held5 wp=0000 pw=0011 ov=e0 wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|relov wp=0000 pw=0011 ov=e0 wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|helda wp=0000 pw=0011 ov=ea wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|relpwx wp=0000 pw=0011 ov=ea wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|held6 wp=0000 pw=0111 ov=e6 wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|released wp=0000 pw=0111 ov=e6 wv=7a3456789abcdef01235 sv=-116 sv.h=-8",
            "T|rel3 wp=0011 pw=0011 ov=33 wv=00000000000000000000 sv=-127 sv.h=-8",
        ],
    );
    const SRC2: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
module top;
  logic [3:0] d = 0;
  wire p_t pn;
  assign pn = d;
  wire [7:0] wn;
  assign wn = {d, d};
  p_t pv = 0; logic [7:0] wv = 0;
  task show(string s); $display("T|%s pn=%b wn=%h pv=%b wv=%h", s, pn, wn, pv, wv); endtask
  initial begin
    #1 force pn = 4'b1111; force pn.x = 2'b00; force wn[7:1] = 7'h7f; force wn[3:0] = 4'h0;
    force pv = 4'b1111; force pv.x = 2'b00; force wv[7:1] = 7'h7f; force wv[3:0] = 4'h0;
    #0 show("forced");
    d = 4'h5; pv = 4'h5; wv = 8'h55; #1 show("d5");
    release pn.x; release wn[3:0]; release pv.x; release wv[3:0]; #0 show("relx");
    d = 4'ha; pv = 4'ha; wv = 8'haa; #1 show("da");
    release pn; release wn[7:1]; release pv; release wv[7:1];
    #0 show("released");
    d = 4'h3; pv = 4'h3; wv = 8'h33; #1 show("d3");
    $finish;
  end
endmodule
"#;
    check(
        SRC2,
        &[
            "T|forced pn=0011 wn=f0 pv=0011 wv=f0",
            "T|d5 pn=0011 wn=f0 pv=0011 wv=f0",
            "T|relx pn=0111 wn=f5 pv=0011 wv=f0",
            "T|da pn=1011 wn=fa pv=1011 wv=fa",
            "T|released pn=1010 wn=aa pv=1011 wv=fa",
            "T|d3 pn=0011 wn=33 pv=0011 wv=33",
        ],
    );
}

/// Bits of elements of unpacked arrays, against blocking stores of the
/// whole element and of run-time bits (compiled), an NBA of the whole
/// element, and a release. Neither reference forces part of an array
/// element; the expected values apply the rules the other tests check.
#[test]
fn forced_bits_of_unpacked_array_elements() {
    const SRC1: &str = r#"
typedef struct packed { logic [1:0] x, y; } p_t;
module top;
  logic clk = 0; logic [3:0] d = 0; int i = 1, j = 2, ne = 0;
  logic [7:0] a [0:1], b [0:1];
  wire p_t pn;
  assign pn = d;
  wire [7:0] wn;
  assign wn = {d, d};
  always @(posedge clk) begin a[i][j] = 1'b1; a[i][j + 4] = 1'b1; b[i] <= {d, d}; end
  always @(a[1]) ne++;
  task tick; #1 clk = 1; #1 clk = 0; endtask
  task show(string s); $display("T|%s a=%h b=%h pn=%b wn=%h ne=%0d", s, a[1], b[1], pn, wn, ne); endtask
  initial begin
    a[0] = 0; a[1] = 8'hff; b[0] = 0; b[1] = 0;
    #1 force a[1][3] = 1'b0; force a[1][6] = 1'b0; force b[1][7:4] = 4'h9;
    force pn = 4'b1111; force pn.x = 2'b00; force wn[7:1] = 7'h7f; force wn[3:0] = 4'h0;
    #0 show("forced");
    a[1] = 8'h00; #0 show("a00");
    j = 3; d = 4'h5; tick; show("j3");
    j = 0; tick; show("j0");
    a[1][3] = 1'b1; a[1][7] = 1'b1; #0 show("a37");
    release pn.x; release wn[3:0]; #0 show("relx");
    d = 4'ha; tick; show("da");
    release a[1][3]; release a[1][6]; release b[1][7:4]; release pn; release wn[7:1];
    #0 show("released");
    j = 6; d = 4'h3; tick; show("rel");
    $finish;
  end
endmodule
"#;
    check(
        SRC1,
        &[
            "T|forced a=b7 b=90 pn=0011 wn=f0 ne=2",
            "T|a00 a=00 b=90 pn=0011 wn=f0 ne=3",
            "T|j3 a=80 b=95 pn=0011 wn=f0 ne=4",
            "T|j0 a=91 b=95 pn=0011 wn=f0 ne=5",
            "T|a37 a=91 b=95 pn=0011 wn=f0 ne=5",
            "T|relx a=91 b=95 pn=0111 wn=f5 ne=5",
            "T|da a=91 b=9a pn=1011 wn=fa ne=5",
            "T|released a=91 b=9a pn=1010 wn=aa ne=5",
            "T|rel a=d1 b=33 pn=0011 wn=33 ne=6",
        ],
    );
    const SRC2: &str = r#"
module top;
  int i = 1, j = 2;
  logic [7:0] bl [0:9999];
  initial begin
    bl[1] = 8'hff;
    #1 force bl[1][3] = 1'b0;
    #0 $display("T|forced bl=%h", bl[1]);
    bl[1] = 8'h00; #0 $display("T|w00 bl=%h", bl[1]);
    j = 3; bl[i][j] = 1'b1; bl[i][7] = 1'b1;
    #0 $display("T|j3 bl=%h", bl[1]);
    release bl[1][3];
    #0 $display("T|rel bl=%h", bl[1]);
    bl[i][j] = 1'b1; #0 $display("T|after bl=%h", bl[1]);
    $finish;
  end
endmodule
"#;
    check(
        SRC2,
        &[
            "T|forced bl=f7",
            "T|w00 bl=00",
            "T|j3 bl=80",
            "T|rel bl=80",
            "T|after bl=88",
        ],
    );
}
