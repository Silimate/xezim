// §10.9.2, §8.9, §8.25: patterns for static arrays of packed structs that the
// class's parameters size, and stores to one of the class around it (§8.23).
class store #(int W = 3, type T = logic [2:0]);
  typedef struct packed { logic [W-1:0] a; T b; } mixed_t;
  typedef struct packed { logic [$bits(T)-1:0] a; logic [W-1:0] b; } bits_t;
  static mixed_t m [3];
  static bits_t s [3];
  static mixed_t g [2][2];
  function void go();
    m = '{'{'habc, 'hdef}, '{a: 'h123, b: 'h456}, 28'h7654321};
    s = '{'{'habc, 'hdef}, '{a: 'h123, b: 'h456}, 28'h7654321};
    $display("T|%0d m %h %h %h, s %h %h %h", W, m[0], m[1], m[2], s[0], s[1], s[2]);
    g = '{'{'{'habc, 'hdef}, 28'h7654321}, '{'{a: 'h123, b: 'h456}, 28'h1234567}};
    $display("T|%0d g %h %h %h %h", W, g[0][0], g[0][1], g[1][0], g[1][1]);
    g[1] = '{'{'habc, 'hdef}, 28'h7654321};
    m[1] = 28'h1234567;
    $display("T|%0d g %h %h, m %h", W, g[1][0], g[1][1], m[1]);
    m = '{default: '{'habc, 'hdef}};
    $display("T|%0d m %h %0d", W, m[2], $bits(m[2]));
  endfunction
endclass

class outer #(int W = 4);
  typedef struct packed { logic [W-1:0] a; logic [W-1:0] b; } pair_t;
  class inner;
    static pair_t p [2];
    static function void go();
      p[1] = 24'hfbcde1;
      $display("T|%0d p %h %0d", W, p[1], $bits(p[1]));
      p[0] = p[1];
      p[1] = 24'h0055a7;
      $display("T|%0d p %h %h", W, p[0], p[1]);
    endfunction
  endclass
endclass

module top;
  store #(12, logic [11:0]) a;
  store #(12, logic [15:0]) b;
  store #(5, logic [6:0]) c;
  store d;
  outer #(12)::inner i;
  initial begin
    a = new; b = new; c = new; d = new; i = new;
    a.go(); b.go(); c.go(); d.go(); a.go();
    i.go(); i.go();
  end
endmodule
