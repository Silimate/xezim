//! §10.10.3: in a queue or dynamic-array declaration initializer, of a
//! module variable or a class property, braces nested in the unpacked array
//! concatenation are read as they are in an assignment of the same
//! concatenation. A braced vector concatenation is
//! one element; braces around a queue operand splice its elements.

use xezim::simulate;

fn lines(src: &str) -> Vec<String> {
    simulate(src, 100)
        .expect("simulate failed")
        .output
        .iter()
        .map(|o| o.message.clone())
        .filter(|l| l.starts_with("T|"))
        .collect()
}

#[test]
fn nested_braces_match_the_assignment() {
    let out = lines(
        r#"
module tb;
  bit [7:0] a = 8'h12, b = 8'h34;
  int q2[$] = {1, 2};
  bit [15:0] wd[$] = {16'h1, {a, b}};
  int qd[$] = {0, {q2, 9}};
  bit [15:0] wa[$];
  int qa[$];
  initial begin
    wa = {16'h1, {a, b}};
    qa = {0, {q2, 9}};
    $display("T|w %0d %h %0d %h", wd.size(), wd[1], wa.size(), wa[1]);
    $display("T|q %p %p", qd, qa);
  end
endmodule
"#,
    );
    assert_eq!(out, ["T|w 2 1234 2 1234", "T|q '{0, 1, 2, 9} '{0, 1, 2, 9}"]);
}

#[test]
fn class_property_braces_match_the_assignment() {
    let out = lines(
        r#"
module tb;
  class C;
    bit [7:0] x = 8'h12, y = 8'h34;
    int a[$] = {1, 2};
    int b[$] = {0, {a, 9}};
    bit [15:0] w[$] = {16'h1, {x, y}};
    static int sa[$] = {3, 4};
    static int sb[$] = {{sa, 5}, 6};
  endclass
  initial begin
    C c = new;
    $display("T|%p %p %0d %h", c.b, C::sb, c.w.size(), c.w[1]);
  end
endmodule
"#,
    );
    assert_eq!(out, ["T|'{0, 1, 2, 9} '{3, 4, 5, 6} 2 1234"]);
}
