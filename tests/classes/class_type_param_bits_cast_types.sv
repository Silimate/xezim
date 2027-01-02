// §6.24.1, §8.23, §8.25: `T'(v)` for a class typedef of `C#(W)::t`: through a
// second typedef, signed, a packed struct, an enum, a type parameter, and in a
// constraint (§18.5) and a covergroup (§19.5).
class C #(int N = 2);
  typedef logic [N-1:0] t;
  typedef logic signed [N-1:0] signed_t;
  typedef struct packed {
    logic [N-1:0] a;
    logic [3:0] b;
  } struct_t;
  typedef enum logic [N-1:0] {ZERO, ONE} enum_t;
endclass

typedef struct packed {
  logic [2:0] a;
  logic [3:0] b;
} pair_t;

class user #(int W = 3, type T = logic [2:0]);
  typedef C#(W)::t cast_t;
  typedef cast_t alias_t;
  typedef C#(W)::signed_t signed_t;
  typedef C#(W)::struct_t struct_t;
  typedef C#(W)::enum_t enum_t;
  typedef T param_t;
  rand logic [27:0] r;
  rand cast_t s;
  logic [27:0] x;
  constraint c { r == cast_t'(x); s == alias_t'(x >> 1); }
  cast_t v;
  covergroup cg;
    direct: coverpoint v {
      bins low = {cast_t'(28'h0000005)};
      bins high = {alias_t'(28'habcdef1)};
    }
  endgroup
  covergroup ce;
    casted: coverpoint cast_t'(v + 1) {
      bins five = {5};
      bins six = {6};
    }
  endgroup
  function new();
    cg = new;
    ce = new;
  endfunction
  function void go(logic [27:0] y);
    int i;
    logic [31:0] wide;
    x = y;
    $display("T|%0d alias %h %0d", W, alias_t'(x), $bits(alias_t'(x)));
    i = signed_t'(x);
    $display("T|%0d signed %0d %b", W, i, signed_t'(x) < 0);
    $display("T|%0d struct %h, enum %h", W, struct_t'(x), enum_t'(x));
    i = param_t'(x);
    $display("T|%0d param %h %0d", W, param_t'(x), i);
    wide = {cast_t'(x), cast_t'(x + 1)};
    $display("T|%0d concat %h", W, wide);
    i = randomize();
    $display("T|%0d random %0d %h %0h", W, i, r, s);
  endfunction
  function void cover_it();
    v = 28'h5;
    cg.sample();
    ce.sample();
    $display("T|%0d cover %0.1f %0.1f", W, cg.get_inst_coverage(), ce.get_inst_coverage());
    v = 28'habcdef1;
    cg.sample();
    v = 28'h4;
    ce.sample();
    $display("T|%0d cover %0.1f %0.1f", W, cg.get_inst_coverage(), ce.get_inst_coverage());
  endfunction
endclass

module top;
  user #(12, logic signed [11:0]) a;
  user #(5, pair_t) b;
  user c;
  initial begin
    a = new; b = new; c = new;
    a.go(28'habcdef1); b.go(28'habcdef1); c.go(28'habcdef1); a.go(28'h5);
    a.cover_it(); b.cover_it(); c.cover_it();
  end
endmodule
