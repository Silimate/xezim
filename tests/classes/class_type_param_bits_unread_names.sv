// §6.16, §6.18, §7.4.1, §8.25, §11.4.12, §13.4.3, §26.3: bounds of a class argument
// with a function, a constant or a typedef that depends on bits of a constant whose
// range doesn't end at 0 or on the order of strings, and with concatenated strings.
// The ranges of properties there have the sizes of their constants.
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

package pa;
  typedef logic [7:0] data_t;
endpackage

package pb;
  typedef int data_t;
endpackage

package pk;
  localparam logic [4:1] K = 4'b1011;
  typedef logic [K[2:1]:0] sized_t;
  class queries #(int W = 3);
    holder #(logic [$bits(sized_t) + W:0]) h0 = new;
    function void show(string at);
      $display("T|%s package typedef %0d", at, h0.keeps(W + 5));
    endfunction
  endclass
endpackage

module sub;
  localparam logic [4:1] K = 4'b1011;
  localparam string M = "wide";
  localparam string N = "tide_mode";
  localparam string A1 = "a";
  localparam string B1 = "b";
  localparam LOW = 8'd200;
  localparam HIGH = 16'h1234;
  localparam int BITS = K[2:1];
  localparam int ORDER = (M > N) ? 7 : 1;
  localparam int LATER = ORDER + 1;
  typedef enum logic [7:0] {E0 = 0, E5 = 5} en_t;
  typedef logic [K[2:1]:0] sized_t;
  typedef sized_t alias_t;
  typedef struct packed {logic [K[2:1]:0] a; logic b;} s_t;

  function automatic int in_local(int x);
    logic [K[2:1]:0] r;
    r = '1;
    return $countones(r) + x;
  endfunction
  function automatic logic [K[2:1]+3:0] in_result(int x);
    return x + 32;
  endfunction
  function automatic int in_formal(logic [K[2:1]+1:0] x);
    return x;
  endfunction
  function automatic int in_typedef(int x);
    sized_t r;
    r = '1;
    return $countones(r) + x;
  endfunction
  function automatic int in_size(int x);
    int a [K[2:1]];
    return $size(a) + x;
  endfunction

  class calls #(int W = 3);
    holder #(logic [in_local(W):0]) h0 = new;
    holder #(logic [in_result(W):0]) h1 = new;
    holder #(logic [in_formal(W + 10):0]) h2 = new;
    holder #(logic [in_typedef(W):0]) h3 = new;
    holder #(logic [in_size(W):0]) h4 = new;
    function void show(string at);
      $display("T|%s calls %0d %0d %0d %0d %0d", at, h0.keeps(W + 5), h1.keeps(W + 33),
               h2.keeps(W + 11), h3.keeps(W + 5), h4.keeps(W + 4));
    endfunction
  endclass

  class names #(int W = 3);
    holder #(logic [BITS + W:0]) h0 = new;
    holder #(logic [ORDER + W:0]) h1 = new;
    holder #(logic [LATER + W:0]) h2 = new;
    holder #(logic [$bits(sized_t) + W:0]) h3 = new;
    holder #(logic [$bits(alias_t) + W:0]) h4 = new;
    holder #(logic [$bits(s_t) + W:0]) h5 = new;
    function void show(string at);
      $display("T|%s names %0d %0d %0d %0d %0d %0d", at, h0.keeps(W + 4), h1.keeps(W + 8),
               h2.keeps(W + 9), h3.keeps(W + 5), h4.keeps(W + 5), h5.keeps(W + 6));
    endfunction
  endclass

  class texts #(int W = 9);
    holder #(logic [W + ({A1, B1} < B1 ? 8 : 0) - 1:0]) h0 = new;
    holder #(logic [W + ({2{A1}} < B1 ? 8 : 0) - 1:0]) h1 = new;
    function void show(string at);
      $display("T|%s concatenations %0d %0d", at, h0.keeps(W + 8), h1.keeps(W + 8));
    endfunction
  endclass

  class properties #(int W = 5);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + (LOW > HIGH ? 0 : 4) - 1:0] p0;
    logic [$bits(w_t) + (E5 > E0 ? 4 : 0) - 1:0] p1;
    function void show(string at);
      $display("T|%s properties %0d %0d", at, $bits(p0), $bits(p1));
    endfunction
  endclass

  calls f0 = new;
  calls #(6) f1 = new;
  names n0 = new;
  names #(8) n1 = new;
  texts t0 = new;
  texts #(4) t1 = new;
  properties p0 = new;
  properties #(7) p1 = new;
  pk::queries q0 = new;
  pk::queries #(7) q1 = new;
  initial begin
    #1 f0.show("3");
    f1.show("6");
    n0.show("3");
    n1.show("8");
    t0.show("9");
    t1.show("4");
    p0.show("5");
    p1.show("7");
    q0.show("3");
    q1.show("7");
  end
endmodule

module top;
  typedef logic [7:0] data_t;
  class shared #(int W = 9);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + $bits(data_t) - 1:0] p0;
    function void show(string at);
      $display("T|%s shared typedef name %0d", at, $bits(p0));
    endfunction
  endclass
  shared s0 = new;
  shared #(4) s1 = new;
  pa::data_t x;
  pb::data_t y;
  sub s ();
  initial begin
    x = 0;
    y = 0;
    #2 s0.show("9");
    s1.show("4");
  end
endmodule
