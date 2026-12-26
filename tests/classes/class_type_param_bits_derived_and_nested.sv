class B #(type T = byte);
  logic [$bits(T)-1:0] p, f [3];
  T t;
  function new();
    p = '1; t = '1;
    foreach (f[i]) f[i] = '0;
  endfunction
  function longint sum(longint x);
    logic [$bits(T)-1:0] l;
    l = -1; p = x;
    foreach (f[i]) begin f[i] = x + i; l = l + f[i]; end
    return l;
  endfunction
  virtual function logic [$bits(T)-1:0] v(longint x); return x; endfunction
endclass
class D #(type U = shortint) extends B #(U);
  logic [$bits(U)*2-1:0] d;
  virtual function logic [$bits(U)-1:0] v(longint x); d = x; return super.v(x) + 1; endfunction
endclass
class F extends B #(logic [11:0]); endclass
class W #(type T = byte, int N = 4);
  function int n(); logic [$bits(T)*N-1:0] l; l = '1; return $countones(l) * 100 + N; endfunction
endclass
class H #(type T = byte);
  B #(T) b;
  W #(T, 6) w;
  function new(); b = new; w = new; endfunction
endclass
class G #(type T = byte, type X = int);
  H #(X) x;
  H #(.T(T)) t;
  W #(X, 2) w = new;
  function new(); x = new; t = new; endfunction
endclass
module top;
  B b; D d; D #(int) di; F f; H h; H #(shortint) hs; H #(logic [2:0]) hl; G g; G #(logic [8:0], shortint) gs;
  localparam longint X = 64'h123456789abcdef5;
  initial begin
    b = new; d = new; di = new; f = new; h = new; hs = new; hl = new; g = new; gs = new;
    $display("T|%h %h %h %h", b.p, d.p, di.p, f.p);
    $display("T|%h %h %h", h.b.p, hs.b.p, hl.b.p);
    $display("T|%h %h %h", h.b.t, hs.b.t, hl.b.t);
    repeat (2) $display("T|%h %h %h %h", b.sum(X), d.sum(X), di.sum(X), f.sum(X));
    repeat (2) $display("T|%h %h %h", h.b.sum(X), hs.b.sum(X), hl.b.sum(X));
    $display("T|%0d %0d %0d", h.w.n(), hs.w.n(), hl.w.n());
    $display("T|%h %h %h %h", g.x.b.p, g.t.b.p, gs.x.b.p, gs.t.b.p);
    $display("T|%h %h %h %h", g.x.b.sum(X), g.t.b.sum(X), gs.x.b.sum(X), gs.t.b.sum(X));
    $display("T|%0d %0d %0d %0d %0d", g.x.w.n(), g.w.n(), gs.x.w.n(), gs.t.w.n(), gs.w.n());
  end
  B #(int) bi;
  initial begin
    #1 bi = di;
    $display("T|%h %h %h", d.v(X), bi.v(X), f.v(X));
    $display("T|%h %h", d.d, di.d);
  end
endmodule
