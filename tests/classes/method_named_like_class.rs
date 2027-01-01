//! §23.9: a name in a class is looked up in the class's own scope first, so
//! `mon();` in a method of `mon` calls its method `mon`. Only `new` constructs
//! an object (§8.7). The call built a new object of the class and dropped it.

use super::check_output::check;

/// §23.9, §13.3: with and without parentheses, through `this`, in a `fork`, and
/// with `output`, `ref` and default arguments.
#[test]
fn plain_calls_run_the_method() {
    check(
        r#"
module top;
  class mon;
    string nm; int n;
    function new(string s = "built"); nm = s; $display("new %s", s); endfunction
    virtual task mon(int k = 1); n++; $display("mon %s %0d k %0d", nm, n, k); endtask
    task run();
      mon();
      mon;
      mon(2);
      this.mon(3);
      fork mon(4); join
      fork begin mon; end join_none
      wait fork;
    endtask
  endclass
  class get;
    function new(); $display("new get"); endfunction
    task get(input int a, input string s = "d", output int o, ref int r);
      o = a * 2; r += a; $display("get %0d %s", a, s);
    endtask
    task run();
      int o, r = 5;
      get(3, "x", o, r); $display("%0d %0d", o, r);
      get(.a(4), .o(o), .r(r)); $display("%0d %0d", o, r);
    endtask
  endclass
  initial begin
    mon m;
    get g;
    m = new("a");
    m.run();
    m.mon(5);
    $display("calls %0d", m.n);
    g = new;
    g.run();
  end
endmodule
"#,
        &[
            "new a",
            "mon a 1 k 1",
            "mon a 2 k 1",
            "mon a 3 k 2",
            "mon a 4 k 3",
            "mon a 5 k 4",
            "mon a 6 k 1",
            "mon a 7 k 5",
            "calls 7",
            "new get",
            "get 3 x",
            "6 8",
            "get 4 d",
            "8 12",
        ],
    );
}

