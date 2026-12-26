// §7.4.1, §13.4.3, §20.9: bounds of a class argument with constants and typedefs that call
// functions, some with statements that only a run evaluates.
class holder #(type T = logic [3:0]);
  T v;
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

module sub;
  function automatic int in_loop(int k);
    int r;
    r = 0;
    for (int i = 0; i < k; i++) r += 2;
    return r;
  endfunction
  function automatic int count(int k);
    return $countones(k) + 7;
  endfunction
  function automatic int filled(int k);
    logic [7:0] r;
    r = '1;
    return $countones(r) + k;
  endfunction
  function automatic int repeats(int k);
    int r;
    r = 0;
    repeat (k) r += 3;
    return r;
  endfunction
  localparam int LOOP = in_loop(4);
  localparam int COUNT = count(1);
  localparam int REPEATS = repeats(3);
  typedef logic [in_loop(4):0] loop_t;
  typedef logic [count(1):0] count_t;
  typedef struct packed {logic [filled(1):0] a; logic b;} filled_t;

  class functions #(int W = 3);
    holder #(logic [LOOP + W - 1:0]) h0 = new;
    holder #(logic [$bits(loop_t) + W - 1:0]) h1 = new;
    holder #(logic [COUNT + W:0]) h2 = new;
    holder #(logic [REPEATS + W:0]) h3 = new;
    holder #(logic [$bits(count_t) + W:0]) h4 = new;
    holder #(logic [$bits(filled_t) + W:0]) h5 = new;
    // Only constants, which are read once for all objects.
    holder #(logic [12 + count(1):0]) h6 = new;
    function void show();
      $display("T|%0d sizes %0d %0d", W, $bits(h0.v), $bits(h1.v));
      $display("T|%0d values %0d %0d %0d %0d %0d", W, h2.keeps(W + 9), h3.keeps(W + 10),
               h4.keeps(W + 10), h5.keeps(W + 12), h6.keeps(21));
    endfunction
  endclass

  functions f0 = new;
  functions #(9) f1 = new;
  initial begin
    #1 f0.show();
    f1.show();
  end
endmodule

module top;
  sub s ();
endmodule
