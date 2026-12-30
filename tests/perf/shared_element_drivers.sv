// §6.6.1: two continuous assignments, or an assignment and an output port,
// that drive the same bits of a member of an element of a packed array, or of
// an element of a net with two packed dimensions. The two always drive equal
// values here, so the net has that value whichever runs last.
package p;
  typedef struct packed {
    logic [7:0] len;
    logic neg;
  } len_t;
  typedef struct packed {
    len_t aw;
    logic [3:0] b;
  } req_t;
  typedef struct packed {
    len_t [1:0] e;
    logic [2:0] c;
  } hold_t;
endpackage

module source (
    input  logic [7:0] i,
    output logic [7:0] o
);
  assign o = i;
endmodule

module top;
  import p::*;
  req_t [3:0] rq;
  logic [1:0] k;

  // A member of a member, twice. Each right side reads one, by an index.
  wire req_t [3:0] w;
  assign w[1].aw.len = rq[k].aw.len;
  assign w[1].aw.len = rq[k].aw.len;
  // The whole element, and bits of its member.
  assign w[2] = rq[0];
  assign w[2].b[1:0] = rq[0].b[1:0];

  // The whole array, and one member.
  wire req_t [1:0] a;
  assign a = {rq[1], rq[2]};
  assign a[0].aw.neg = rq[2].aw.neg;

  // A part of a concatenation.
  wire req_t [1:0] c;
  assign {c[0].b, c[1].b} = {rq[3].b, rq[0].b};
  assign c[1].b = rq[0].b;

  // An output port, and an assignment.
  wire req_t [1:0] t;
  source u_source (.i(rq[k].aw.len), .o(t[1].aw.len));
  assign t[1].aw.len = rq[k].aw.len;

  // The same for a member of an element inside a struct.
  wire hold_t h;
  source u_hold (.i(rq[k].aw.len), .o(h.e[1].len));
  assign h.e[1].len = rq[k].aw.len;

  // An element of a net with two packed dimensions.
  wire [2:0][7:0] v;
  assign v[2] = rq[k].aw.len;
  assign v[2] = rq[k].aw.len;

  // One driver for each bit: these share nothing.
  wire req_t [2:0] d;
  assign d[0].aw.len = rq[k].aw.len;
  assign d[0].aw.neg = rq[k].aw.neg;
  assign d[0].b = rq[k].b;
  assign d[1] = rq[1];
  assign d[2].aw = rq[2].aw;
  assign d[2].b = rq[2].b;

  initial begin
    for (int n = 0; n < 4; n++) begin
      k = 2'(n);
      for (int i = 0; i < 4; i++) rq[i] = 13'(1237 * (n + 1) * (i + 3));
      #1;
      $display("s%0d: %h %h | %h %h | %h %h | %h %h | %h | %h", n, w[1].aw.len, w[2], a[0], a[1],
          c[0].b, c[1].b, t[1].aw.len, h.e[1].len, v[2], d);
    end
    $display("SHARED_ELEMENT_DRIVERS_DONE");
    $finish;
  end
endmodule
