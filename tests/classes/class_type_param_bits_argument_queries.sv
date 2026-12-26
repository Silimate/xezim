// §6.23, §13.5.4, §20.6.2, §8.25: `$bits` of an array typedef of a type parameter
// counts its elements, and a vector class argument that queries a type or calls a
// function has every bit of a value that fits.
class holder #(type T = logic [3:0]);
  T v;
  function longint put(longint x);
    v = x;
    return v;
  endfunction
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

class cfg;
  int width = 12;
  int more [2] = '{3, 7};
endclass

package p;
  typedef struct packed {logic [3:0] a; logic [2:0] b;} st_t;
  localparam st_t CA [2] = '{'{a: 4'd3, b: 3'd2}, '{a: 4'd9, b: 3'd4}};
  localparam int LIST [3] = '{4, 5, 6};
  function automatic int next(int a);
    return a + 1;
  endfunction
  function automatic int ends(int n = 2, int a [3]);
    return n + a[0] + a[2];
  endfunction
  // A bound that needs an object isn't known, and cuts nothing.
  function automatic int objects(int k);
    cfg c = new;
    cfg cs [2];
    cs[1] = new;
    return cs[1].width + c.more[1] + k;
  endfunction

  class calls #(int W = 3);
    holder #(logic [next(CA[1].a) + W:0]) h0 = new;
    holder #(logic [LIST[next(0)] + W:0]) h1 = new;
    holder #(logic [CA[next(0)].b + W:0]) h2 = new;
    holder #(logic [ends(.a(LIST)) + W:0]) h3 = new;
    holder #(logic [objects(W):0]) h4 = new;
    function void show(string at);
      $display("T|%s %0d calls %h %h %h %h %0d", at, W, h0.put(14'h3fff), h1.put(9'h1ff),
          h2.put(8'hff), h3.put(16'hffff), h4.keeps(W + 20));
    endfunction
  endclass
endpackage

module sub;
  import p::*;
  class calls #(int W = 3);
    holder #(logic [next(CA[1].a) + W:0]) h0 = new;
    holder #(logic [LIST[next(0)] + W:0]) h1 = new;
    holder #(logic [CA[next(0)].b + W:0]) h2 = new;
    holder #(logic [ends(.a(LIST)) + W:0]) h3 = new;
    holder #(logic [objects(W):0]) h4 = new;
    function void show(string at);
      $display("T|%s %0d calls %h %h %h %h %0d", at, W, h0.put(14'h3fff), h1.put(9'h1ff),
          h2.put(8'hff), h3.put(16'hffff), h4.keeps(W + 20));
    endfunction
  endclass
  class queries #(int W = 3, type T = int);
    typedef T four_t [4];
    typedef four_t same_t;
    typedef logic [W:0] low_t;
    logic [15:0] q;
    logic [$bits(low_t):0] sized;
    holder #(logic [$bits(low_t) * 2 + 1:0]) h0 = new;
    holder #(logic [$bits(type(q)) + W:0]) h1 = new;
    holder #(logic [$bits(four_t) - W:0]) h2 = new;
    function void show();
      longint x;
      x = 64'hfedcba987654321f;
      $display("T|queries %0d %0d %0d %0d %h %h %h", W, $bits(four_t), $bits(same_t),
          $bits(sized), h0.put(x), h1.put(x), h2.put(x));
    endfunction
  endclass
  calls x = new;
  calls #(9) y = new;
  queries a = new;
  queries #(9, byte) b = new;
  queries #(20, logic [8:0]) c = new;
  initial begin
    x.show("module");
    y.show("module");
    a.show();
    b.show();
    c.show();
  end
endmodule

module top;
  sub s ();
  p::calls x = new;
  p::calls #(9) y = new;
  initial begin
    #1 x.show("package");
    y.show("package");
  end
endmodule
