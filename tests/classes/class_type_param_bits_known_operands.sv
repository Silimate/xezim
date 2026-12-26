// §6.16, §6.20.2, §7.2, §8.13, §8.25, §13.4.3, §20.6.2, §23.9: bounds of a class
// argument with constants, typedefs and functions that another scope has too, or
// whose type decides what the bound is.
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

class base;
  localparam int BL = 8;
  localparam logic [4:1] BK = 4'b1011;
endclass

module sub;
  localparam string M = "wide";
  localparam string N = "tide_mode";
  localparam logic [3:0] FOUR = 4'd9;
  localparam logic [7:0] EIGHT = 8'd12;
  localparam logic [3:0] LIST [2] = '{4'd5, 4'd6};
  localparam logic [4:1] FAR [2] = '{4'b0011, 4'b1011};
  typedef byte by_t;
  typedef by_t alias_t;
  typedef logic [6:0] word_t;
  typedef struct packed {logic [2:0] a; logic [1:0] b;} s_t;
  typedef struct packed {logic [3:1] a; logic [1:0] b;} far_t;
  localparam far_t SP = '{a: 3'd3, b: 2'd2};

  function automatic int elements(int x);
    return FAR[1][2:1] + x;
  endfunction
  function automatic int order(int x);
    return (M > N ? 4 : 0) + x;
  endfunction
  function automatic int member(int x);
    return SP.a[2:1] + x;
  endfunction
  function automatic int plain(int x);
    int s;
    s = 0;
    for (int i = 0; i < 3; i++) s += x;
    return s;
  endfunction

  class constants #(int W = 9, s_t P = 5'b10101);
    localparam logic [4:1] K1 = 4'b1011;
    localparam s_t LS = '{a: 3'd6, b: 2'd2};
    holder #(logic [K1[2:1] + W:0]) h0 = new;
    holder #(logic [W + (M > N ? 8 : 0) - 1:0]) h1 = new;
    holder #(logic [W + (M < N ? 0 : 8) - 1:0]) h2 = new;
    holder #(logic [W + (EIGHT > FOUR ? 8 : 0) - 1:0]) h3 = new;
    holder #(logic [LS.a + W:0]) h4 = new;
    holder #(logic [LS.b + W:0]) h5 = new;
    function void show(string at);
      $display("T|%s body constant %0d", at, h0.keeps(W + 4));
      $display("T|%s order %0d %0d %0d", at, h1.keeps(W + 8), h2.keeps(W + 8), $bits(h3.v));
      $display("T|%s struct constant %0d %0d", at, h4.keeps(W + 7), h5.keeps(W + 3));
    endfunction
  endclass

  class properties #(int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + LIST[1][1:0] - 1:0] p0;
    logic [$bits(w_t) + LIST[0] - 1:0] p1;
    function void show(string at);
      $display("T|%s element in a property %0d %0d", at, $bits(p0), $bits(p1));
    endfunction
  endclass

  class typedefs #(int W = 3);
    typedef logic [W:0] own_t;
    typedef holder #(logic [$bits(by_t)-1:0]) through_t;
    through_t h0 = new;
    holder #(logic [$bits(by_t) + W - 1:0]) h1 = new;
    holder #(logic [$bits(alias_t) + W - 1:0]) h2 = new;
    holder #(logic [$bits(word_t) + W - 1:0]) h3 = new;
    holder #(logic [$bits(s_t) + W - 1:0]) h4 = new;
    holder #(logic [$bits(own_t) + W - 1:0]) h5 = new;
    function void show(string at);
      $display("T|%s typedefs %0d %0d %0d %0d %0d %0d", at, $bits(h0.v), $bits(h1.v),
               $bits(h2.v), $bits(h3.v), $bits(h4.v), $bits(h5.v));
    endfunction
  endclass

  class calls #(int W = 3);
    holder #(logic [elements(W):0]) h0 = new;
    holder #(logic [order(W):0]) h1 = new;
    holder #(logic [member(W):0]) h2 = new;
    holder #(logic [plain(W):0]) h3 = new;
    function void show(string at);
      $display("T|%s calls %0d %0d %0d %0d", at, h0.keeps(W + 4), h1.keeps(W + 5),
               h2.keeps(W + 4), $bits(h3.v));
    endfunction
  endclass

  class derived #(int V = 5) extends base;
    holder #(logic [BL + V:0]) h0 = new;
    holder #(logic [BK[2:1] + V:0]) h1 = new;
    function void show(string at);
      $display("T|%s inherited %0d %0d", at, h0.keeps(BL + V + 1), h1.keeps(V + 4));
    endfunction
  endclass

  constants c0 = new;
  constants #(12) c1 = new;
  properties p0 = new;
  properties #(6) p1 = new;
  typedefs t0 = new;
  typedefs #(5) t1 = new;
  calls f0 = new;
  calls #(6) f1 = new;
  derived d0 = new;
  derived #(7) d1 = new;
  initial begin
    #1 c0.show("9");
    c1.show("12");
    p0.show("4");
    p1.show("6");
    t0.show("3");
    t1.show("5");
    f0.show("3");
    f1.show("6");
    d0.show("5");
    d1.show("7");
  end
endmodule

module top;
  // Names of `sub` and of its classes with other types and values.
  typedef byte by_t [4];
  typedef logic [1:0] alias_t;
  typedef logic [2:0] word_t;
  typedef struct packed {logic a;} s_t;
  typedef logic own_t;
  localparam int BL = 1;
  localparam logic [3:0] BK = 0;
  localparam string M = "a";
  localparam string FIRST = "tide_mode";
  localparam string LAST = "wide";
  class orders #(int W = 9);
    typedef holder #(logic [W + (LAST > FIRST ? 8 : 0) - 1:0]) order_t;
    order_t h0 = new;
    function void show(string at);
      $display("T|%s order in a typedef %0d", at, h0.keeps(W + 8));
    endfunction
  endclass
  by_t x;
  sub s ();
  orders r0 = new;
  orders #(12) r1 = new;
  initial begin
    #2 r0.show("9");
    r1.show("12");
  end
  initial if (BL == 0) $display("%0d %0d %s", x[0], BK, M);
endmodule
