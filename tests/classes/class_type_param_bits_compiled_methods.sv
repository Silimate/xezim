// Compiled methods read the statics and size the structures of the right specialization.
class res #(type T = byte, int N = 1);
  static int n;
  function void bump(); n += N; endfunction
endclass
class user #(int N = 7) extends res #(int, N);
  res #(byte, 2) o;
  res #(int, 3) p;
  res #(byte, 2) never;
  function int first(); o = new; p = new; o.bump(); p.bump(); bump(); return o.n * 100 + p.n; endfunction
  function int all(); res #(int, 3) l; l = p; return o.n * 10000 + never.n * 1000 + l.n * 100 + n; endfunction
  function void write(int i); o.n = i; endfunction
endclass
class plain;
  res #(byte, 2) o;
  res #(int, 3) p;
  function int both(); o = new; p = new; return o.n * 100 + p.n; endfunction
endclass
class sizes #(type T = byte, int W = 3);
  typedef logic [$bits(T)*2-1:0] pair_t;
  typedef struct packed { pair_t a; T b; } with_t;
  typedef struct packed { logic [W-1:0] a; logic b; } bits_t;
  typedef struct packed { byte a; logic b; } fixed_t;
  function int pairs(); with_t z; z = '1; return $countones(z); endfunction
  function int bits(); bits_t z; z = '1; return $countones(z); endfunction
  function int fixed(); fixed_t z; z = '1; return $countones(z); endfunction
endclass
module top;
  user #(7) a = new;
  user #(9) b = new;
  plain c = new;
  sizes #(int, 5) s = new;
  sizes #(logic [4:0], 7) t = new;
  initial begin
    $display("T|first %0d", a.first());
    $display("T|first %0d", b.first());
    $display("T|all %0d %0d", a.all(), b.all());
    a.write(6);
    $display("T|written %0d %0d", a.all(), b.all());
    $display("T|plain %0d", c.both());
    $display("T|sizes %0d %0d %0d", s.pairs(), s.bits(), s.fixed());
    $display("T|sizes %0d %0d %0d", t.pairs(), t.bits(), t.fixed());
  end
endmodule
