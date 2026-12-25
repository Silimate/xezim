// §6.16, §11.4.4, §8.25: strings of more than 512 characters, and empty ones, in the order that sizes a
// property, a formal and a class argument.
class holder #(type T = logic [1:0]);
  T v;
  function int keeps();
    v = 64'hffffffffffffffff;
    return $countones(v);
  endfunction
endclass

package pk;
  localparam string ZS = {513{"z"}};
  localparam string AS = {600{"a"}};
  localparam string AB = {{600{"a"}}, "b"};
  localparam string NONE = "";
  localparam string EMPTY = "";
  class texts #(type T = logic [2:0], string S = "m");
    logic [$bits(T) + (ZS < "a") - 1:0] p0;
    logic [$bits(T) + (ZS > "a") - 1:0] p1;
    logic [$bits(T) + (AS < ZS) - 1:0] p2;
    logic [$bits(T) + (AS < AB) - 1:0] p3;
    logic [$bits(T) + (AB <= AS) - 1:0] p4;
    logic [$bits(T) + (S < ZS) - 1:0] p5;
    logic [$bits(T) + (AS >= S) - 1:0] p6;
    logic [$bits(T) + (NONE < EMPTY) - 1:0] p7;
    logic [$bits(T) + (NONE >= EMPTY) - 1:0] p8;
    logic [$bits(T) + (NONE < ZS) - 1:0] p9;
    holder #(logic [5 + (AS < ZS):0]) h0 = new;
    holder #(logic [5 + (AB < AS):0]) h1 = new;
    holder #(logic [5 + (NONE <= EMPTY):0]) h2 = new;
    function int f(logic [$bits(T) + (AS < "b") - 1:0] x); return $countones(x); endfunction
    function void show(string at);
      $display("T|%s %0d %0d %0d %0d %0d %0d %0d empty %0d %0d %0d arguments %0d %0d %0d formal %0d",
               at, $bits(p0), $bits(p1), $bits(p2), $bits(p3), $bits(p4), $bits(p5), $bits(p6),
               $bits(p7), $bits(p8), $bits(p9), h0.keeps(), h1.keeps(), h2.keeps(),
               f(64'hffffffffffffffff));
    endfunction
  endclass
endpackage

module top;
  pk::texts a = new;
  pk::texts #(logic [8:0], "zz") b = new;
  pk::texts #(logic [8:0], {520{"z"}}) c = new;
  initial begin
    a.show("default");
    b.show("zz");
    c.show("520 z");
  end
endmodule
