//! §6.21, §13.3.1: a local of a static task is one variable, shared by every
//! activation: a thread the call leaves running, and a call another process
//! makes while this one waits, read and write the same variable. Locals of an
//! automatic task, and those declared `automatic`, belong to one activation.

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

#[test]
fn a_thread_that_outlives_the_call_keeps_the_variable() {
    // Each call leaves one thread counting, so a later call counts faster.
    for decl in ["task t;", "task static t;"] {
        let out = lines(&format!(
            r#"
module top;
  reg clk = 0;
  always #5 clk = ~clk;
  reg go = 0;
  {decl}
    integer n;
    begin
      n = 1000;
      fork
        begin wait (go == 1); end
        begin @(posedge clk); while (n > 0) begin n = n - 1; @(posedge clk); end end
      join_any
      $display("T|%0d", n);
    end
  endtask
  initial begin
    repeat (3) begin
      go = 0; @(negedge clk);
      fork begin repeat (10) @(negedge clk); go = 1; end join_none
      t();
    end
    $finish;
  end
endmodule
"#
        ));
        assert_eq!(out, ["T|990", "T|980", "T|970"], "{decl}");
    }
}

#[test]
fn overlapping_calls_share_static_locals_only() {
    let out = lines(
        r#"
module top;
  task leaf; #3; endtask
  task st(input int x); integer n; n = x; #3 $display("T|st %0d", n); endtask
  task via(input int x); integer n; n = x; leaf; $display("T|via %0d", n); endtask
  task automatic au(input int x); integer n; n = x; leaf; $display("T|au %0d", n); endtask
  task ex(input int x); automatic integer n; n = x; leaf; $display("T|ex %0d", n); endtask
  function void fn(input int x);
    integer n;
    n = x;
    fork #2 $display("T|fn %0d", n); join_none
  endfunction
  initial begin
    fork st(1); #1 st(2); join
    fork via(1); #1 via(2); join
    fork au(1); #1 au(2); join
    fork ex(1); #1 ex(2); join
    fn(1); fn(2);
  end
endmodule
"#,
    );
    assert_eq!(
        out,
        [
            "T|st 2", "T|st 2", "T|via 2", "T|via 2", "T|au 1", "T|au 2", "T|ex 1", "T|ex 2",
            "T|fn 2", "T|fn 2",
        ]
    );
}

/// Whatever its type: a handle, string, struct or virtual interface local is
/// one variable too.
#[test]
fn overlapping_calls_share_static_locals_of_every_type() {
    let body = r#"
interface ifc; int v; endinterface
module top;
  class item; int n; function new(int n); this.n = n; endfunction endclass
  typedef int num_t;
  typedef struct { int a; string s; } rec_t;
  typedef enum { E0, E1, E2 } en_t;
  item store[3];
  ifc i1(); ifc i2();
  LIFE
    item h; string s; rec_t r; en_t e; num_t n; virtual ifc v; event ev;
    h = store[x]; s = $sformatf("s%0d", x); r.a = x; r.s = s; n = x;
    e = en_t'(x);
    if (x == 1) v = i1; else v = i2;
    #3 $display("T|%0d %s %0d %s %0d %0d %0d", h.n, s, r.a, r.s, e, n, v.v);
  endtask
  initial begin
    foreach (store[k]) store[k] = new(k);
    i1.v = 1; i2.v = 2;
    fork t(1); #1 t(2); join
  end
endmodule
"#;
    for (life, want) in [
        (
            "task t(input int x);",
            ["T|2 s2 2 s2 2 2 2", "T|2 s2 2 s2 2 2 2"],
        ),
        (
            "task automatic t(input int x);",
            ["T|1 s1 1 s1 1 1 1", "T|2 s2 2 s2 2 2 2"],
        ),
    ] {
        assert_eq!(lines(&body.replace("LIFE", life)), want, "{life}");
    }
}

