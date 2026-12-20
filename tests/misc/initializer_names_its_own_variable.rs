//! §6.19.6, §12.7.1: a variable is in scope in its own initializer, as in the
//! LRM's `Colors c = c.first;`: in a `for` loop's declaration and in a block
//! of a module's process too. Any other undeclared name is still an error.

use xezim::simulate;

fn lines(src: &str) -> Vec<String> {
    simulate(src, 1000)
        .expect("simulate failed")
        .output
        .iter()
        .map(|o| o.message.clone())
        .filter(|l| l.starts_with("T|"))
        .collect()
}

const COLORS: &str = "typedef enum { red, green, blue, yellow } Colors;";

#[test]
fn an_enum_loop_variable_starts_at_its_first_member() {
    let out = lines(&format!(
        r#"
module top;
  {COLORS}
  function automatic void f();
    for (Colors c = c.first(); c != blue; c = c.next()) $display("T|f %s", c.name());
  endfunction
  initial begin
    automatic Colors d = d.last;
    $display("T|%s", d.name());
    for (Colors c = c.first(); c != yellow; c = c.next()) $display("T|%s", c.name());
    for (Colors c = c.first(), int i = 0; i < c.num(); c = c.next(), i++)
      $display("T|%0d %s", i, c.name());
    f();
  end
endmodule
"#
    ));
    assert_eq!(
        out,
        [
            "T|yellow",
            "T|red",
            "T|green",
            "T|blue",
            "T|0 red",
            "T|1 green",
            "T|2 blue",
            "T|3 yellow",
            "T|f red",
            "T|f green",
        ]
    );
}

#[test]
fn another_undeclared_name_is_still_an_error() {
    for body in [
        "for (int i = j; i < 2; i++) ;",
        "for (int i = 0, int j = i; i < 2; i++) ; for (int i = j; i < 2; i++) ;",
        "for (int i = 0; i < 2; i++) ; $display(i);",
        "automatic int a = b;",
    ] {
        let err = simulate(
            &format!("module top; initial begin {body} end endmodule"),
            10,
        )
        .err()
        .unwrap_or_else(|| panic!("`{body}` was accepted"));
        assert!(err.contains("Undeclared identifier"), "`{body}`: {err}");
    }
}
