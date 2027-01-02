// §7.4.1, §11.6.1, §11.8.1: a select of a class property is an operand of its
// own width and sign, whichever name reaches the property. Each operator gets
// two selects and, for the expected value, two variables of the same type.
// `selects` and `rest` read other properties of a class with parameters;
// `elements` reads elements of nested unpacked arrays and queues.
typedef logic signed [7:0] sbyte_t;

interface bus_if;
  logic [7:0] data;
  logic [8:1] shifted;
  logic [3:0][7:0] rows;
  logic [7:0] mem[4];
  logic signed [7:0] smem[4];
  sbyte_t [3:0] srows;
endinterface

// The braces make the operands self-determined.
`define OPERANDS(NAME, T, A, B) \
    function int NAME(int a, int b, logic [31:0] flat); \
      T x, y; string s, e; int n; \
      x = flat[a*8+:8]; y = flat[b*8+:8]; n = 0; \
      for (int i = 0; i < 1; i++) begin \
        if ({A} !== {x} || {B} !== {y}) n++; \
        if ({A + B} !== {x + y}) n++; \
        if ({(A + B) >> 1} !== {(x + y) >> 1}) n++; \
        if ({(A - B) >>> 1} !== {(x - y) >>> 1}) n++; \
        if ({(A << 3) >> 3} !== {(x << 3) >> 3}) n++; \
        if ({(a == 2) ? A : B} !== {(a == 2) ? x : y}) n++; \
        if ({A, B} !== {x, y}) n++; \
        if ({2{A}} !== {2{x}}) n++; \
        if ({~A} !== {~x}) n++; \
        if ({(A + B) / 3} !== {(x + y) / 3}) n++; \
        if ((A == B) !== (x == y)) n++; \
        if ((A < B) !== (x < y)) n++; \
        if ((A + B == 9'h1) !== (x + y == 9'h1)) n++; \
        if (((A & B) != 0) !== ((x & y) != 0)) n++; \
        if (^(A + B) !== ^(x + y)) n++; \
        if ($countones(A - B) !== $countones(8'(x - y))) n++; \
        if (($signed(A) < $signed(B)) !== ($signed(x) < $signed(y))) n++; \
        s = $sformatf("%h %b %0d %h", A + B, A, {A}, {A, B}); \
        e = $sformatf("%h %b %0d %h", x + y, x, {x}, {x, y}); \
        if (s != e) n++; \
      end \
      return n; \
    endfunction

// §7.4.3: a part-select of a packed array takes whole rows.
`define RUNS(NAME, P) \
    function int NAME(int a, int b, logic [31:0] flat); \
      logic [15:0] x, y; int n; \
      a = a % 3; x = flat[a*8+:16]; y = flat[(2-a)*8+:16]; n = 0; \
      for (int i = 0; i < 1; i++) begin \
        if ({P v[a+:2] + P v[2:1]} !== {16'(x + flat[23:8])}) n++; \
        if ({P v[a+1-:2], P v[3-:2]} !== {x, flat[31:16]}) n++; \
        if ({P z[a+1+:2] >> 3} !== {x >> 3}) n++; \
        if ({P up[a+:2], P up[1:2]} !== {y, flat[23:8]}) n++; \
        if ({P t[1][a+:2], P t[0][2:1]} !== {x, flat[23:8]}) n++; \
        if ({P q[1][a+:2], P un[b/2][2:1]} !== {x, flat[23:8]}) n++; \
        if ({P vif.rows[a+:2], P vif.rows[2:1]} !== {x, flat[23:8]}) n++; \
      end \
      return n; \
    endfunction

`define PROPS \
    virtual bus_if vif; logic [3:0][7:0] v; logic [4:1][8:1] z; bit [3:0][7:0] tw; \
    logic signed [3:0][7:0] sg; logic [1:0][3:0][7:0] t; us_t u; ps_t p; logic [7:0] x1[4]; \
    logic [3:0][7:0] un[2]; logic [3:0][7:0] q[$]; logic [0:3][0:7] up; logic signed [7:0] s1[4];

// Through one name: `this.`, none, or another handle.
`define PATH(NAME, P) \
    `OPERANDS(rows_``NAME, logic [7:0], P v[a], P v[b]) \
    `OPERANDS(shifted_``NAME, logic [7:0], P z[a+1], P z[b+1]) \
    `OPERANDS(two_state_``NAME, bit [7:0], P tw[a], P tw[b]) \
    `OPERANDS(signed_``NAME, logic [7:0], P sg[a], P sg[b]) \
    `OPERANDS(deep_``NAME, logic [7:0], P t[1][a], P t[0][b]) \
    `OPERANDS(member_``NAME, logic [7:0], P u.r[a], P p.r[b]) \
    `OPERANDS(mixed_``NAME, logic [7:0], P x1[a], P v[b]) \
    `OPERANDS(array_``NAME, logic [7:0], P un[1][a], P un[0][b]) \
    `OPERANDS(queue_``NAME, logic [7:0], P q[1][a], P q[0][b]) \
    `OPERANDS(bus_``NAME, logic [7:0], P vif.rows[a], P vif.mem[b]) \
    `OPERANDS(signed_bus_``NAME, logic signed [7:0], P vif.smem[a], P s1[b]) \
    `RUNS(runs_``NAME, P)

`define BODY(C) \
    C peer; \
    `PATH(this, this.) \
    `PATH(plain, ) \
    `PATH(peer, peer.) \
    function void fill(logic [31:0] flat); \
      v = flat; z = flat; tw = flat; sg = flat; t = {flat, flat}; u.r = flat; p.r = flat; p.f = 8'h5a; \
      for (int i = 0; i < 4; i++) begin x1[i] = flat[i*8+:8]; s1[i] = flat[i*8+:8]; end \
      up = flat; \
      un[0] = flat; un[1] = flat; q.delete(); q.push_back(flat); q.push_back(flat); \
    endfunction

`define CHECK(M, ARGS) \
        begin \
          int n; \
          n = M ARGS; \
          checks++; \
          if (n != 0) begin \
            errors++; \
            if (errors < 20) $display("FAIL %s: %0d", `"M`", n); \
          end \
        end

`define PATH_CHECKS(O, NAME) \
        `CHECK(O.rows_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.shifted_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.two_state_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.signed_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.deep_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.member_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.mixed_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.array_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.queue_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.bus_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.signed_bus_``NAME, (c / 4, c % 4, FLAT)) \
        `CHECK(O.runs_``NAME, (c / 4, c % 4, FLAT))

typedef logic [3:0][7:0] row_t;
typedef struct { logic [3:0][7:0] r; } us_t;
typedef struct packed { logic [3:0][7:0] r; logic [7:0] f; } ps_t;
typedef struct { logic [7:0] q[2]; } qs_t;

class alone;
  `PROPS
  `BODY(alone)
endclass

class base;
  int other;
  `PROPS
endclass

class heir extends base;
  `BODY(heir)
endclass

// §8.25: `W` and `T` belong to the specialization; `pinned` has the same range
// in each.
class param #(int W = 4, type T = logic [7:0]);
  virtual bus_if vif;
  logic [3:0][7:0] pinned;
  logic [W-1:0][7:0] rows;
  logic [W+3:4] high;
  T word;
  ps_t p;
  ps_t pa[2];
  qs_t u;
  static logic [7:0] st;
  static logic [3:0][7:0] rs;
  logic [7:0] q2[$][$];

  function void fill(logic [31:0] flat);
    pinned = flat; rows = flat; high = flat; word = flat[7:0]; p = {flat, 8'h5a}; pa[1] = p; pa[0] = '0;
    u.q[1] = flat[15:8]; st = flat[7:0]; rs = flat;
    q2.delete(); q2.push_back('{8'h1}); q2.push_back('{flat[7:0], 8'h2});
  endfunction

  function int selects(int r, int k, logic [31:0] flat);
    int n;
    for (int i = 0; i < 1; i++) begin
      if (vif.data[3:0] !== flat[3:0]) n++;
      if (vif.data[k/2+:4] !== flat[k/2+:4]) n++;
      if (vif.rows[r] !== flat[r*8+:8]) n++;
      if (vif.rows[r][k] !== flat[r*8+k]) n++;
      if (vif.mem[r][k] !== flat[r*8+k]) n++;
      if (this.pinned[r][3:0] !== flat[r*8+:4]) n++;
      if (this.st[k] !== flat[k]) n++;
      if (this.st[3:0] !== flat[3:0]) n++;
      if (this.pa[1] !== {flat, 8'h5a}) n++;
    end
    return n;
  endfunction

  function int rest(int r, int k, logic [31:0] flat);
    int n, wide;
    int exp = $signed(flat[r*8+:8]);
    for (int i = 0; i < 1; i++) begin
      if (vif.data[k] !== flat[k]) n++;
      if (this.vif.data[k] !== flat[k]) n++;
      if (vif.shifted[k+1] !== flat[k]) n++;
      if (this.rows[r][k] !== flat[r*8+k]) n++;
      if (this.high[k%W+4] !== flat[k%W]) n++;
      if (this.pa[1].r[r] !== flat[r*8+:8]) n++;
      if (this.rs[r][k] !== flat[r*8+k]) n++;
      if (this.u.q[1][k] !== flat[8+k]) n++;
      if (pinned[r][k] !== flat[r*8+k]) n++;
      if (word[k] !== flat[k]) n++;
      if (this.word[3:0] !== flat[3:0]) n++;
      if (p.f[k] !== 1'(8'h5a >> k)) n++;
      if (q2[1][0] !== flat[7:0]) n++;
      wide = vif.srows[r];
      if (wide !== exp) n++;
      wide = this.vif.srows[r] >>> 1;
      if (wide !== exp >>> 1) n++;
    end
    return n;
  endfunction
endclass

// §7.4.2, §7.4.5: one element of a nested array or queue, bits of it, and the
// queue inside, whose second index is no row of a packed element.
class nested;
  logic [7:0] x2[2][2];
  row_t qr[$][$];
  row_t ar[2][$];

  function void fill(logic [31:0] flat);
    x2[1][0] = flat[7:0]; x2[0][1] = 8'h0;
    qr.delete(); qr.push_back('{32'h1}); qr.push_back('{flat, 32'h2});
    ar[1].delete(); ar[1].push_back(flat); ar[1].push_back(32'h2);
  endfunction
endclass

class nested_heir extends nested;
  nested peer;

  function int elements(int r, int k, logic [31:0] flat);
    int n;
    for (int i = 0; i < 1; i++) begin
      if (this.x2[1][0] !== flat[7:0]) n++;
      if (peer.x2[1][0] !== flat[7:0]) n++;
      if (peer.x2[1][0][k] !== flat[k]) n++;
      if (qr[1][0] !== flat) n++;
      if (this.qr[1][0] !== flat) n++;
      if (this.qr[1][0][r] !== flat[r*8+:8]) n++;
      if (ar[1][0] !== flat) n++;
      if (this.ar[1][0] !== flat) n++;
      if (this.ar[1][0][r] !== flat[r*8+:8]) n++;
      if (this.ar[1][0][r][k] !== flat[r*8+k]) n++;
      if ({this.qr[1][0] >> 8} !== {flat >> 8}) n++;
    end
    return n;
  endfunction
endclass

class param_heir extends param #(4, logic [7:0]);
endclass

module top;
  localparam logic [31:0] FLAT = 32'hf4a67bd9;
  bus_if bus();
  int checks, errors;
  initial begin
    alone a; heir h; param #(4) p4; param #(6, bit [7:0]) p6; param_heir ph; nested_heir nh;
    checks = 0; errors = 0;
    bus.data = FLAT; bus.shifted = FLAT; bus.rows = FLAT; bus.srows = FLAT;
    for (int i = 0; i < 4; i++) begin bus.mem[i] = FLAT[i*8+:8]; bus.smem[i] = FLAT[i*8+:8]; end
    a = new; a.peer = a; a.vif = bus; a.fill(FLAT);
    h = new; h.peer = h; h.vif = bus; h.fill(FLAT);
    p4 = new; p4.vif = bus;
    p6 = new; p6.vif = bus;
    ph = new; ph.vif = bus;
    nh = new; nh.peer = nh; nh.fill(FLAT);
    for (int c = 0; c < 16; c++) begin
      `PATH_CHECKS(a, this)
      `PATH_CHECKS(a, plain)
      `PATH_CHECKS(a, peer)
      `PATH_CHECKS(h, this)
      `PATH_CHECKS(h, plain)
      `PATH_CHECKS(h, peer)
    end
    p4.fill(FLAT); p6.fill(FLAT); ph.fill(FLAT);
    for (int c = 0; c < 32; c++) begin
      `CHECK(p4.selects, (c / 8, c % 8, FLAT))
      `CHECK(p6.selects, (c / 8, c % 8, FLAT))
      `CHECK(ph.selects, (c / 8, c % 8, FLAT))
      `CHECK(p4.rest, (c / 8, c % 8, FLAT))
      `CHECK(p6.rest, (c / 8, c % 8, FLAT))
      `CHECK(ph.rest, (c / 8, c % 8, FLAT))
      `CHECK(nh.elements, (c / 8, c % 8, FLAT))
    end
    $display("DONE: %0d checks, %0d errors", checks, errors);
  end
endmodule
