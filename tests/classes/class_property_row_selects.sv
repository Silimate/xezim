// §7.4.1, §7.4.5, §8.11: each select of a packed class property through
// `this`, its plain name, `super` and another handle reads and writes the bits
// that the declared ranges give. The class is declared in a package, in $unit,
// in the top and below it, with and without a base class. `flat` and the bit
// arithmetic on it give the expected values.
// A simulator with two states has no x to read here (§11.5.1).
`ifdef VERILATOR
  `define FOUR_STATE(S)
`else
  `define FOUR_STATE(S) S
`endif

`define PROPS \
    logic [3:0][31:0] v; logic [0:3][0:31] a; logic [4:1][35:4] z; \
    bit [3:0][31:0] b; logic [1:0][3:0][15:0] t; logic signed [3:0][31:0] sg; \
    logic [1:0][99:0] w; row_t [3:0] td; rows_t whole; st_t s; us_t us; \
    logic [3:0][31:0] un [2]; logic [3:0][31:0] q [$]; bit [3:0][31:0] ub [2]; \
    logic [8:1] hi8; logic [0:7] up8; sb_t [3:0] sb;

`define READS(NAME, P) \
    function int NAME(int r, int k, integer x); \
      logic [127:0] flat; logic [199:0] wide; logic signed [63:0] e; int n; \
      flat = {32'hdeadbeef, 32'h12345678, 32'h9abcdef0, 32'h8f1e2d3c}; \
      wide = {100'h123456789abcdef0123456789, 100'hfedcba9876543210fedcba987}; \
      n = 0; \
      for (int i = 0; i < 1; i++) begin \
        if (P v[r][k] !== flat[r*32+k]) n++; \
        if (P v[r] !== flat[r*32+:32]) n++; \
        if (P v[r][15:8] !== flat[r*32+8+:8]) n++; \
        if (P v[r][k/2+:8] !== flat[r*32+k/2+:8]) n++; \
        if (P v[r][k/2+15-:8] !== flat[r*32+k/2+8+:8]) n++; \
        if (P v[2:1] !== flat[95:32]) n++; \
        if (P v[r/2+:2] !== flat[r/2*32+:64]) n++; \
        if (P a[r][k] !== flat[(3-r)*32+31-k]) n++; \
        if (P a[r][8:15] !== flat[(3-r)*32+16+:8]) n++; \
        if (P a[r][k/2+:8] !== flat[(3-r)*32+24-k/2+:8]) n++; \
        if (P z[r+1][k+4] !== flat[r*32+k]) n++; \
        if (P z[r+1][11:4] !== flat[r*32+:8]) n++; \
        if (P b[r][k] !== flat[r*32+k]) n++; \
        if (P t[r/2][r][k/2] !== flat[r/2*64+r*16+k/2]) n++; \
        if (P t[r/2][r] !== flat[r/2*64+r*16+:16]) n++; \
        if (P t[r/2] !== flat[r/2*64+:64]) n++; \
        if (P t[1][2] !== flat[111:96]) n++; \
        if (P sg[r][k] !== flat[r*32+k]) n++; \
        e = P sg[r]; if (e !== {32'h0, flat[r*32+:32]}) n++; \
        if (P w[r/2][k+60] !== wide[r/2*100+k+60]) n++; \
        if (P w[r/2] !== wide[r/2*100+:100]) n++; \
        if (P td[r][k] !== flat[r*32+k]) n++; \
        if (P whole[r][k] !== flat[r*32+k]) n++; \
        if (P un[r/2][r][k] !== flat[r*32+k]) n++; \
        if (P un[r/2][r] !== flat[r*32+:32]) n++; \
        if (P q[r/2][r][k] !== flat[r*32+k]) n++; \
        if (P hi8[k/4+1] !== flat[k/4]) n++; \
        if (P up8[k/4] !== flat[7-k/4]) n++; \
        `FOUR_STATE(if (P v[x][k] !== 1'bx) n++;) \
        `FOUR_STATE(if (P v[r][x] !== 1'bx) n++;) \
        `FOUR_STATE(if (P v[x] !== 32'hx) n++;) \
        `FOUR_STATE(if (P v[r+4][k] !== 1'bx) n++;) \
        `FOUR_STATE(if (P v[r][k+32] !== 1'bx) n++;) \
        `FOUR_STATE(if (P z[0][k+4] !== 1'bx) n++;) \
      end \
      return n; \
    endfunction

// Members of a struct property and elements of a signed named type.
`define MEMBERS(NAME, P) \
    function int NAME(int r, int k); \
      logic [127:0] flat; logic signed [63:0] e; int n; \
      flat = {32'hdeadbeef, 32'h12345678, 32'h9abcdef0, 32'h8f1e2d3c}; \
      n = 0; \
      for (int i = 0; i < 1; i++) begin \
        if (P s.m[r][k] !== flat[r*32+k]) n++; \
        if (P s.m[r] !== flat[r*32+:32]) n++; \
        if (P s.m[r][15:8] !== flat[r*32+8+:8]) n++; \
        if (P s.f[k/4+1] !== flat[k/4]) n++; \
        if (P us.m[r][k] !== flat[r*32+k]) n++; \
        if (P us.f[k/4+1] !== flat[k/4]) n++; \
        if (P sb[r][k/4] !== flat[r*8+k/4]) n++; \
        e = P sb[r]; if (e !== {{56{flat[r*8+7]}}, flat[r*8+:8]}) n++; \
      end \
      return n; \
    endfunction

