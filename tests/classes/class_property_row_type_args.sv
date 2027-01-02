// Selects of a property of type T in methods that objects of several derived
// classes share, each with its own type for T (§8.13, §8.25, §7.4.5). Every
// group has a base class of its own, so that another class is the first to
// call the methods: the one with plain bits, the one with rows or the base.
typedef logic [31:0] bits_t;
typedef logic [3:0][7:0] rows_t;

int checks, errors;
localparam logic [31:0] VALUE = 32'h103254f6;

function automatic void check(string what, logic [31:0] got, logic [31:0] exp);
  checks++;
  if (got !== exp) begin
    errors++;
    if (errors < 20) $display("ERROR %s: %h, expected %h", what, got, exp);
  end
endfunction

// The bits of `n` elements from element `k`.
function automatic logic [31:0] part(bit rows, int k, int n);
  return rows ? (VALUE >> (8 * k)) & ((64'd1 << (8 * n)) - 1)
              : (VALUE >> k) & ((64'd1 << n) - 1);
endfunction

`define GROUP(NAME, DEFAULT) \
  class NAME #(type T = DEFAULT); \
    T v; \
    bit rows; \
    function new(bit r); rows = r; v = VALUE; endfunction \
    function void plain(string who); \
      for (int k = 0; k < 3; k++) begin \
        check({who, " v[1:0]"}, v[1:0], part(rows, 0, 2)); \
        check({who, " v[k]"}, v[k], part(rows, k, 1)); \
        check({who, " v[k+:2]"}, v[k +: 2], part(rows, k, 2)); \
      end \
    endfunction \
    function void through_this(string who); \
      for (int k = 0; k < 3; k++) begin \
        check({who, " this.v[1:0]"}, this.v[1:0], part(rows, 0, 2)); \
        check({who, " this.v[k]"}, this.v[k], part(rows, k, 1)); \
        check({who, " this.v[k+:2]"}, this.v[k +: 2], part(rows, k, 2)); \
      end \
    endfunction \
    function void store(string who); \
      for (int k = 0; k < 3; k++) begin \
        v = 0; \
        v[k +: 2] = '1; \
        check({who, " v[k+:2] ="}, v, rows ? 32'hffff << (8 * k) : 32'h3 << k); \
      end \
      v = VALUE; \
    endfunction \
    function void all(string who); \
      plain(who); through_this(who); store(who); \
    endfunction \
  endclass \
  class NAME``_bits extends NAME #(bits_t); function new(); super.new(0); endfunction endclass \
  class NAME``_rows extends NAME #(rows_t); function new(); super.new(1); endfunction endclass \
  class NAME``_sized #(int W = 1) extends NAME #(rows_t); function new(); super.new(1); endfunction endclass

// The letters give the order: b plain bits, r rows, d the base by its default.
`GROUP(brd, bits_t)
`GROUP(bdr, rows_t)
`GROUP(rbd, rows_t)
`GROUP(rdb, bits_t)
`GROUP(dbr, rows_t)
`GROUP(drb, bits_t)

`define OBJECTS(NAME, ROWS) \
  NAME``_bits NAME``_b = new; \
  NAME``_rows NAME``_r = new; \
  NAME NAME``_d = new(ROWS); \
  NAME #(rows_t) NAME``_p = new(1); \
  NAME #(bits_t) NAME``_q = new(0); \
  NAME``_sized #(3) NAME``_s = new;

module top;
  `OBJECTS(brd, 0)
  `OBJECTS(bdr, 1)
  `OBJECTS(rbd, 1)
  `OBJECTS(rdb, 0)
  `OBJECTS(dbr, 1)
  `OBJECTS(drb, 0)

  initial begin
    repeat (20) begin
      brd_b.all("brd_b"); brd_r.all("brd_r"); brd_d.all("brd_d");
      bdr_b.all("bdr_b"); bdr_d.all("bdr_d"); bdr_r.all("bdr_r");
      rbd_r.all("rbd_r"); rbd_b.all("rbd_b"); rbd_d.all("rbd_d");
      rdb_r.all("rdb_r"); rdb_d.all("rdb_d"); rdb_b.all("rdb_b");
      dbr_d.all("dbr_d"); dbr_b.all("dbr_b"); dbr_r.all("dbr_r");
      drb_d.all("drb_d"); drb_r.all("drb_r"); drb_b.all("drb_b");
      // Objects whose own class has parameters.
      brd_p.all("brd_p"); brd_q.all("brd_q"); brd_s.all("brd_s");
      bdr_q.all("bdr_q"); bdr_s.all("bdr_s"); bdr_p.all("bdr_p");
      rbd_s.all("rbd_s"); rbd_q.all("rbd_q"); rbd_p.all("rbd_p");
      rdb_s.all("rdb_s"); rdb_p.all("rdb_p"); rdb_q.all("rdb_q");
      dbr_p.all("dbr_p"); dbr_q.all("dbr_q"); dbr_s.all("dbr_s");
      drb_q.all("drb_q"); drb_p.all("drb_p"); drb_s.all("drb_s");
    end
    $display("DONE: %0d checks, %0d errors", checks, errors);
    $finish;
  end
endmodule
