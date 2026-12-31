// Stores to an element of a packed array from functions, tasks and methods
// that run often enough to be compiled. Each of the 60 rounds compares the
// whole array with a model that keeps the bytes in unpacked arrays, or with the
// same store in the `initial` block.
interface bus_if;
  logic [3:0][7:0] data;
endinterface

package store_pkg;
  bit [3:0][7:0] shared;
  function automatic void put(bit [1:0] i, bit [7:0] v);
    shared[i] = v;
  endfunction
endpackage

module child (
    input logic [1:0] i,
    input logic [7:0] v
);
  logic [3:0][7:0] data;
  function automatic void put();
    data[i] = v;
  endfunction
endmodule

module top;
  import store_pkg::*;
  bit [3:0][7:0] two, fixed, part, meth, looped, filled;
  logic [0:3][7:0] up;
  logic [6:3][7:0] off;
  logic [1:0][3:0][7:0] deep;
  logic [3:0][7:0] sum, via_task, kept, same;
  bit [31:0] vector;
  typedef logic [7:0] byte_t;
  byte_t [3:0] named, by_task;
  bit [3:0][7:0] by_args, meth_args;
  logic [3:0][7:0] range, stack[2], high, low, actual;
  logic [1:0][3:0][7:0] rows;
  logic [1:0] i;
  logic [7:0] v;
  bus_if bus ();
  virtual bus_if vif = bus;
  child sub (.*);
  // By form: 0 two .. 14 child, 15 bus, 16 filled .. 23 by_task, 24 by_args,
  // 25 meth_args.
  int wrong[26];
  logic [7:0] m[4], md[2][4], ms[4], mf[4], mp[4], mn[4];
  logic [3:0][7:0] want_range;

  function automatic void put_two();
    two[i] = v;
  endfunction
  function automatic void put_fixed();
    fixed[2] = v;
  endfunction
  function automatic void put_part(logic [1:0] n);
    part[n][6:3] = v[3:0];
  endfunction
  function automatic void put_up();
    up[i] = v;
  endfunction
  function automatic void put_off();
    off[i+3] = v;
  endfunction
  function automatic void put_deep(bit d);
    deep[d][i] = v;
  endfunction
  function automatic void put_sum();
    sum[i] += v;
  endfunction
  function automatic void put_bus();
    bus.data[i] = v;
  endfunction
  function automatic void put_bit();
    vector[{i, 3'd5}] = v[0];
  endfunction
  function automatic void put_loop();
    for (int k = 0; k < 4; k++) looped[k] = v + 8'(k);
  endfunction
  // The local array has the name of a signal with other ranges.
  function automatic logic [15:0] put_same();
    logic [1:0][7:0] off;
    off = '0;
    off[i[0]] = v;
    same[i] = off[i[0]];
    return off;
  endfunction
  // An index with x bits, or outside the range, writes nothing (§7.4.6).
  function automatic void put_none(logic [2:0] n);
    kept[n] = 8'hff;
  endfunction
  // Index and value are arguments, wider than the element and its index.
  function automatic void put_args(logic [7:0] n, logic [63:0] x);
    by_args[n] = x;
  endfunction
  function automatic void put_named();
    named[i] = v;
  endfunction
  function automatic void put_range();
    range[2:1] = {v, ~v};
  endfunction
  function automatic void put_stack();
    stack[1][i] = v;
  endfunction
  function automatic void put_row(bit d);
    rows[d] = {4{v}};
  endfunction
  function automatic void put_pair();
    {high[i], low[i]} = {v, ~v};
  endfunction
  function automatic void give(output logic [7:0] o);
    o = v;
  endfunction
  function automatic void put_actual();
    give(actual[i]);
  endfunction
  task automatic put_task();
    via_task[i] = v;
  endtask

  class writer;
    virtual bus_if h;
    function void put();
      meth[i] = v;
    endfunction
    function void put_vif();
      h.data[i] = v;
    endfunction
    function void put_args(logic [7:0] n, logic [63:0] x);
      meth_args[n] = x;
    endfunction
    task put_by_task();
      by_task[i] = v;
    endtask
    function void fill();
      for (int k = 0; k < 4; k++) filled[k] = v - 8'(k);
    endfunction
  endclass
  writer w = new;

  function automatic bit same_bytes(logic [31:0] got, logic [7:0] want[4]);
    for (int k = 0; k < 4; k++) if (got[8*k+:8] !== want[k]) return 0;
    return 1;
  endfunction

  initial begin
    logic [15:0] pair;
    m = '{default: 0};
    ms = '{default: 0};
    mf = '{default: 0};
    mp = '{default: 0};
    mn = '{default: 0};
    named = 0;
    by_task = 0;
    range = 0;
    want_range = 0;
    stack = '{default: 0};
    high = 0;
    low = 0;
    actual = 0;
    rows = 0;
    md = '{default: '{default: 0}};
    up = 0;
    off = 0;
    deep = 0;
    sum = 0;
    via_task = 0;
    kept = 32'h0a0b0c0d;
    same = 0;
    bus.data = 0;
    sub.data = 0;
    w.h = vif;
    for (int n = 0; n < 60; n++) begin
      i = 2'(n * 3 + n / 7);
      v = 8'(n * 37 + 11);
      #1;
      m[i] = v;
      ms[i] += v;
      mf[2] = v;
      mp[i][6:3] = v[3:0];
      md[n[2]][i] = v;
      mn[i] = ~v;
      want_range[2:1] = {v, ~v};
      put_two();
      put_fixed();
      put_part(i);
      put_up();
      put_off();
      put_deep(n[2]);
      put_sum();
      put_bit();
      put_loop();
      pair = put_same();
      put_none(3'd5);
      put_none(3'b0x1);
      put_task();
      w.put();
      w.fill();
      put_named();
      put_range();
      put_stack();
      put_row(n[0]);
      put_pair();
      put_actual();
      w.put_by_task();
      put_args(8'(i), {56'hffffff_ffffffff, v});
      w.put_args(8'(i), {56'hffffff_ffffffff, v});
      put(i, v);
      sub.put();
      if (n[0]) put_bus();
      else w.put_vif();
      #1;
      wrong[0] += int'(!same_bytes(two, m));
      wrong[1] += int'(!same_bytes(fixed, mf));
      wrong[2] += int'(!same_bytes(part, mp));
      wrong[3] += int'(!same_bytes({<<8{up}}, m));
      wrong[4] += int'(!same_bytes(off, m));
      wrong[5] += int'(!same_bytes(deep[0], md[0]) || !same_bytes(deep[1], md[1]));
      wrong[6] += int'(!same_bytes(sum, ms));
      wrong[7] += int'(vector[{i, 3'd5}] !== v[0]);
      wrong[8] += int'(looped !== {8'(v + 3), 8'(v + 2), 8'(v + 1), v});
      wrong[9] += int'(!same_bytes(same, m) || pair !== (i[0] ? {v, 8'h0} : {8'h0, v}));
      wrong[10] += int'(kept !== 32'h0a0b0c0d);
      wrong[11] += int'(!same_bytes(via_task, m));
      wrong[12] += int'(!same_bytes(meth, m));
      wrong[13] += int'(!same_bytes(shared, m));
      wrong[14] += int'(!same_bytes(sub.data, m));
      wrong[15] += int'(!same_bytes(bus.data, m));
      wrong[16] += int'(filled !== {8'(v - 3), 8'(v - 2), 8'(v - 1), v});
      wrong[17] += int'(!same_bytes(named, m));
      wrong[18] += int'(range !== want_range);
      wrong[19] += int'(!same_bytes(stack[1], m) || stack[0] !== 0);
      wrong[20] += int'(rows[n[0]] !== {4{v}} || rows[!n[0]] !== (n == 0 ? 32'h0 : {4{8'(v - 37)}}));
      wrong[21] += int'(!same_bytes(high, m) || !same_bytes(low, mn));
      wrong[22] += int'(!same_bytes(actual, m));
      wrong[23] += int'(!same_bytes(by_task, m));
      wrong[24] += int'(!same_bytes(by_args, m));
      wrong[25] += int'(!same_bytes(meth_args, m));
    end
    foreach (wrong[k]) if (wrong[k] != 0) $display("form %0d: %0d of 60 wrong", k, wrong[k]);
    $display("last %h %h %h %h", two, up, off, bus.data);
    $display("PACKED_ELEMENT_STORES_DONE");
  end
endmodule
