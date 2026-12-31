// Assertions whose inputs rest for many ticks, and then change one at a time.
// Each prints the ticks at which it fails, so a tick that repeats a result
// it should not have repeated shows as a missing or an extra row.
`timescale 1ns/1ns

module leaf(input logic clk, input logic [3:0] d, input logic en, output logic q);
  assign q = ^d;
  // `d` is part of another variable, and a clocked function reads it.
  i_changed: assert property (@(posedge clk) $changed(d) |-> en)
    else $display("i_%m %0t", $time);
endmodule

module top;
  typedef struct packed { logic p; logic [2:0] n; } in_t;
  logic clk = 0, ck2 = 0, late = 0;
  logic a = 0, b = 0, g = 0, rst = 0;
  logic [7:0] v = 0;
  logic [7:0] m [0:7] = '{default: 8'h00};
  logic [2:0] i = 0;
  logic [99:0] big = 0;
  in_t [1:0] st = 0;
  logic q0, q1;
  int cc;

  leaf u0(.clk, .d(v[3:0]), .en(a), .q(q0));
  leaf u1(.clk, .d({st[1].p, v[6:4]}), .en(b), .q(q1));

  // One kind of read each.
  r_whole:  assert property (@(posedge clk) v != 8'h11) else $display("r_whole %0t", $time);
  r_member: assert property (@(posedge clk) !st[1].p) else $display("r_member %0t", $time);
  r_wide:   assert property (@(posedge clk) !big[70]) else $display("r_wide %0t", $time);
  r_elem:   assert property (@(posedge clk) m[i] == 0) else $display("r_elem %0t", $time);
  r_ante:   assert property (@(posedge clk) a |-> v == 0) else $display("r_ante %0t", $time);
  r_past3:  assert property (@(posedge clk) v == $past(v, 3)) else $display("r_past3 %0t", $time);
  r_gated:  assert property (@(posedge clk) v == $past(v, 1, g)) else $display("r_gated %0t", $time);
  r_rose:   assert property (@(posedge clk) !$rose(a)) else $display("r_rose %0t", $time);
  // Read at `clk`, sampled at a clock that moves in some of its slots only.
  r_other:  assert property (@(posedge clk) $stable(v, @(posedge ck2))) else $display("r_other %0t", $time);
  // Attempts that outlive their tick.
  r_next:   assert property (@(posedge clk) a |=> b) else $display("r_next %0t", $time);
  // A function that no tick evaluates until its operand has changed.
  r_late:   assert property (@(posedge clk) a |-> $past(v, 3) == v) else $display("r_late %0t", $time);
  // A guard, by a variable and by a function.
  r_guard:  assert property (@(posedge clk) disable iff (rst) v != 8'h11) else $display("r_guard %0t", $time);
  r_gpast:  assert property (@(posedge clk) disable iff ($past(rst)) v != 8'h11) else $display("r_gpast %0t", $time);
  // The two actions of a success.
  int passes = 0;
  r_pass:   assert property (@(posedge clk) !a) passes++; else $display("r_pass %0t", $time);
  r_cover:  cover property (@(posedge clk) disable iff (rst) !b);
  r_edge:   assert property (@(edge clk) !st[0].p) else $display("r_edge %0t", $time);
  // At a tick of `ck2` it reads the sample before, and at the next ticks of
  // `clk` the one taken there.
  r_lag:    assert property (@(posedge clk) $past(v, 1, , @(posedge ck2)) != 8'h11) else $display("r_lag %0t", $time);
  sequence sq; @(posedge ck2) a ##1 b; endsequence
  r_trig:   assert property (@(posedge clk) !$past(sq.triggered, 1, , @(posedge ck2))) else $display("r_trig %0t", $time);
  // A function that reads a variable the assertion does not name.
  function automatic logic open(logic [7:0] x); return x[7] || !g; endfunction
  r_call:   assert property (@(posedge clk) open(v)) else $display("r_call %0t", $time);

  always #5 clk = ~clk;
  always #15 ck2 = ~ck2;
  int rises = 0;
  always @(posedge ck2) rises++;

  task rest(int n); repeat (n) @(negedge clk); endtask
  initial begin
    rest(30);
    v = 8'h11; rest(3); v = 8'h00; rest(20);
    st[1].p = 1; rest(2); st[1].p = 0; st[0].p = 1; rest(1); st[0].p = 0; rest(20);
    big[70] = 1; rest(1); big = 0; big[69] = 1; rest(20);
    // The element read does not change, then it does, then the index moves.
    m[3] = 8'h40; rest(5); m[0] = 8'h01; rest(2); m[0] = 8'h00; rest(5);
    i = 3; rest(2); m[3] = 8'h00; rest(5); i = 5; rest(5);
    a = 1; rest(4); v = 8'h22; rest(3); a = 0; b = 1; rest(6);
    g = 1; v = 8'h33; rest(4); g = 0; v = 8'h44; rest(6); b = 0; rest(20);
    {g, a, b} = 7; rest(3); {g, a, b} = 0; rest(20);
    // A pulse between two edges, and a value written and taken back.
    #1 v = 8'h11; #1 v = 8'h44; rest(5);
    rst = 1; v = 8'h11; rest(5); rst = 0; rest(3); v = 8'h00; rest(20);
    force v = 8'h11; rest(2); release v; v = 8'h00; rest(20);
    {g, a, b} = 7; rest(3); {g, a, b} = 0; rest(20);
    v = 8'h05; rest(2); a = 1; rest(4); a = 0; rest(6); v = 8'h00; rest(4); a = 1; rest(3); a = 0; rest(20);
    // Controls while everything rests, in the way of a change and after it.
    $assertoff(0, top.r_whole); rest(4); v = 8'h11; rest(2); $asserton(0, top.r_whole); rest(2);
    v = 8'h00; rest(6); {g, a, b} = 7; rest(3); {g, a, b} = 0; rest(20);
    $assertkill(0, top.r_member); rest(5); $asserton(0, top.r_member); rest(5);
    $assertpasson; rest(5);
    cc = $coverage_control(1, 20, 11, "top"); rest(7);
    cc = $coverage_control(0, 20, 11, "top"); rest(7);
    a = 1'bx; rest(2); a = 0; rest(20);
    $display("IDLE_DONE %0d", passes);
    $finish;
  end
endmodule