// Elements of a queue and of an unpacked array, and runs of their rows. An
// index outside a two-state row reads 0.
`define ELEMENTS(NAME, P) \
    function int NAME(int r, int k); \
      logic [127:0] flat; logic signed [63:0] e; int n; \
      flat = {32'hdeadbeef, 32'h12345678, 32'h9abcdef0, 32'h8f1e2d3c}; \
      n = 0; \
      for (int i = 0; i < 1; i++) begin \
        if (P q[r/2][r] !== flat[r*32+:32]) n++; \
        if (P q[r/2][r][15:8] !== flat[r*32+8+:8]) n++; \
        if (P q[r/2][2:1] !== flat[95:32]) n++; \
        if (P q[r/2][0:0] !== flat[31:0]) n++; \
        if (P q[r/2][r/2+:2] !== flat[r/2*32+:64]) n++; \
        if (P un[r/2][2:1] !== flat[95:32]) n++; \
        if (P ub[r/2][r][k] !== flat[r*32+k]) n++; \
        `FOUR_STATE(if (P ub[r/2][r+4] !== 32'h0) n++;) \
        `FOUR_STATE(if (P ub[r/2][r+4][k] !== 1'b0) n++;) \
        `FOUR_STATE(if (P ub[r/2][r][k+32] !== 1'b0) n++;) \
        if (P sb[r][k/4] !== flat[r*8+k/4]) n++; \
        e = P sb[r]; if (e !== {{56{flat[r*8+7]}}, flat[r*8+:8]}) n++; \
      end \
      return n; \
    endfunction

`define WRITES(NAME, P) \
    function int NAME(int r, int k, integer x); \
      logic [127:0] flat, was; int n; \
      flat = {32'hdeadbeef, 32'h12345678, 32'h9abcdef0, 32'h8f1e2d3c}; \
      was = flat; n = 0; \
      for (int i = 0; i < 1; i++) begin \
        P v[r][k] = ~P v[r][k]; flat[r*32+k] = ~flat[r*32+k]; \
        P a[r][k] = ~P a[r][k]; \
        P z[r+1][k+4] = ~P z[r+1][k+4]; \
        P un[r/2][r][k] = ~P un[r/2][r][k]; \
        if (v !== flat || z !== flat || un[r/2] !== flat) n++; \
        P v[r] = P v[r] + 1; flat[r*32+:32] = flat[r*32+:32] + 1; \
        if (v !== flat) n++; \
        P v[r][k/2+:8] = P v[r][k/2+8+:8]; \
        flat[r*32+k/2+:8] = flat[r*32+k/2+8+:8]; \
        `FOUR_STATE(P v[x][k] = 1; P v[r][x] = 1; P v[r+4][k] = 1;) \
        if (v !== flat) n++; \
        was[(3-r)*32+31-k] = ~was[(3-r)*32+31-k]; \
        if (a !== was) n++; \
      end \
      fill(); \
      return n; \
    endfunction

`define FILL \
    function void fill(); \
      v = {32'hdeadbeef, 32'h12345678, 32'h9abcdef0, 32'h8f1e2d3c}; \
      a = v; z = v; b = v; t = v; sg = v; td = v; whole = v; s.m = v; us.m = v; \
      w = {100'h123456789abcdef0123456789, 100'hfedcba9876543210fedcba987}; \
      un[0] = v; un[1] = v; ub[0] = v; ub[1] = v; q.delete(); q.push_back(v); q.push_back(v); \
      hi8 = v[0][7:0]; up8 = hi8; s.f = hi8; us.f = hi8; sb = v[0]; \
    endfunction

