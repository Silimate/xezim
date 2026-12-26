// §6.20.3, §13.4.3: bounds of a class argument with functions that call one with
// statements that only a run evaluates, and a default type with such calls.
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
  function automatic int filled(int k);
    logic [7:0] r;
    r = '1;
    return $countones(r) + k;
  endfunction
  function automatic int around(int k);
    return filled(k) - k;
  endfunction
  function automatic int outer(int k);
    return around(k) + 1;
  endfunction
  localparam int VALUE = outer(1);
  typedef logic [around(1):0] sized_t;

  class calls #(int W = 3);
    holder #(logic [VALUE + W:0]) h0 = new;
    holder #(logic [$bits(sized_t) + W:0]) h1 = new;
    // Only constants, which are read once for all objects.
    holder #(logic [10 + outer(1):0]) h2 = new;
    function void show();
      $display("T|%0d calls %0d %0d %0d", W, h0.keeps(W + 10), h1.keeps(W + 10), h2.keeps(20));
    endfunction
  endclass

  class defaults #(int W = 3, type T = logic [outer(1):0]);
    holder #(T) h = new;
    function void show();
      $display("T|default %0d", h.keeps(10));
    endfunction
  endclass

  calls c0 = new;
  calls #(9) c1 = new;
  defaults d0 = new;
  initial begin
    #1 c0.show();
    c1.show();
    d0.show();
  end
endmodule

module top;
  sub s ();
endmodule
