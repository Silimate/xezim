//! IEEE 1800-2023 §11.4.11 conditional operator with ambiguous (x/z) select,
//! and §10.10.3 braces nested in an unpacked array concatenation.
//!
//! §11.4.11: when the `?:` condition is x/z, BOTH operands are evaluated and
//! merged bit by bit (Table 11-21): a result bit keeps the operands' value
//! only where both agree on 0 or 1; every other pairing (incl. z/z) gives x.
//!
//! §10.10.3: each item of an unpacked array concatenation has a
//! self-determined type and the concatenation as a whole has none, so they
//! do not nest: a braced item is a vector or string concatenation, ONE
//! element (`q = {q, {pc, insn}}` appends one 64-bit element). A queue/array
//! operand of the concatenation splices its elements (`q2 = {0, q, 9}`).

use xezim::simulate;

fn flag(sim: &xezim::compiler::Simulator, name: &str) -> u64 {
    sim.get_signal(name)
        .or_else(|| sim.get_signal(&format!("tb.{}", name)))
        .unwrap_or_else(|| panic!("signal not found: {}", name))
        .to_u64()
        .unwrap_or_else(|| panic!("signal {} has x/z bits", name))
}

/// §11.4.11: x select merges the operands per bit — agreeing bits keep their
/// value, differing bits become x. Includes a same-bits case where the two
/// operands are identical, so NO bit may degrade to x.
#[test]
fn xselect_merges_operands_bitwise() {
    const SRC: &str = r#"
module tb;
  logic sel = 1'bx;
  logic selz = 1'bz;
  logic [3:0] r_diff, r_same, r_z, r_zz;
  bit pass_diff, pass_same, pass_z, pass_zz;
  initial begin
    // bit3: 1/1 -> 1, bit2: 1/0 -> x, bit1: 0/1 -> x, bit0: 0/0 -> 0
    r_diff = sel ? 4'b1100 : 4'b1010;
    pass_diff = (r_diff === 4'b1xx0);
    // Operands agree on every bit: merge must NOT introduce any x.
    r_same = sel ? 4'b1010 : 4'b1010;
    pass_same = (r_same === 4'b1010);
    // A z select is ambiguous too (has_unknown covers x and z).
    r_z = selz ? 4'b1110 : 4'b1010;
    pass_z = (r_z === 4'b1x10);
    // Table 11-21: z merged with z gives x, not z.
    r_zz = sel ? 4'b110z : 4'b101z;
    pass_zz = (r_zz === 4'b1xxx);
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    assert_eq!(
        flag(&sim, "pass_diff"),
        1,
        "x-select must merge per bit: 1100/1010 -> 1xx0"
    );
    assert_eq!(
        flag(&sim, "pass_same"),
        1,
        "identical operands must merge with no x bits"
    );
    assert_eq!(
        flag(&sim, "pass_z"),
        1,
        "z select must merge like x: 1110/1010 -> 1x10"
    );
    assert_eq!(
        flag(&sim, "pass_zz"),
        1,
        "z/z bits must merge to x (Table 11-21)"
    );
}

/// §10.10.3: nested braces contribute one packed or string value.
#[test]
fn unpacked_concat_keeps_nested_element_expressions() {
    const SRC: &str = r#"
module tb;
  logic [7:0] fixed_array[2], dynamic_array[];
  logic [63:0] q[$];
  int rows[2][2];
  logic [7:0] packed_rows[2][2];
  string words[$], ending;
  typedef logic [7:0] small_queue_t[$];
  small_queue_t returned;
  small_queue_t initialized = {8'h10, {4'h2, 4'h3}};
  bit pass_fixed, pass_dynamic, pass_queue, pass_return, pass_init, pass_strings, pass_rows, pass_selected;

  function automatic small_queue_t make_queue();
    return {8'h10, {4'h2, {2'b00, 2'b11}}};
  endfunction

  initial begin
    fixed_array = {8'h10, {4'h2, 4'h3}};
    dynamic_array = {fixed_array, {4'h4, 4'h5}};
    q = {q, {32'h8000_0080, 32'h03d0_01db}};
    q = {q, {32'h8000_0084, 32'h2002_05b7}};
    returned = make_queue();
    ending = "world";
    words = {"hello", {" ", ending}};
    rows = '{'{1, 2}, '{3, 4}};
    packed_rows[1] = {8'h99, {4'h2, 4'h3}};

    pass_fixed = fixed_array[0] == 8'h10 && fixed_array[1] == 8'h23;
    pass_dynamic = dynamic_array.size() == 3 && dynamic_array[2] == 8'h45;
    pass_queue = q.size() == 2 && q[0] == 64'h80000080_03d001db
                               && q[1] == 64'h80000084_200205b7;
    pass_return = returned.size() == 2 && returned[1] == 8'h23;
    pass_init = initialized.size() == 2 && initialized[1] == 8'h23;
    pass_strings = words.size() == 2 && words[0] == "hello" && words[1] == " world";
    pass_selected = packed_rows[1][0] == 8'h99 && packed_rows[1][1] == 8'h23;
    pass_rows = rows[0][0] == 1 && rows[0][1] == 2 && rows[1][0] == 3 && rows[1][1] == 4;
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    for name in ["pass_fixed", "pass_dynamic", "pass_queue", "pass_return",
                 "pass_init", "pass_strings", "pass_rows", "pass_selected"] {
        assert_eq!(flag(&sim, name), 1, "{name}");
    }
}

#[test]
fn continuous_unpacked_concat_drives_nested_packed_element() {
    let sim = simulate(
        r#"
module tb;
  logic [3:0] hi = 4'h2, lo = 4'h3;
  wire [7:0] a[2];
  assign a = {8'h10, {hi, lo}};
  bit pass_first, pass_second;
  initial begin
    #1 pass_first = a[0] == 8'h10 && a[1] == 8'h23;
    hi = 4'h4;
    #1 pass_second = a[0] == 8'h10 && a[1] == 8'h43;
  end
endmodule
"#,
        100,
    )
    .expect("simulate failed");
    assert_eq!(flag(&sim, "pass_first"), 1);
    assert_eq!(flag(&sim, "pass_second"), 1);
}

/// §10.10.3: braces nested in an unpacked array concatenation are a vector
/// or string concatenation, one element of its self-determined type, at any
/// depth. The `q` case is the issue's reproducer (CHERIoT Ibex's `dii_if`),
/// where the reference simulator appends one element per statement, and
/// `SQ` is the §10.10.3 example. Array-of-arrays assignment patterns
/// `'{...}` keep one sub-array per inner pattern.
///
/// This test used to assert the opposite, `a = {1, {2, 3}}` assigning
/// `{1, 2, 3}`, citing §10.10.1. That clause's own example rules it out:
/// `A9 = {A3, {4,5,6,7,8,9} }; // illegal, {...} is not self-determined
/// here`. Braces around unsized literals are no legal vector concatenation
/// (§11.4.12) and an unpacked array concatenation cannot be an item
/// (§10.10.3), so that form has no meaning; with sized operands the braces
/// form one element.
#[test]
fn nested_braces_are_one_element() {
    const SRC: &str = r#"
module tb;
  logic [15:0] h[3];
  logic [15:0] d[3];
  logic [63:0] q[$];
  logic [31:0] pc, insn;
  string S1, S2;
  string SQ[$];
  int b[2][2];
  bit pass_h, pass_d, pass_q, pass_s, pass_b;
  initial begin
    h = {16'h1, {8'h23, 8'h45}, 16'h6};
    pass_h = (h[0] == 16'h0001) && (h[1] == 16'h2345) && (h[2] == 16'h0006);
    d = {16'h7, {8'h08, {4'h9, 4'ha}}, 16'hb};
    pass_d = (d[0] == 16'h0007) && (d[1] == 16'h089a) && (d[2] == 16'h000b);
    pc = 32'h8000_0080; insn = 32'h03d0_01db;
    q = {q, {pc, insn}};
    pc = 32'h8000_0084; insn = 32'h2002_05b7;
    q = {q, {pc, insn}};
    pass_q = (q.size() == 2) && (q[0] == 64'h80000080_03d001db)
             && (q[1] == 64'h80000084_200205b7);
    S1 = "S1";
    S2 = "S2";
    SQ = '{"element 0", "element 1"};
    SQ = {S1, SQ, {"element 3 is ", S2}};
    pass_s = (SQ.size() == 4) && (SQ[0] == "S1") && (SQ[1] == "element 0")
             && (SQ[2] == "element 1") && (SQ[3] == "element 3 is S2");
    // Array-of-arrays uses assignment patterns '{...}: each inner pattern is
    // one whole sub-array element.
    b = '{'{1, 2}, '{3, 4}};
    pass_b = (b[0][0] == 1) && (b[0][1] == 2) && (b[1][0] == 3) && (b[1][1] == 4);
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    assert_eq!(
        flag(&sim, "pass_h"),
        1,
        "{{16'h1, {{8'h23, 8'h45}}, 16'h6}} is three elements"
    );
    assert_eq!(
        flag(&sim, "pass_d"),
        1,
        "deeper braces are still one vector concatenation"
    );
    assert_eq!(
        flag(&sim, "pass_q"),
        1,
        "q = {{q, {{pc, insn}}}} appends one 64-bit element"
    );
    assert_eq!(
        flag(&sim, "pass_s"),
        1,
        "the inner braces of the §10.10.3 example are one string"
    );
    assert_eq!(
        flag(&sim, "pass_b"),
        1,
        "'{{...}} sub-array patterns must not flatten"
    );
}

/// §10.10: a queue/array operand of an unpacked array concatenation splices
/// its elements — `q2 = {0, q, 9}`.
#[test]
fn queue_splice_in_concat_preserved() {
    const SRC: &str = r#"
module tb;
  int q[$];
  int q2[$];
  bit pass_q2;
  initial begin
    q = {5, 6};
    q2 = {0, q, 9};
    pass_q2 = (q2.size() == 4) && (q2[0] == 0) && (q2[1] == 5)
              && (q2[2] == 6) && (q2[3] == 9);
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    assert_eq!(
        flag(&sim, "pass_q2"),
        1,
        "queue operand in concat must splice its elements"
    );
}

/// §10.10.3 through the other assignment path: a selected queue of a queue
/// array (`rows[0] = {rows[0], {pc, insn}}`) appends one element too. Each
/// operand of an unpacked array concatenation is evaluated once (§10.10,
/// §11.3.2): deciding whether braces hold a collection runs nothing, and the
/// concatenation is not also evaluated as one value, so `m[i++]` advances
/// `i` once and a function operand is called once. A queue selected through
/// an index with a side effect (`aa[i++].ql`) still contributes all of its
/// elements, with the index evaluated once.
#[test]
fn nested_braces_in_selected_queue_and_side_effects() {
    const SRC: &str = r#"
module tb;
  logic [63:0] rows[2][$];
  logic [31:0] pc, insn;
  byte m[int];
  int i, calls;
  logic [15:0] q16[$];
  byte qb[$];
  int qi[$];
  bit pass_rows, pass_once, pass_plain, pass_call, pass_sel;
  class R;
    int ql[$];
  endclass
  R aa[int];
  int qc[$];
  function int next_value();
    calls++;
    return calls;
  endfunction
  initial begin
    pc = 32'h8000_0080; insn = 32'h03d0_01db;
    rows[0] = {rows[0], {pc, insn}};
    pc = 32'h8000_0084; insn = 32'h2002_05b7;
    rows[0] = {rows[0], {pc, insn}};
    pass_rows = (rows[0].size() == 2) && (rows[0][0] == 64'h80000080_03d001db)
                && (rows[0][1] == 64'h80000084_200205b7) && (rows[1].size() == 0);
    m[0] = 8'h11; m[1] = 8'h22;
    i = 0;
    q16 = {{m[i++], 8'h00}};
    pass_once = (i == 1) && (q16.size() == 1) && (q16[0] == 16'h1100);
    i = 0;
    qb = {m[i++], m[i++]};
    pass_plain = (i == 2) && (qb.size() == 2) && (qb[0] == 8'h11) && (qb[1] == 8'h22);
    qi = {qi, next_value()};
    qi = {qi, next_value()};
    pass_call = (calls == 2) && (qi.size() == 2) && (qi[0] == 1) && (qi[1] == 2);
    aa[5] = new;
    aa[5].ql = {7, 8};
    i = 5;
    qc = {aa[i++].ql};
    pass_sel = (i == 6) && (qc.size() == 2) && (qc[0] == 7) && (qc[1] == 8);
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    assert_eq!(
        flag(&sim, "pass_rows"),
        1,
        "rows[0] = {{rows[0], {{pc, insn}}}} appends one 64-bit element"
    );
    assert_eq!(
        flag(&sim, "pass_once"),
        1,
        "the braced operand m[i++] is evaluated once"
    );
    assert_eq!(
        flag(&sim, "pass_plain"),
        1,
        "each operand m[i++] is evaluated once"
    );
    assert_eq!(
        flag(&sim, "pass_call"),
        1,
        "a function operand is called once per assignment"
    );
    assert_eq!(
        flag(&sim, "pass_sel"),
        1,
        "{{aa[i++].ql}} copies the selected queue and advances i once"
    );
}

const DOLLAR_SRC: &str = r#"
module tb;
  class C;
    int v;
    function new(int x);
      v = x;
    endfunction
  endclass
  int src[$];
  int dst[$];
  int fx[2];
  int rows[2][$];
  int qq[$][$];
  C objs[$];
  C c;
  int calls;
  bit pass_a, pass_b, pass_c, pass_d, pass_e, pass_f, pass_g, pass_h, pass_i, pass_j, pass_k,
      pass_l;
  function automatic int next_off();
    calls++;
    return 1;
  endfunction
  function automatic int sum(int a[$]);
    int s = 0;
    foreach (a[k]) s += a[k];
    return s;
  endfunction
  initial begin
    src = {10, 20};
    dst = {src[$]};
    pass_a = (dst.size() == 1) && (dst[0] == 20);
    dst = {src[$-1], src[$]};
    pass_b = (dst.size() == 2) && (dst[0] == 10) && (dst[1] == 20);
    calls = 0;
    dst = {src[$ - next_off()]};
    pass_c = (calls == 1) && (dst.size() == 1) && (dst[0] == 10);
    fx = {src[$], src[0]};
    pass_d = (fx[0] == 20) && (fx[1] == 10);
    rows[1] = {7, 8, 9};
    dst = {rows[1][$]};
    pass_e = (dst.size() == 1) && (dst[0] == 9);
    rows[0] = {rows[0], src[$]};
    pass_f = (rows[0].size() == 1) && (rows[0][0] == 20);
    pass_g = (sum({src[$], src[$-1]}) == 30);
    c = new(5);
    objs.push_back(c);
    c = new(7);
    objs.push_back(c);
    dst = {objs[$].v};
    pass_h = (dst.size() == 1) && (dst[0] == 7);
    calls = 0;
    dst = {objs[$ - next_off()].v};
    pass_i = (calls == 1) && (dst.size() == 1) && (dst[0] == 5);
    qq.push_back(src);
    qq.push_back(rows[1]);
    dst = {qq[$][1], qq[$-1][$]};
    pass_j = (dst.size() == 2) && (dst[0] == 8) && (dst[1] == 20);
    dst = {$root.tb.qq[$][2], $root.tb.qq[$-1][0]};
    pass_k = (dst.size() == 2) && (dst[0] == 9) && (dst[1] == 10);
    calls = 0;
    dst = {$root.tb.qq[$ - next_off()][1]};
    pass_l = (calls == 1) && (dst.size() == 1) && (dst[0] == 20);
  end
endmodule
"#;

/// The `DOLLAR_SRC` flags in `cases` that are not 1.
fn dollar_wrong(cases: &[(&'static str, &'static str)]) -> Vec<&'static str> {
    let sim = simulate(DOLLAR_SRC, 100).expect("simulate failed");
    cases
        .iter()
        .filter(|(name, _)| flag(&sim, name) != 1)
        .map(|(_, what)| *what)
        .collect()
}

/// §7.10.1: `$` in an operand's index is the last index of the queue that
/// index selects from, also when the index has a side effect and is
/// evaluated once, first (`src[$ - next_off()]`). Covers an index of the
/// operand itself (`src[$]`, `rows[1][$]`, `qq[$-1][$]`, `objs[$].v`) and a
/// select inside a hierarchical path (`$root.tb.qq[$][1]`), assigned to a
/// queue, a fixed array and a selected queue, and passed to a queue formal.
/// Expected values are Verilator 5.046's.
#[test]
fn dollar_index_in_operand_is_the_selected_queue_last_index() {
    let wrong = dollar_wrong(&[
        ("pass_a", "{src[$]} is '{20}"),
        ("pass_b", "{src[$-1], src[$]} is '{10, 20}"),
        ("pass_c", "{src[$ - next_off()]} is '{10}, with one call"),
        ("pass_d", "a fixed array gets {src[$], src[0]} = '{20, 10}"),
        ("pass_e", "{rows[1][$]} reads the last element of rows[1]"),
        ("pass_f", "the selected queue rows[0] gets src[$]"),
        ("pass_g", "a queue formal gets {src[$], src[$-1]}"),
        ("pass_h", "{objs[$].v} reads the last object's member"),
        ("pass_j", "{qq[$][1], qq[$-1][$]} is '{8, 20}"),
    ]);
    assert!(wrong.is_empty(), "wrong: {wrong:#?}");
}

/// §7.10.1, §11.3.2: the `DOLLAR_SRC` cases the concatenation does not handle
/// yet: a call in an object array index runs twice, and a `$` select
/// inside a `$root` path reads zeros.
#[test]
#[ignore = "open: in an unpacked array concatenation operand, objs[$ - f()].v calls f twice and $root.tb.qq[$][i] reads 0 (§7.10.1, §11.3.2)"]
fn dollar_index_in_call_and_root_path_operands() {
    let wrong = dollar_wrong(&[
        (
            "pass_i",
            "{objs[$ - next_off()].v} reads objs[0].v, with one call",
        ),
        (
            "pass_k",
            "{$root.tb.qq[$][2], $root.tb.qq[$-1][0]} is '{9, 10}",
        ),
        (
            "pass_l",
            "{$root.tb.qq[$ - next_off()][1]} is '{20}, with one call",
        ),
    ]);
    assert!(wrong.is_empty(), "wrong: {wrong:#?}");
}

/// §11.3.2: an operand whose object comes from a call (`get_obj().data`)
/// makes the call once, whether the member turns out to be a scalar or a
/// queue. `data` is a queue in another class, so the operand is looked up
/// as a collection before it is read; the lookup and the read use the one
/// handle the call returned. Covers both assignment paths (a whole queue
/// and a selected queue) with an associative array in scope, and a call
/// whose return type is a typedef of the class.
#[test]
#[ignore = "open: in an unpacked array concatenation operand, get_obj().m calls get_obj more than once when m is a packed struct member or a queue in another class (§11.3.2)"]
fn call_receiver_operand_is_called_once() {
    const SRC: &str = r#"
module tb;
  typedef struct packed { byte hi; byte lo; } pair_t;
  class C;
    int data;
    int ql[$];
    pair_t s;
  endclass
  class D;
    int data[$];
  endclass
  typedef C c_t;
  C obj;
  D other;
  int gets;
  int m[int];
  int qa[$], qb[$], qc[$], qt[$];
  byte qs[$];
  int rows[2][$];
  bit pass_scalar, pass_queue, pass_two, pass_struct, pass_rows, pass_typedef;
  function C get_obj();
    gets++;
    return obj;
  endfunction
  function c_t get_t();
    gets++;
    return obj;
  endfunction
  initial begin
    obj = new;
    other = new;
    m[1] = 1;
    obj.data = 42;
    obj.ql = {7, 8};
    obj.s = 16'h1234;
    gets = 0;
    qa = {get_obj().data};
    pass_scalar = (gets == 1) && (qa.size() == 1) && (qa[0] == 42);
    gets = 0;
    qb = {qb, get_obj().ql};
    pass_queue = (gets == 1) && (qb.size() == 2) && (qb[0] == 7) && (qb[1] == 8);
    gets = 0;
    qc = {get_obj().data, get_obj().ql, 9};
    pass_two = (gets == 2) && (qc.size() == 4) && (qc[0] == 42) && (qc[1] == 7)
               && (qc[2] == 8) && (qc[3] == 9);
    gets = 0;
    qs = {get_obj().s.lo};
    pass_struct = (gets == 1) && (qs.size() == 1) && (qs[0] == 8'h34);
    gets = 0;
    rows[1] = {rows[1], get_obj().data, get_obj().ql};
    pass_rows = (gets == 2) && (rows[1].size() == 3) && (rows[1][0] == 42)
                && (rows[1][1] == 7) && (rows[1][2] == 8);
    gets = 0;
    qt = {get_t().data, get_t().ql};
    pass_typedef = (gets == 2) && (qt.size() == 3) && (qt[0] == 42) && (qt[1] == 7)
                   && (qt[2] == 8);
    $display("gets=%0d qa=%p qb=%p qc=%p qs=%p rows=%p", gets, qa, qb, qc, qs, rows);
  end
endmodule
"#;
    let sim = simulate(SRC, 100).expect("simulate failed");
    assert_eq!(
        flag(&sim, "pass_scalar"),
        1,
        "{{get_obj().data}} calls get_obj once"
    );
    assert_eq!(
        flag(&sim, "pass_queue"),
        1,
        "{{qb, get_obj().ql}} calls get_obj once and copies the queue"
    );
    assert_eq!(
        flag(&sim, "pass_two"),
        1,
        "two call-receiver operands make two calls"
    );
    assert_eq!(
        flag(&sim, "pass_struct"),
        1,
        "a packed struct member through a call receiver"
    );
    assert_eq!(
        flag(&sim, "pass_rows"),
        1,
        "a selected queue target calls get_obj once per operand"
    );
    assert_eq!(
        flag(&sim, "pass_typedef"),
        1,
        "a call returning a typedef of a class is called once per operand"
    );
}
