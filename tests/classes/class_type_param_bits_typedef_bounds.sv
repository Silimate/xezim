// §11.6.1, §11.8.1, §6.18, §8.13: the bound of a class argument in a typedef and in an `extends`, with
// the widths and signs of its own constants.
class holder #(type T = logic [1:0]);
  T v;
  function int keeps();
    v = 64'hffffffffffffffff;
    return $countones(v);
  endfunction
endclass

// The same classes for a package and for a module.
`define SIZES(NAME) \
  class NAME``_invert #(int W = 5) extends holder #(logic [W + (~3'd5 % 13):0]); endclass \
  class NAME``_minus #(int W = 5) extends holder #(logic [W + ((-5'd26) % 13):0]); endclass \
  class NAME``_order #(int W = 5) extends holder #(logic [W + ((W - 9) > 1'b1):0]); endclass \
  class NAME``_signed #(int W = 5) extends holder #(logic [W + ((W - 9) > 1):0]); endclass \
  class NAME #(int W = 5); \
    typedef holder #(logic [W + (~3'd5 % 13):0]) invert_t; \
    typedef holder #(logic [W + ((-5'd26) % 13):0]) minus_t; \
    typedef holder #(logic [W + ((W - 9) > 1'b1):0]) order_t; \
    typedef holder #(logic [W + ((W - 9) > 1):0]) signed_t; \
    invert_t t0 = new; \
    minus_t t1 = new; \
    order_t t2 = new; \
    signed_t t3 = new; \
    NAME``_invert #(W) e0 = new; \
    NAME``_minus #(W) e1 = new; \
    NAME``_order #(W) e2 = new; \
    NAME``_signed #(W) e3 = new; \
    function void show(string at); \
      invert_t l0 = new; \
      minus_t l1 = new; \
      $display("T|%s %0d typedef %0d %0d %0d %0d local %0d %0d extends %0d %0d %0d %0d", at, W, t0.keeps(), \
               t1.keeps(), t2.keeps(), t3.keeps(), l0.keeps(), l1.keeps(), e0.keeps(), e1.keeps(), \
               e2.keeps(), e3.keeps()); \
    endfunction \
  endclass

package pk;
  `SIZES(sizes)
endpackage

module top;
  `SIZES(own)
  // §11.4.4: the order is that of the first characters.
  localparam string SHORT = "b", LONG = "abc";
  class texts #(int W = 5);
    typedef logic [W-1:0] w_t;
    typedef holder #(logic [$bits(w_t) + (SHORT >= LONG):0]) text_t;
    typedef holder #(logic [$bits(w_t) + ((LONG > SHORT) + ~3'd5) % 13:0]) both_t;
    text_t t0 = new;
    both_t t1 = new;
    function void show(); $display("T|texts %0d typedef %0d %0d", W, t0.keeps(), t1.keeps()); endfunction
  endclass
  pk::sizes p5 = new;
  pk::sizes #(12) p12 = new;
  own o5 = new;
  own #(12) o12 = new;
  texts t5 = new;
  texts #(12) t12 = new;
  initial begin
    p5.show("package");
    p12.show("package");
    o5.show("module");
    o12.show("module");
    t5.show();
    t12.show();
  end
endmodule
