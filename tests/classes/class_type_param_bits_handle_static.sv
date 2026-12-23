// §8.9, §8.25: a static through a handle is the one of the handle's specialization.
class res #(type T = int, int N = 1);
  static int n;
  static int q[$];
  static int a[string];
  T v;
  function void bump(); n += N; q.push_back(N); a["k"] = N; endfunction
  static function int cnt(); return n * 10 + q.size(); endfunction
  function int w(); return $bits(v) * 1000 + N; endfunction
endclass
class mix #(type T = int, int N = 1) extends res #(T, N);
  res #(byte, 2) o;
  res #(int, 3) p;
  res #(byte, 2) z;
  res #(T, N) s;
  res #(T, N + 1) t;
  function void go();
    res #(shortint, 4) l;
    o = new; p = new; s = new; t = new; l = new;
    o.bump(); p.bump(); bump(); s.bump(); t.bump(); l.bump();
    $display("T|n %0d %0d %0d %0d %0d %0d %0d", o.n, p.n, z.n, s.n, t.n, l.n, n);
    $display("T|c %0d %0d %0d %0d %0d %0d %0d", o.cnt(), p.cnt(), z.cnt(), s.cnt(), t.cnt(), l.cnt(), cnt());
    $display("T|q %0d %0d %0d %0d %0d %0d", o.q.size(), p.q.size(), s.q.size(), t.q.size(), l.q.size(), q.size());
    $display("T|a %0d %0d %0d %0d %0d %0d", o.a["k"], p.a["k"], s.a["k"], t.a["k"], l.a["k"], a["k"]);
    $display("T|w %0d %0d %0d %0d %0d %0d", o.w(), p.w(), s.w(), t.w(), l.w(), w());
    o.n = 50 + N; l.n = 70 + N; t.n = 90 + N;
    $display("T|wr %0d %0d %0d %0d %0d %0d %0d", o.n, p.n, z.n, s.n, t.n, l.n, n);
    $display("T|sc %0d %0d %0d", res#(byte, 2)::n, res#(int, 3)::n, res#(shortint, 4)::cnt());
  endfunction
  static function void sgo();
    res #(byte, 2) o1; res #(T, N) s1;
    o1 = new; s1 = new; o1.bump(); s1.bump(); n += 100;
    $display("T|sg %0d %0d %0d", o1.n, s1.n, n);
  endfunction
endclass
// Two levels below, and with arguments of its own.
class top2 #(int K = 1) extends mix #(shortint, K + 4);
  res #(int, 3) p2; mix #(int, 11) m2;
  function void g2(); p2 = new; m2 = new; p2.bump(); m2.bump(); bump();
    $display("T|t2 %0d %0d %0d | %0d %0d", p2.n, m2.n, n, res#(int, 11)::n, res#(shortint, K + 4)::n); endfunction
endclass
// The same class inside its own method.
class own #(type T = int, int N = 1);
  static int n; own #(byte, 2) o; own #(int, 3) p; own #(T, N) s;
  function void bump(); n += N; endfunction
  function void go(); o = new; p = new; s = new; o.bump(); p.bump(); s.bump(); bump();
    $display("T|ow %0d %0d %0d %0d", o.n, p.n, s.n, n);
    o.n = 40 + N; $display("T|ow %0d %0d %0d", o.n, p.n, n); endfunction
endclass
// Value parameters only.
class vres #(int N = 1); static int n; function void bump(); n += N; endfunction endclass
class vmix #(int N = 1) extends vres #(N); vres #(2) o; vres #(3) p;
  function void go(); o = new; p = new; o.bump(); p.bump(); bump(); $display("T|v %0d %0d %0d", o.n, p.n, n); endfunction endclass
module top;
  mix #(longint, 7) m; mix #(byte, 9) k; mix #(int, 11) i; top2 #(2) u;
  own #(longint, 5) w; own #(byte, 2) w2; vmix #(7) v; vmix #(9) v2;
  initial begin
    m = new; m.go(); k = new; k.go(); i = new; i.go(); m.go();
    mix#(longint, 7)::sgo(); mix#(byte, 9)::sgo();
    u = new; u.g2(); u.g2();
    w = new; w.go(); w2 = new; w2.go();
    v = new; v.go(); v2 = new; v2.go();
    $display("T|out %0d %0d %0d %0d", m.n, k.n, i.n, res#(byte, 2)::n);
    $finish;
  end
endmodule