#[test]
fn same_named_locals_of_two_blocks_stay_apart() {
    for lifetime in ["", "static"] {
        let out = lines(
            &r#"
module top;
  task both;
    fork
      begin : a
        LIFETIME integer i;
        for (i = 0; i < 3; i = i + 1) #10 $display("T|a %0d", i);
      end
      begin
        LIFETIME integer i;
        for (i = 10; i < 13; i = i + 1) #7 $display("T|b %0d", i);
      end
    join
  endtask
  task nested(output integer n);
    LIFETIME integer i;
    begin
      i = 100; n = 4;
      begin LIFETIME integer i, n; i = 5; n = 9; #1; end
      #1 $display("T|nested %0d", i);
    end
  endtask
  integer r;
  initial begin both; nested(r); $display("T|%0d", r); end
endmodule
"#
            .replace("LIFETIME", lifetime),
        );
        assert_eq!(
            out,
            [
                "T|b 10",
                "T|a 0",
                "T|b 11",
                "T|a 1",
                "T|b 12",
                "T|a 2",
                "T|nested 100",
                "T|4",
            ],
            "{lifetime}"
        );
    }
}

#[test]
fn each_instance_has_its_own_variable_and_a_wait_sees_it_change() {
    let out = lines(
        r#"
module sub #(parameter P = 0);
  task t; integer n; n = P; #5 $display("T|%m %0d", n); endtask
  initial t;
endmodule
module top;
  sub #(1) s1();
  sub #(2) s2();
  task w;
    integer n;
    reg done;
    begin
      done = 0; n = 5;
      fork begin #2 n = 6; #2 done = 1; end join_none
      wait (n == 6) $display("T|n %0d", n);
      wait (done) $display("T|done at %0t", $time);
    end
  endtask
  initial begin #10 w; w; end
endmodule
"#,
    );
    assert_eq!(
        out,
        [
            "T|top.s1.t 1",
            "T|top.s2.t 2",
            "T|n 6",
            "T|done at 14",
            "T|n 6",
            "T|done at 18",
        ]
    );
}

#[test]
fn same_named_statics_are_reachable_by_block_path() {
    let out = lines(
        r#"
module top;
  task t;
    begin
      begin : b1 static int c = 5; c++; #1 $display("T|%m %0d", c); end
      begin : b2 static int c = 50; c++; #1 $display("T|%m %0d", c); end
    end
  endtask
  initial begin t; t; $display("T|%0d %0d", t.b1.c, t.b2.c); end
endmodule
"#,
    );
    assert_eq!(
        out,
        [
            "T|top.t.b1 6",
            "T|top.t.b2 51",
            "T|top.t.b1 7",
            "T|top.t.b2 52",
            "T|7 52",
        ]
    );
}

/// §9.3.2, §6.21: a fork block is a scope, so its variable is apart from a
/// same-named one of the task body or of another fork block.
#[test]
fn fork_block_statics_are_apart() {
    let out = lines(
        r#"
module top;
  task body;
    int k;
    k = 1;
    fork int k; begin k = 5; #1; end join
    $display("T|body %0d", k);
  endtask
  task two;
    fork int k; begin k = 5; #3 $display("T|first %0d", k); end join_none
    fork : f int k; begin #1 k = 7; #3 $display("T|second %0d", k); end join_none
    wait fork;
  endtask
  initial begin body; two; $display("T|path %0d", two.f.k); end
endmodule
"#,
    );
    assert_eq!(out, ["T|body 1", "T|first 5", "T|second 7", "T|path 7"]);
}

/// The same in a process: the block's `k` hides the process's, and its path
/// reads its own.
#[test]
fn fork_block_statics_of_a_process_are_apart() {
    let out = lines(
        r#"
module top;
  initial begin
    int k;
    k = 1;
    fork int k; begin k = 5; #1; end join
    $display("T|%0d", k);
    fork : g int k; begin k = 9; #1 $display("T|in %0d", k); end join
    $display("T|%0d %0d", k, g.k);
  end
endmodule
"#,
    );
    assert_eq!(out, ["T|1", "T|in 9", "T|1 9"]);
}
