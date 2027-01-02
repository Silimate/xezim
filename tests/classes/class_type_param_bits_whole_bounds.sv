// §7.4, §6.16, §5.7.1, §11.4.4, §11.6.1, §8.25: bounds of a class argument that have
// a select from a constant whose range doesn't end at 0, $bits of an array typedef,
// '0 or '1, a string, or a constant of more than 64 bits.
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

package pk;
  typedef struct packed {logic [4:1] a; logic [2:0] b;} s_t;
  localparam s_t CF = '{a: 4'b1011, b: 3'd5};
  localparam logic [4:1] K = 4'b1011;
  localparam string M = "wide_mode";
  class ordered #(string S = "wide_mode", int W = 4);
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + (S < M ? 8 : 0) - 1:0] p0;
    holder #(logic [W + (S < M ? 8 : 0) - 1:0]) h0 = new;
    function void show(string at);
      $display("T|%s order in a package %0d %0d", at, $bits(p0), $bits(h0.v));
    endfunction
  endclass
endpackage

module other;
  // Names of `sub` with other types.
  typedef logic [7:0] ar_t [4];
  localparam string N = "wide";
  ar_t x;
  initial if (N == "") x[0] = 0;
endmodule

module sub;
  typedef struct packed {logic [4:1] a; logic [2:0] b;} s_t;
  localparam s_t CF = '{a: 4'b1011, b: 3'd5};
  localparam logic [4:1] LIST [2] = '{4'b0011, 4'b1011};
  localparam logic [71:0] L = {8'h35, 64'd9};
  localparam string M = "wide_mode";
  localparam string SA [2] = '{"wide_mode", "b"};
  localparam int N = 9;
  typedef logic [2:0] ar_t [2];
  typedef byte by_t [3:1];

  class selects #(int W = 3);
    typedef logic [W-1:0] w_t;
    holder #(logic [CF.a[2:1] + CF.b + W:0]) h0 = new;
    holder #(logic [pk::CF.a[2:1] + W:0]) h1 = new;
    holder #(logic [pk::K[2:1] + W:0]) h2 = new;
    holder #(logic [LIST[1][2:1] + W:0]) h3 = new;
    function int f(logic [$bits(w_t) + LIST[0][2:1] - 1:0] x);
      return $countones(x);
    endfunction
    function void show(string at);
      $display("T|%s selects %0d %0d %0d %0d f %0d", at, h0.keeps(W + 9), h1.keeps(W + 4),
               h2.keeps(W + 4), h3.keeps(W + 4), f(64'hffffffffffffffff >> (61 - W)));
    endfunction
  endclass

  class arrays #(int W = 8, int K = 2, type T = logic [2:0]);
    typedef logic [W-1:0] four_t [4];
    typedef logic [W-1:0] k_t [K];
    typedef byte b_t [K];
    typedef T tt_t [2];
    typedef holder #(logic [$bits(four_t)-1:0]) t0;
    typedef holder #(logic [$bits(k_t)-1:0]) t1;
    typedef holder #(logic [$bits(b_t)-1:0]) t2;
    typedef holder #(logic [$bits(tt_t)-1:0]) t3;
    typedef holder #(logic [$bits(by_t)-1:0]) t4;
    t0 h0 = new;
    t1 h1 = new;
    t2 h2 = new;
    t3 h3 = new;
    t4 h4 = new;
    holder #(logic [$bits(b_t)-1:0]) g0 = new;
    holder #(logic [$bits(ar_t) + W - 1:0]) g1 = new;
    holder #(logic [$bits(by_t)-1:0]) g2 = new;
    function void show(string at);
      $display("T|%s arrays %0d %0d %0d %0d %0d", at, $bits(h0.v), $bits(h1.v), $bits(h2.v),
               $bits(h3.v), $bits(h4.v));
      $display("T|%s array arguments %0d %0d %0d", at, g0.keeps(8 * K), $bits(g1.v), $bits(g2.v));
    endfunction
  endclass

  class fills #(int W = 3);
    holder #(logic [W:'0]) h0 = new;
    holder #(logic [W:'1]) h1 = new;
    holder #(logic [(W > 5 ? '1 : '0):W]) h2 = new;
    function void show(string at);
      $display("T|%s fills %0d %0d %0d", at, $bits(h0.v), $bits(h1.v), $bits(h2.v));
    endfunction
  endclass

  class texts #(string S = "wide_mode", int W = 4, string P = "wide_mode",
                logic [71:0] U = {8'h35, 64'd9});
    typedef logic [W-1:0] w_t;
    logic [$bits(w_t) + (S == "wide_mode" ? 8 : 0) - 1:0] p0;
    logic [$bits(w_t) + (S inside {"tide_mode", "ide_mode"} ? 8 : 0) - 1:0] p1;
    logic [$bits(w_t) + (S < "tide_modes" ? 8 : 0) - 1:0] p2;
    logic [$bits(w_t) + (S >= M ? 8 : 0) - 1:0] p3;
    logic [$bits(w_t) + (S == P ? 8 : 0) - 1:0] p4;
    logic [$bits(w_t) + (W < N ? 8 : 0) - 1:0] p5;
    holder #(logic [W + (S == "wide_mode" ? 8 : 0) - 1:0]) h0 = new;
    holder #(logic [W + (S inside {"tide_mode", "ide_mode"} ? 8 : 0) - 1:0]) h1 = new;
    holder #(logic [W + (S < "tide_modes" ? 8 : 0) - 1:0]) h2 = new;
    holder #(logic [W + (S >= M ? 8 : 0) - 1:0]) h3 = new;
    holder #(logic [W + (S == P ? 8 : 0) - 1:0]) h4 = new;
    holder #(logic [W + (SA[0] < "x" ? 8 : 0) - 1:0]) h5 = new;
    logic [$bits(w_t) + (L >> 68) - 1:0] q0;
    logic [$bits(w_t) + (L > 72'd20 ? 8 : 0) - 1:0] q1;
    logic [$bits(w_t) + (U >> 68) - 1:0] q2;
    logic [$bits(w_t) + (S == "wide_mode" ? wide(L) : 0) - 1:0] q3;
    function int f(logic [$bits(w_t) + (S == P ? 0 : 8) - 1:0] x);
      return $countones(x);
    endfunction
    function void show(string at);
      $display("T|%s texts %0d %0d %0d %0d %0d %0d", at, $bits(p0), $bits(p1), $bits(p2),
               $bits(p3), $bits(p4), $bits(p5));
      $display("T|%s text arguments %0d %0d %0d %0d %0d %0d", at, $bits(h0.v), $bits(h1.v),
               $bits(h2.v), $bits(h3.v), $bits(h4.v), h5.keeps(W + 8));
      $display("T|%s wide %0d %0d %0d %0d f %0d", at, $bits(q0), $bits(q1), $bits(q2), $bits(q3),
               f(64'hffffffffffffffff >> (S == P ? 64 - W : 56 - W)));
    endfunction
  endclass

  function automatic int wide(logic [71:0] v);
    return v > 72'h10_0000_0000_0000_0000 ? 6 : 1;
  endfunction

  selects s3 = new;
  selects #(9) s9 = new;
  arrays a8 = new;
  arrays #(5, 3, byte) a5 = new;
  fills f3 = new;
  fills #(9) f9 = new;
  texts t0 = new;
  texts #("tide_mode", 5) t1 = new;
  texts #("ide_mode", 6, "tide_mode", 72'd9) t2 = new;
  texts #("a_wide_mode", 7) t3 = new;
  pk::ordered o0 = new;
  pk::ordered #("a_wide_mode", 5) o1 = new;
  initial begin
    #1 s3.show("3");
    s9.show("9");
    a8.show("8");
    a5.show("5");
    f3.show("3");
    f9.show("9");
    t0.show("wide_mode");
    t1.show("tide_mode");
    t2.show("ide_mode");
    t3.show("a_wide_mode");
    o0.show("wide_mode");
    o1.show("a_wide_mode");
  end
endmodule

module top;
  sub s ();
  other o ();
endmodule