`define TYPES \
    typedef logic [31:0] row_t; \
    typedef logic [3:0][31:0] rows_t; \
    typedef logic signed [7:0] sb_t; \
    typedef struct packed { logic [3:0][31:0] m; logic [8:1] f; } st_t; \
    typedef struct { logic [3:0][31:0] m; logic [8:1] f; } us_t;

`define BODY(C) \
    C peer; \
    `READS(read_this, this.) \
    `READS(read_plain, ) \
    `READS(read_peer, peer.) \
    `MEMBERS(members_this, this.) \
    `MEMBERS(members_plain, ) \
    `ELEMENTS(elements_this, this.) \
    `ELEMENTS(elements_plain, ) \
    `ELEMENTS(elements_peer, peer.) \
    `WRITES(write_this, this.) \
    `WRITES(write_plain, ) \
    `WRITES(write_peer, peer.)

`define CLASSES(N) \
  class N``_alone; \
    `PROPS `FILL `BODY(N``_alone) \
  endclass \
  class N``_base; \
    int other; \
  endclass \
  class N``_derived extends N``_base; \
    `PROPS `FILL `BODY(N``_derived) \
  endclass \
  class N``_holder; \
    `PROPS `FILL \
  endclass \
  class N``_heir extends N``_holder; \
    `BODY(N``_heir) \
    `READS(read_super, super.) \
  endclass

`define RUN(C) \
    begin \
      C o; o = new; o.peer = o; o.fill(); \
      for (int c = 0; c < 128; c++) begin \
        `CHECK(C, read_this, (c / 32, c % 32, 'x)) \
        `CHECK(C, read_plain, (c / 32, c % 32, 'x)) \
        `CHECK(C, read_peer, (c / 32, c % 32, 'x)) \
        `CHECK(C, members_this, (c / 32, c % 32)) \
        `CHECK(C, members_plain, (c / 32, c % 32)) \
        `CHECK(C, elements_this, (c / 32, c % 32)) \
        `CHECK(C, elements_plain, (c / 32, c % 32)) \
        `CHECK(C, elements_peer, (c / 32, c % 32)) \
        `CHECK(C, write_this, (c / 32, c % 32, 'x)) \
        `CHECK(C, write_plain, (c / 32, c % 32, 'x)) \
        `CHECK(C, write_peer, (c / 32, c % 32, 'x)) \
      end \
    end

`define CHECK(C, M, ARGS) \
        begin \
          int n; \
          n = o.M ARGS; \
          checks++; \
          if (n != 0) begin \
            errors++; \
            if (errors < 20) $display("FAIL %s.%s %0d: %0d", `"C`", `"M`", c, n); \
          end \
        end

`define RUN_ALL(N) \
    `RUN(N``_alone) \
    `RUN(N``_derived) \
    `RUN(N``_heir) \
    begin \
      N``_heir o; o = new; o.fill(); \
      for (int c = 0; c < 128; c++) `CHECK(N``_heir, read_super, (c / 32, c % 32, 'x)) \
    end

`TYPES
`CLASSES(unit)

package pkg;
  `TYPES
  `CLASSES(pack)
endpackage

module below(output int checks, errors);
  `TYPES
  `CLASSES(sub)
  initial begin
    checks = 0; errors = 0;
    #1;
    `RUN_ALL(sub)
  end
endmodule

module top;
  import pkg::pack_alone, pkg::pack_derived, pkg::pack_heir;
  `CLASSES(mod)
  int checks, errors, below_checks, below_errors;
  below u(below_checks, below_errors);
  initial begin
    checks = 0; errors = 0;
    `RUN_ALL(unit)
    `RUN_ALL(pack)
    `RUN_ALL(mod)
    #2 $display("DONE: %0d checks, %0d errors", checks + below_checks, errors + below_errors);
  end
endmodule
