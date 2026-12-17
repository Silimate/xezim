//! §18.5.4, §18.13, §18.14 (#1528 follow-up): after `srandom()` or
//! `set_randstate()` on an object, its `randomize()` repeats the values it
//! drew after the same seed or state. That holds for a `dist` constraint,
//! whose item schedule is dealt from the object's stream and starts over with
//! it, and for a nested object randomized as part of the outer object, which
//! draws from the outer object's stream when it has none of its own. The
//! reference simulator repeats every form here.

fn lines(src: &str) -> Vec<String> {
    xezim::simulate(src, 100_000)
        .unwrap()
        .output
        .iter()
        .map(|entry| entry.message.clone())
        .collect()
}

#[test]
fn reseeding_repeats_dist_and_nested_object_draws() {
    let out = lines(
        r#"
class c_dist;
  rand bit [7:0] v;
  constraint k { v dist { [0:9] := 1, [10:255] :/ 1 }; }
endclass
class c_inner;
  rand bit [7:0] x;
endclass
class c_nest;
  rand c_inner in;
  rand bit [7:0] y;
  function new; in = new; endfunction
endclass
module t;
  c_dist d = new, d2 = new;
  c_nest n = new, n2 = new;
  int a[3][6], b[3][6], junk;
  initial begin
    for (int r = 0; r < 3; r++) begin
      d.srandom(5);
      n.srandom(6);
      for (int i = 0; i < 6; i++) begin
        void'(d.randomize());
        void'(n.randomize());
        a[r][i] = d.v;
        b[r][i] = {n.in.x, n.y};
      end
      junk = $urandom;
      void'(d2.randomize());
      void'(n2.randomize());
    end
    $display("dist %0d", a[0] == a[1] && a[1] == a[2]);
    $display("nested %0d", b[0] == b[1] && b[1] == b[2]);
  end
endmodule
"#,
    );
    assert_eq!(out, ["dist 1", "nested 1"]);
}

#[test]
fn set_randstate_repeats_dist_draws() {
    let out = lines(
        r#"
class C;
  rand bit [7:0] v;
  rand bit [3:0] w;
  constraint k { v dist { [0:9] := 1, [10:255] :/ 1 }; w < 12; }
endclass
module t;
  C c = new, o = new;
  string st;
  int a[6], b[6], junk;
  initial begin
    void'(c.randomize());
    st = c.get_randstate();
    for (int i = 0; i < 6; i++) begin void'(c.randomize()); a[i] = {c.v, c.w}; end
    junk = $urandom;
    void'(o.randomize());
    c.set_randstate(st);
    for (int i = 0; i < 6; i++) begin void'(c.randomize()); b[i] = {c.v, c.w}; end
    $display("randstate %0d", a == b);
  end
endmodule
"#,
    );
    assert_eq!(out, ["randstate 1"]);
}

/// §18.13.4, §18.14 (#2105): `get_randstate()` returns a copy of the
/// object's state, so taking it changes nothing the object draws next, and
/// `set_randstate()` with it replays the same draws on another object
/// (§18.13.5), a `dist` constraint's unfinished schedule included.
/// Verilator 5.046 prints the same.
#[test]
fn get_randstate_keeps_and_replays_unfinished_dist_draws() {
    let out = lines(
        r#"
class C;
  rand bit [7:0] v;
  constraint k { v dist { [0:9] := 1, [10:255] :/ 1 }; }
endclass
module t;
  C c = new, control = new, replay = new;
  string state, again;
  int diff_c = 0, diff_r = 0;
  initial begin
    c.srandom(71); control.srandom(71);
    void'(c.randomize()); void'(control.randomize());
    state = c.get_randstate(); again = c.get_randstate();
    replay.set_randstate(state);
    for (int i = 0; i < 24; i++) begin
      void'(c.randomize()); void'(control.randomize()); void'(replay.randomize());
      if (c.v != control.v) diff_c++;
      if (replay.v != control.v) diff_r++;
    end
    $display("same %0d c %0d replay %0d", state == again, diff_c, diff_r);
  end
endmodule
"#,
    );
    assert_eq!(out, ["same 1 c 0 replay 0"]);
}

/// §18.13.4 (#2105): taking the state of an object that has no stream of
/// its own draws nothing and gives it none, so the object's next
/// `randomize()` and the next `$urandom` are those of a run without it.
#[test]
fn get_randstate_on_an_unseeded_object_draws_nothing() {
    let src = r#"
class P; rand bit [15:0] v; endclass
module t;
  P p = new;
  string s;
  initial begin
    OBSERVE
    void'(p.randomize());
    $display("p.v=%0d $urandom=%0d", p.v, $urandom);
  end
endmodule
"#;
    let plain = lines(&src.replace("OBSERVE", ""));
    let observed = lines(&src.replace("OBSERVE", "s = p.get_randstate();"));
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert_eq!(observed, plain);
}

/// §18.13.5: a state string is input. A `dist` schedule in it that names an
/// item the constraint's weights do not have is dealt afresh.
#[test]
fn set_randstate_rebuilds_a_schedule_naming_no_live_item() {
    let out = lines(
        r#"
class C;
  rand bit [7:0] v;
  constraint k { v dist { [0:9] := 1, [10:255] :/ 1 }; }
endclass
module t;
  C c = new;
  string st;
  int i, j;
  initial begin
    void'(c.randomize());
    st = c.get_randstate();
    // Point the saved schedule at items 7 and 8 of a two-item dist.
    i = 0;
    while (i + 1 < st.len() && st.substr(i, i + 1) != "[[") i++;
    j = i + 2;
    while (j < st.len() && st.getc(j) != ",") j++;
    c.set_randstate({st.substr(0, j - 1), ",[7,8],0]]}"});
    repeat (4) void'(c.randomize());
    $display("found %0d dealt", j < st.len());
  end
endmodule
"#,
    );
    assert_eq!(out, ["found 1 dealt"]);
}