/// §13.4, §13.4.1: a function used as a value, of 32 and 80 bits, `string` and
/// `real`, one that calls itself, a discarded result and a `void` function.
#[test]
fn functions_give_their_value() {
    check(
        r#"
module top;
  class num;
    int n, built;
    function new(); built++; endfunction
    function int num(int k = 1); n++; return n * 10 + k; endfunction
    task run();
      int r;
      r = num(2); $display("%0d", r);
      r = num() + num(3) * 2; $display("%0d", r);
      if (num(4) > 40) $display("yes");
      r = n > 0 ? num(6) : 0; $display("%0d", r);
      void'(this.num(7));
      $display("%0d %0d", n, built);
    endtask
  endclass
  class wide;
    function bit [79:0] wide(bit [79:0] x); return x + 1; endfunction
    task run(); $display("%h", wide(80'hffff_ffff_ffff)); endtask
  endclass
  class text;
    function string text(int k); return $sformatf("s%0d", k); endfunction
    task run(); string s; s = text(3); $display("%s %s", s, text(4)); endtask
  endclass
  class half;
    function real half(int k); return k * 0.5; endfunction
    task run(); real r; r = half(3); $display("%f %f", r, half(5)); endtask
  endclass
  class fact;
    function int fact(int k); return k <= 1 ? 1 : k * fact(k - 1); endfunction
    function int go(int k); return fact(k); endfunction
  endclass
  class note;
    int n;
    function void note(int k = 0); n++; $display("note %0d %0d", n, k); endfunction
    task run(); note(1); note(); note; fork note(2); join endtask
  endclass
  initial begin
    num a = new;
    wide b = new;
    text c = new;
    half d = new;
    fact e = new;
    note f = new;
    a.run(); b.run(); c.run(); d.run();
    $display("%0d", e.go(5));
    f.run();
  end
endmodule
"#,
        &[
            "12",
            "87",
            "yes",
            "56",
            "6 1",
            "00000001000000000000",
            "s3 s4",
            "1.500000 2.500000",
            "120",
            "note 1 1",
            "note 2 0",
            "note 3 0",
            "note 4 2",
        ],
    );
}

/// §8.10, §8.23, §8.24: a static method by its bare name and as `mon::mon()`,
/// and methods declared `extern`. The out-of-block `mon::mon` is no subroutine
/// of the module, so `mon::twice` is looked up in the class.
#[test]
fn static_and_out_of_block_methods() {
    check(
        r#"
module top;
  class cnt;
    static int c;
    int made;
    function new(); made++; $display("new cnt"); endfunction
    static function int cnt(int k = 1); c += k; return c; endfunction
    static function int two(); int r; r = cnt(2); return r + cnt(3); endfunction
    task run(); void'(cnt()); void'(cnt::cnt(4)); $display("%0d", c); endtask
  endclass
  class mon;
    int n;
    function new(); $display("new mon"); endfunction
    extern virtual task mon();
    extern task run();
    extern static function int twice(int k);
  endclass
  class sum;
    int n;
    extern function int sum(int k);
    extern static function int half(int k);
  endclass
  function int sum::sum(int k); n += k; return n; endfunction
  function int sum::half(int k); return k / 2; endfunction
  task mon::mon(); n++; $display("mon %0d", n); endtask
  task mon::run(); mon(); fork mon(); join mon; endtask
  function int mon::twice(int k); return k * 2; endfunction
  initial begin
    cnt a;
    mon m;
    sum s;
    a = new;
    a.run();
    $display("%0d", cnt::two());
    $display("%0d", cnt::cnt(10));
    m = new;
    m.run();
    m.mon();
    $display("%0d", mon::twice(4));
    s = new;
    void'(s.sum(3));
    $display("%0d %0d", s.sum(4), sum::half(6));
  end
endmodule
"#,
        &[
            "new cnt",
            "5",
            "17",
            "20",
            "new mon",
            "mon 1",
            "mon 2",
            "mon 3",
            "mon 4",
            "8",
            "7 3",
        ],
    );
}

/// §8.13, §8.15, §8.20: a subclass calls the method that has its base's name,
/// inherited, overridden and through `super`, virtual or not.
#[test]
fn super_and_inherited_methods() {
    check(
        r#"
module top;
  class mon;
    string nm; int n;
    function new(string s = "built"); nm = s; $display("new %s", s); endfunction
    virtual task mon(); n++; $display("mon %s %0d", nm, n); endtask
    task run(); mon(); endtask
  endclass
  class plain extends mon;
    function new(); super.new("plain"); endfunction
    task go(); mon(); fork mon(); join mon; this.mon(); super.mon(); endtask
  endclass
  class over extends mon;
    function new(); super.new("over"); endfunction
    virtual task mon(); $display("over"); super.mon(); endtask
    task go(); mon(); super.mon(); run(); endtask
  endclass
  class tick;
    function new(); $display("new tick"); endfunction
    task tick(); $display("base tick"); endtask
    task run(); tick(); endtask
  endclass
  class hide extends tick;
    task tick(); $display("hiding tick"); endtask
    task go(); tick(); super.tick(); run(); endtask
  endclass
  initial begin
    plain p;
    over o;
    hide h;
    p = new; p.go(); p.run();
    o = new; o.go(); o.mon();
    h = new; h.go();
  end
endmodule
"#,
        &[
            "new plain",
            "mon plain 1",
            "mon plain 2",
            "mon plain 3",
            "mon plain 4",
            "mon plain 5",
            "mon plain 6",
            "new over",
            "over",
            "mon over 1",
            "mon over 2",
            "over",
            "mon over 3",
            "over",
            "mon over 4",
            "new tick",
            "hiding tick",
            "base tick",
            "base tick",
        ],
    );
}

/// §8.23, §8.25: in each specialization, in a class that extends one, and in a
/// class declared inside a class.
#[test]
fn parameterized_and_nested_classes() {
    check(
        r#"
module top;
  class mon #(type T = int, int W = 4);
    static int c;
    function new(); $display("new mon %0d", W); endfunction
    virtual task mon(T k); $display("mon %0d %0d %0d", W, $bits(T), k); endtask
    task run(T k); mon(k); fork mon(k); join this.mon(k); endtask
  endclass
  class sub extends mon #(byte, 9);
    task go(); mon(3); super.mon(4); endtask
  endclass
  class sum #(int W = 4);
    static int c;
    static function int sum(int k); c += k * W; return c; endfunction
    static function int two(int k); void'(sum(k)); return sum(k); endfunction
  endclass
  class outer;
    class inner;
      function new(); $display("new inner"); endfunction
      function int inner(int k); return k + 1; endfunction
      function int go(); return inner(5) + this.inner(1); endfunction
    endclass
    inner i;
    function new(); i = new; $display("new outer"); endfunction
    task outer(); $display("outer %0d", i.inner(7)); endtask
    task run(); outer(); $display("%0d", i.go()); endtask
  endclass
  initial begin
    mon m;
    mon #(bit [63:0], 7) q;
    sub s;
    outer o;
    m = new; m.run(1);
    q = new; q.run(2);
    s = new; s.go();
    $display("%0d", sum#(3)::two(1));
    $display("%0d", sum#(5)::sum(2));
    $display("%0d", sum#(3)::c);
    o = new; o.run();
  end
endmodule
"#,
        &[
            "new mon 4",
            "mon 4 32 1",
            "mon 4 32 1",
            "mon 4 32 1",
            "new mon 7",
            "mon 7 64 2",
            "mon 7 64 2",
            "mon 7 64 2",
            "new mon 9",
            "mon 9 8 3",
            "mon 9 8 4",
            "6",
            "10",
            "6",
            "new inner",
            "new outer",
            "outer 8",
            "8",
        ],
    );
}

/// §23.9, §26.3: a class of the same name elsewhere, in the module, in the same
/// package or in another one, doesn't hide the method.
#[test]
fn methods_named_like_another_class() {
    check(
        r#"
package pa;
  class mon; function new(); $display("new pa mon"); endfunction endclass
  class drv;
    int n;
    virtual task mon(); n++; $display("pa drv %0d", n); endtask
    task run(); mon(); fork mon(); join endtask
  endclass
endpackage
package pb;
  class mon;
    int n;
    function new(); $display("new pb mon"); endfunction
    virtual task mon(); n++; $display("pb mon %0d", n); endtask
    task run(); mon(); fork mon(); join mon; endtask
  endclass
  class ext extends mon; task go(); mon(); endtask endclass
endpackage
module top;
  class size; function new(); $display("new size"); endfunction endclass
  class env;
    function int size(int x); return x + 1; endfunction
    task run(); $display("%0d", size(4)); endtask
  endclass
  initial begin
    pa::mon a;
    pa::drv d;
    pb::mon b;
    pb::ext x;
    size s;
    env e;
    a = new; b = new; b.run(); b.mon();
    d = new; d.run();
    x = new; x.go();
    s = new; e = new; e.run();
  end
endmodule
"#,
        &[
            "new pa mon",
            "new pb mon",
            "pb mon 1",
            "pb mon 2",
            "pb mon 3",
            "pb mon 4",
            "pa drv 1",
            "pa drv 2",
            "new pb mon",
            "pb mon 1",
            "new size",
            "5",
        ],
    );
}

/// §13.3, §9.3.2, §9.6.3: the task suspends its caller, runs in a `fork` and ends
/// with `disable fork`.
#[test]
fn tasks_that_wait() {
    check(
        r#"
module top;
  bit clk;
  always #5 clk = !clk;
  class mon;
    int n;
    function new(); $display("new mon"); endfunction
    virtual task mon(); #3; n++; @(posedge clk); $display("mon %0d at %0t", n, $time); endtask
    task run(); mon(); mon; this.mon(); fork mon(); join $display("done %0t", $time); endtask
  endclass
  class watch;
    int n;
    function new(); $display("new watch"); endfunction
    task watch(); forever begin @(posedge clk); n++; end endtask
    task run(); fork watch(); join_none #42; disable fork; #20; $display("%0d at %0t", n, $time); endtask
  endclass
  class slow extends mon;
    virtual task mon(); super.mon(); #2 $display("slow %0t", $time); endtask
    task go(); mon(); fork mon(); join endtask
  endclass
  initial begin
    mon m;
    watch w;
    slow s;
    m = new; m.run();
    w = new; w.run();
    s = new; s.go();
    $finish;
  end
endmodule
"#,
        &[
            "new mon",
            "mon 1 at 5",
            "mon 2 at 15",
            "mon 3 at 25",
            "mon 4 at 35",
            "done 35",
            "new watch",
            "4 at 97",
            "new mon",
            "mon 1 at 105",
            "slow 107",
            "mon 2 at 115",
            "slow 117",
        ],
    );
}

/// §8.7, §8.8, §6.18: a declaration, a typed constructor, a type argument and a
/// `$cast` in the same class still mean the class.
#[test]
fn the_name_stays_a_type() {
    check(
        r#"
module top;
  class maker #(type T = int);
    static function T make(string s); T t = new(s); return t; endfunction
  endclass
  class mon;
    typedef maker #(mon) type_id;
    string nm; int n;
    function new(string s = "built"); nm = s; $display("new %s", s); endfunction
    mon next;
    mon q[$];
    virtual task mon(); n++; $display("mon %s %0d", nm, n); endtask
    task run();
      mon x;
      mon y = new("y");
      x = new; x.mon();
      x = mon::new("typed"); x.mon();
      mon();
      next = new("next"); next.mon();
      q.push_back(y); q[0].mon();
      x = type_id::make("made"); x.mon();
      if ($cast(x, this)) x.mon();
      mon();
    endtask
  endclass
  initial begin
    mon m;
    m = new("a");
    m.run();
    m = mon::type_id::make("z");
    m.mon();
  end
endmodule
"#,
        &[
            "new a",
            "new y",
            "new built",
            "mon built 1",
            "new typed",
            "mon typed 1",
            "mon a 1",
            "new next",
            "mon next 1",
            "mon y 1",
            "new made",
            "mon made 1",
            "mon a 2",
            "mon a 3",
            "new z",
            "mon z 1",
        ],
    );
}

/// §23.9, §26.3, §19.3: a function or task of a module or package that shares its
/// name with a class of another package, and a method that shares it with a
/// covergroup or an interface class.
#[test]
fn subroutines_named_like_a_package_class() {
    check(
        r#"
package p;
  class twice; function new(); $display("new twice"); endfunction endclass
  class show; function new(); $display("new show"); endfunction endclass
endpackage
package q;
  function automatic int twice(int k); return k * 2; endfunction
  function automatic int four(int k); return twice(twice(k)); endfunction
endpackage
module top;
  function automatic int twice(int k); return k * 20; endfunction
  task show(); $display("show"); endtask
  covergroup cov with function sample(int x); coverpoint x; endgroup
  class user;
    int n;
    task cov(); n++; $display("cov %0d", n); endtask
    task run(); show(); $display("%0d", twice(4)); cov(); fork cov(); join cov; endtask
  endclass
  interface class act; pure virtual function int act(int k); endclass
  class impl implements act;
    virtual function int act(int k); return k + 1; endfunction
    task run(); $display("%0d", act(5)); endtask
  endclass
  initial begin
    p::twice t;
    p::show s;
    user u;
    impl i;
    t = new; s = new;
    show();
    fork show(); join
    $display("%0d", twice(3));
    $display("%0d %0d", q::twice(3), q::four(3));
    u = new; u.run();
    i = new; i.run();
  end
endmodule
"#,
        &[
            "new twice",
            "new show",
            "show",
            "show",
            "60",
            "6 12",
            "show",
            "80",
            "cov 1",
            "cov 2",
            "cov 3",
            "6",
        ],
    );
}

/// §8.23: the prefix of a static call names the class, also in a caller that
/// waits, with a module function or a method of the same name.
#[test]
fn a_class_prefix_is_no_call() {
    check(
        r#"
package p;
  class acc;
    static int c;
    int n;
    function new(); $display("new acc"); endfunction
    static task slow(int k); #2; c += k; $display("slow %0d", c); endtask
    static task quick(int k); c += k; $display("quick %0d", c); endtask
    static function int get(int k); c += k; return c; endfunction
    task run();
      acc::quick(1); $display("get %0d", acc::get(2)); void'(acc::get(3));
      acc::slow(4); fork acc::slow(5); join
      fork acc::quick(6); join
    endtask
  endclass
  class own;
    static int c;
    function void own(int k = 7); $display("method own %0d", k); endfunction
    static task slow(int k); #1; c += k; $display("own slow %0d", c); endtask
    static task quick(int k); c += k; $display("own quick %0d", c); endtask
    task run();
      own::slow(1); own::quick(2);
      fork own::quick(3); join
      fork begin own::slow(4); end join
      own(5);
    endtask
  endclass
endpackage
module top;
  function automatic int acc(int k); $display("module acc %0d", k); return k; endfunction
  initial begin
    p::acc o;
    p::own w;
    o = new;
    o.run();
    p::acc::slow(7);
    p::acc::quick(8);
    w = new;
    w.run();
    $display("%0d", acc(9));
  end
endmodule
"#,
        &[
            "new acc",
            "quick 1",
            "get 3",
            "slow 10",
            "slow 15",
            "quick 21",
            "slow 28",
            "quick 36",
            "own slow 1",
            "own quick 3",
            "own quick 6",
            "own slow 10",
            "method own 5",
            "module acc 9",
            "9",
        ],
    );
}

/// §8.7, §18.5.12, §18.6.2: called in the constructor itself, often enough to be
/// compiled, and from a constraint and `post_randomize`.
#[test]
fn calls_from_constructors_loops_and_constraints() {
    check(
        r#"
module top;
  class acc;
    int n, made;
    function new(); made++; void'(acc(5)); endfunction
    function int acc(int k); n += k; return n; endfunction
    function int loop(int c); int r; for (int i = 0; i < c; i++) r ^= acc(i); return r; endfunction
    task slow(int c); for (int i = 0; i < c; i++) begin void'(acc(1)); if (i % 50 == 0) #1; end endtask
  endclass
  class pkt;
    rand bit [7:0] a;
    int sum;
    constraint c { a == lim(3); }
    function int lim(int k); return k + pkt(k); endfunction
    function int pkt(int k); return k * 2; endfunction
    function void post_randomize(); sum = pkt(a); endfunction
    task run(); if (!randomize()) $display("failed"); $display("%0d %0d", a, sum); endtask
  endclass
  initial begin
    acc m;
    pkt p;
    int r;
    m = new;
    r = m.loop(200); $display("%0d %0d", r, m.n);
    m.slow(200); $display("%0d", m.n);
    repeat (60) r = m.loop(3);
    $display("%0d %0d %0d", r, m.n, m.made);
    p = new; p.run();
  end
endmodule
"#,
        &[
            "28000 19905",
            "20105",
            "20284 20285 1",
            "9 18",
        ],
    );
}

/// §23.9, §8.3: each instance has its own class `mon`, here in a module, an
/// interface and a generate block below the top.
#[test]
fn classes_of_an_instance() {
    check(
        r#"
module sub #(int D = 0);
  class mon;
    int n;
    function new(string s = "built"); $display("new %s", s); endfunction
    extern virtual task mon(int k = 1);
    task slow(); #1 mon(2); fork mon(3); join this.mon(4); mon::mon(5); endtask
    task run(); mon(); mon; slow(); endtask
  endclass
  task mon::mon(int k = 1); n += k; $display("mon %0d: %0d", D, n); endtask
  class der extends mon;
    function new(); super.new("der"); endfunction
    task run(); mon(6); super.mon(7); #1 mon(8); endtask
  endclass
  initial begin
    mon m;
    der d;
    #D m = new("a"); m.run();
    d = new; d.run();
  end
endmodule
interface ifc;
  if (1) begin : g
    class get;
      rand bit [7:0] a;
      int v = get(5);
      constraint c { a == get(3); }
      function new(int k = 9); $display("new %0d", k); endfunction
      function int get(int k); return k * 2; endfunction
      function void show(int k = get(6)); $display("%0d %0d %0d %0d", a, v, get(4), k); endfunction
      function void post_randomize(); show(); endfunction
    endclass
    initial begin
      get o;
      #200 o = new(1);
      void'(o.randomize() with { a > get(1); });
      $display("%0d", o.randomize() with { a < get(1); });
    end
  end
endinterface
module top;
  sub u();
  sub #(100) v();
  ifc i();
endmodule
"#,
        &[
            "new a",
            "mon 0: 1",
            "mon 0: 2",
            "mon 0: 4",
            "mon 0: 7",
            "mon 0: 11",
            "mon 0: 16",
            "new der",
            "mon 0: 6",
            "mon 0: 13",
            "mon 0: 21",
            "new a",
            "mon 100: 1",
            "mon 100: 2",
            "mon 100: 4",
            "mon 100: 7",
            "mon 100: 11",
            "mon 100: 16",
            "new der",
            "mon 100: 6",
            "mon 100: 13",
            "mon 100: 21",
            "new 1",
            "6 10 8 12",
            "0",
        ],
    );
}

/// §8.23: before `::` stands the class, also where its own method has the name.
#[test]
fn same_named_classes_of_two_packages() {
    check(
        r#"
package q;
  class acc; int z; endclass
endpackage
package p;
  class acc;
    static int c;
    function void acc(int k = 7); c++; $display("acc %0d", k); endfunction
    static function void show(int k = 7); $display("show %0d", k); endfunction
    static task slow(int k); #1 $display("slow %0d %0d", k, c); endtask
    static function int get(int k = 7); return k; endfunction
    task run();
      acc::show(1); acc(2); this.acc(3);
      $display("%0d", acc::get(4));
      acc::slow(5); fork acc::slow(6); join
      acc::c = 9; $display("%0d", acc::c);
    endtask
  endclass
  class box;
    p::acc acc = new;
    function int get(int k); return acc.get(k); endfunction
    function void run(int k = acc.get(10)); acc.acc(k); endfunction
  endclass
endpackage
module top;
  initial begin
    p::acc o;
    p::box b;
    o = new; o.run(); p::acc::show(8);
    b = new; b.run(); $display("%0d", b.get(11));
  end
endmodule
"#,
        &[
            "show 1",
            "acc 2",
            "acc 3",
            "4",
            "slow 5 2",
            "slow 6 2",
            "9",
            "show 8",
            "acc 10",
            "11",
        ],
    );
}

/// §8.23: as `a_class_prefix_is_no_call`, in an instance and with a class of
/// `$unit`: `acc::slow(1)` calls no method or function `acc`.
#[test]
fn a_class_prefix_in_an_instance_is_no_call() {
    check(
        r#"
package p;
  class acc;
    static int c;
    static task slow(int k); #2; c += k; $display("slow %0d", c); endtask
  endclass
endpackage
class uni;
  static int c;
  function void uni(int k = 7); $display("method uni %0d", k); endfunction
  static task slow(int k); #2; c += k; $display("uni slow %0d", c); endtask
  task run(); uni::slow(1); fork uni::slow(1); join endtask
endclass
module sub;
  import p::*;
  class oth;
    function void uni(int k = 7); $display("oth uni %0d", k); endfunction
    function void acc(int k = 7); $display("oth acc %0d", k); endfunction
    task run();
      acc::slow(1); fork acc::slow(2); join
      uni::slow(3); fork uni::slow(3); join
      uni(5);
    endtask
  endclass
  initial begin
    oth o;
    uni w;
    w = new; w.run();
    o = new; o.run();
    acc::slow(3); fork acc::slow(5); join
    uni::slow(4);
  end
endmodule
module top;
  function automatic int acc(int k = 6); $display("top acc %0d", k); return k; endfunction
  sub u();
endmodule
"#,
        &[
            "uni slow 1",
            "uni slow 2",
            "slow 1",
            "slow 3",
            "uni slow 5",
            "uni slow 8",
            "oth uni 5",
            "slow 6",
            "slow 11",
            "uni slow 12",
        ],
    );
}

/// §8.3, §23.9: in an initializer and in a default, a member of the class and
/// an earlier formal hide an instance of the parent that has their name.
#[test]
fn members_and_formals_hide_instances_of_the_parent() {
    check(
        r#"
module sub;
  class cfg_t; int depth = 7; endclass
  class c;
    cfg_t cfg = new;
    int d = cfg.depth;
    function void show(cfg_t q, int k = q.depth, int m = cfg.depth);
      $display("%0d %0d %0d", d, k, m);
    endfunction
  endclass
  initial begin c o; cfg_t x; x = new; x.depth = 9; o = new; o.show(x); end
endmodule
module other; int depth = 3; endmodule
module mid; other cfg(); other q(); sub u(); endmodule
module top; mid m(); endmodule
"#,
        &["7 9 7"],
    );
}
