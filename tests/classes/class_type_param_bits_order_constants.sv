// §11.4.4, §11.6.1, §11.8.1, §8.25: an order in the bound of a class argument, whose constants have a
// size or no sign of their own.
class holder #(type T = logic [1:0]);
  T v;
  function int keeps();
    v = 64'hffffffffffffffff;
    return $countones(v);
  endfunction
endclass

// The same class for a package and for a module.
`define SIZES(NAME) \
  class NAME #(int W = 5); \
    typedef logic signed [3:0] s4_t; \
    holder #(logic [W + ((W - 9) > 1'b1):0]) gt = new; \
    holder #(logic [W + (4'd3 > (W - 9)):0]) gt_back = new; \
    holder #(logic [W + ((W - 9) < 3'd6):0]) lt = new; \
    holder #(logic [W + (3'd1 <= (W - 9)):0]) le = new; \
    holder #(logic [W + (C1 >= (W - 9)):0]) ge = new; \
    holder #(logic [W + ((W - 9) > 1):0]) plain = new; \
    holder #(logic [W + ((W - 9) < 2'sd1):0]) sized = new; \
    holder #(logic [W + ((W - 9) > $signed(1'b1)):0]) minus = new; \
    holder #(logic [W + ((W - 9) > s4_t'(4'd12)):0]) cast = new; \
    holder #(logic [W + ((-(C5 + (5 < 7))) % 13):0]) modulo = new; \
    holder #(logic [W + ((~3'd5 + (W > 9)) % 13):0]) invert = new; \
    holder #(logic [W + ({2{W > 6}} % 4):0]) twice = new; \
    holder #(logic [W + (((W > 6) ? 3'd7 : -2'sd1) & 7):0]) choice = new; \
    holder #(logic [W + ((W > 9) + (5'd20 >> 3)):0]) shift = new; \
    holder #(logic [W + ((W > 9) + ((W - 9) inside {[1:3'd6]})):0]) among = new; \
    holder #(logic [W + ("b" > "a") + ((W - 9) > 1'b1):0]) text = new; \
    holder #(logic [W + ((W - 9) > 1'b1) + count("abcdefghijkl"):0]) call = new; \
    holder #(logic [W + ((W - 9) > 1'b1) + ((H + W) >> 98):0]) wide = new; \
    holder #(logic [W + ((W - 9) > 1'b1):0]) made; \
    function new(); made = new; endfunction \
    function void show(string at); \
      holder #(logic [W + ((W - 9) > 1'b1):0]) a = new; \
      holder #(logic [W + (4'd3 > (W - 9)):0]) b = new; \
      $display("T|%s %0d unsigned %0d %0d %0d %0d %0d signed %0d %0d %0d %0d new() %0d local %0d %0d", at, W, \
               gt.keeps(), gt_back.keeps(), lt.keeps(), le.keeps(), ge.keeps(), plain.keeps(), sized.keeps(), \
               minus.keeps(), cast.keeps(), made.keeps(), a.keeps(), b.keeps()); \
      $display("T|%s %0d parts %0d %0d %0d %0d %0d %0d %0d %0d %0d", at, W, modulo.keeps(), invert.keeps(), twice.keeps(), \
               choice.keeps(), shift.keeps(), among.keeps(), text.keeps(), call.keeps(), wide.keeps()); \
    endfunction \
  endclass

package pk;
  localparam logic [99:0] H = 100'h8_0000_0000_0000_0000_0000_0000;
  function automatic int count(string s); return s.len(); endfunction
  localparam logic [4:0] C5 = 20;
  localparam logic [2:0] C1 = 1;
  `SIZES(sizes)
endpackage

module top;
  localparam logic [99:0] H = 100'h8_0000_0000_0000_0000_0000_0000;
  function automatic int count(string s); return s.len(); endfunction
  localparam logic [4:0] C5 = 20;
  localparam logic [2:0] C1 = 1;
  `SIZES(own)
  pk::sizes p5 = new;
  pk::sizes #(12) p12 = new;
  own o5 = new;
  own #(12) o12 = new;
  initial begin
    p5.show("package");
    p12.show("package");
    o5.show("module");
    o12.show("module");
  end
endmodule
