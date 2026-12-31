// Guards whose result is remembered (§16.12): of an array each element
// counts, an unknown value cancels nothing, and a block's own default
// (§16.15) is looked at as its own expression asks for, not as the module's.
`timescale 1ns/1ns
module top;
  logic clk = 0, a = 0, rb = 0;
  struct packed { logic p; logic q; logic r; } s = '0;
  logic few [0:3] = '{default: 0};
  logic [1:0] at = 2;
  function automatic logic on(logic x); return x; endfunction

`define CHECK(name, guard) \
  name: assert property (@(posedge clk) guard a |-> ##3 1) \
    $display("%s %0t pass", `"name`", $time); else $display("%s %0t fail", `"name`", $time);

  `CHECK(g_array, disable iff (few[at]))
  `CHECK(g_unknown, disable iff (s.p))
  // A guard with a call is looked at in every pass; the block's is not, and
  // both of its assertions are the block's.
  default disable iff (on(s.q));
  `CHECK(g_module, )
  if (1) begin : late
    `CHECK(g_early, )
    default disable iff (rb);
    `CHECK(g_late, )
  end
  if (1) begin : member
    `CHECK(g_member, )
    default disable iff (s.r);
  end

  always #5 clk = ~clk;
  // An attempt at 15, 65, 115 ...; its pass comes three ticks later unless
  // the change between two edges cancels it.
  task automatic attempt(input int k);
    @(negedge clk) a = 1;
    @(negedge clk) a = 0;
    #7;
    case (k)
      1: few[2] = 1;
      2: s.p = 1'bx;
      3: s.p = 1;
      4: s.q = 1;
      5: rb = 1;
      6: s.r = 1;
      7: few[1] = 1;
      default: ;
    endcase
    #1 s = '0; rb = 0; few = '{default: 0};
    repeat (3) @(negedge clk);
  endtask
  initial begin
    for (int k = 0; k < 9; k++) attempt(k);
    $display("GUARD_VALUES_DONE");
    $finish;
  end
endmodule
