class R #(int W = 4, type T = logic [7:0]);
  typedef T alias_t;
  longint last;
  task ta(inout logic [W-1:0] io); io = io + 255; endtask
  task tb(inout logic [$bits(T)-1:0] io, input logic [$bits(T)-1:0] by = '1); io = io + by; endtask
  task tc(inout T io); io = io + 255; endtask
  task slow(inout T io, input T i); #1 io = io + i; i = i + 1; #1 last = i; endtask
  function void fa(inout logic [W-1:0] io); io = io * 3; endfunction
  function void fb(inout logic [$bits(T)-1:0] io, input int by = 255); io += by; endfunction
  function void fc(inout T io); io++; io = io + 254; endfunction
  function void fd(inout alias_t io); io = io + 255; endfunction
  // A negative `a` is zero-extended: `io` makes the sum unsigned.
  function void fe(inout logic [W-1:0] io, input int a); for (int i = 0; i < 3; i++) io = io + a; endfunction
  function void ff(inout T io, input int a); for (int i = 0; i < 3; i++) io = io + a; endfunction
  static task sa(inout logic [W-1:0] io); io = io + 255; endtask
  static task sb(inout logic [$bits(T)-1:0] io); io = io + 255; endtask
  static function void sc(inout T io); io = io + 255; endfunction
  function int in_t(T i); return i; endfunction
  static function int s_in(T i); i = i + 1; return i; endfunction
  function void set_w(logic signed [W-1:0] v); last = v; endfunction
  function void set_t(T v); last = v; endfunction
  // Called from here, the methods run on the direct call path once compiled.
  function int all(logic [15:0] v);
    logic [15:0] x;
    int s = 0;
    x = v; fa(x); s += x;
    x = v; fb(x); s = s * 3 + x;
    x = v; fc(x); s = s * 3 + x;
    x = v; fd(x); s = s * 3 + x;
    x = v; sc(x); s = s * 3 + x;
    return s;
  endfunction
  function int ins(logic [15:0] v);
    int s;
    s = in_t(v) + s_in(v);
    set_w(v); s = s * 3 + int'(last);
    set_t(v); return s * 3 + int'(last);
  endfunction
endclass

typedef struct packed { logic [3:0] a; logic [7:0] b; } st_t;

module top;
  R #(4, logic [7:0]) r1 = new;
  R #(8, logic [2:0]) r2 = new;
  R #(3, bit [9:0]) r3 = new;
  R #(5, bit signed [6:0]) r4 = new;
  R #(40, logic [36:0]) r5 = new;
  R #(5, st_t) r6 = new;
  logic [15:0] v;
  logic [47:0] w;
  int s;
  string o;
  `define CALL(c) v = 5 + k * 256; c; o = {o, $sformatf(" %h", v)};
  `define OBJ(name, r) \
    o = $sformatf("T|%s%0d", name, k); \
    `CALL(r.ta(v)) `CALL(r.tb(v)) `CALL(r.tc(v)) `CALL(r.fa(v)) `CALL(r.fb(v)) `CALL(r.fc(v)) `CALL(r.fd(v)) `CALL(r.slow(v, v)) \
    v = 5 + k * 256; r.set_w(v); o = {o, $sformatf(" %0d", r.last)}; r.set_t(v); o = {o, $sformatf(" %0d", r.last)}; \
    $display("%s %0d", o, r.in_t(v));
  int k;
  initial begin
    for (k = 0; k < 2; k++) begin
      `OBJ("a", r1) `OBJ("b", r2) `OBJ("c", r3)
      o = $sformatf("T|static%0d", k);
      `CALL(R#(4, logic [7:0])::sa(v)) `CALL(R#(4, logic [7:0])::sb(v)) `CALL(R#(4, logic [7:0])::sc(v))
      `CALL(R#(8, logic [2:0])::sa(v)) `CALL(R#(8, logic [2:0])::sb(v)) `CALL(R#(8, logic [2:0])::sc(v))
      $display("%s %0d %0d", o, R#(4, logic [7:0])::s_in(v), R#(8, logic [2:0])::s_in(v));
    end
    `OBJ("st", r6)
    w = 0; r5.fe(w, -5); $display("T|wide %h", w); w = 0; r5.ff(w, -5); $display("T|wide %h", w);
    // First interpreted, then compiled.
    for (k = 0; k < 120; k++) begin
      s = r1.all(k * 37) ^ (r2.all(k * 41) * 3) ^ (r3.all(k * 3) * 5);
      s = s * 7 + r1.ins(k * 5) + r2.ins(k * 5) * 5 + r3.ins(k * 7) * 9 + r4.ins(k * 7) * 11;
      if (k % 17 == 0) $display("T|calls %0d %h", k, s);
    end
    $finish;
  end
endmodule
