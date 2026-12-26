class C #(type T = byte, type TD = shortint);
  static function int count(longint x);
    logic signed [$bits(TD)*2-1:0] w;
    logic [$bits(TD):0] c;
    logic [$clog2($bits(TD))-1:0] s;
    w = x; c = '1; s = '1;
    return $countones(w) * 10000 + $countones(c) * 100 + $countones(s);
  endfunction
  function logic [$bits(T)-1:0] div(logic signed [$bits(T)-1:0] a, logic [$bits(T)-1:0] b);
    logic signed [$bits(T)-1:0] d;
    logic neg;
    neg = a[$bits(T)-1];
    d = a[$bits(T)-2:0];
    if (neg) d[$bits(T)-1] = 1'b1;
    return b == 0 ? '1 : d / $signed(b);
  endfunction
  function logic [$bits(TD)-1:0] high(logic [$bits(TD)*2-1:0] w);
    $display("T|w %h %0d", w, $bits(w));
    return w[$bits(TD)*2-1:$bits(TD)];
  endfunction
  function int loops();
    int n;
    n = 0;
    for (logic [$bits(T)-1:0] i = '1; i != 0; i = i >> 1) n++;
    begin
      logic [1:0][$bits(T)+$bits(TD)-1:0] k;
      k = '1;
      n = n * 1000 + $countones(k[1]);
    end
    return n;
  endfunction
endclass
module top;
  typedef struct packed { logic [3:0] a; logic [7:0] b; } st_t;
  typedef enum logic [2:0] {A, B} en_t;
  C c0;
  C #(int, longint) c1;
  C #(st_t, en_t) c2;
  initial begin
    c0 = new; c1 = new; c2 = new;
    repeat (2) begin
      $display("T|%0d %0d %0d", C#()::count(-1), C#(int, longint)::count(-1), C#(st_t, en_t)::count(-1));
      $display("T|%h %h %h", c0.div(-100, 7), c1.div(-100, 7), c2.div(-100, 7));
      $display("T|%h", c0.high(128'h123456789abcdef0fedcba9876543210));
      $display("T|%h", c1.high(128'h123456789abcdef0fedcba9876543210));
      $display("T|%h", c2.high(128'h123456789abcdef0fedcba9876543210));
      $display("T|%0d %0d %0d", c0.loops(), c1.loops(), c2.loops());
    end
  end
endmodule
