// Static handles of an outer and an inner level of one class, and handles whose type is a
// type parameter, in a class of their own, in its base and from outside.
class I #(int A = 1);
  int a = A;
endclass
class N #(type T = I #(), int M = 2) extends T;
  int m = M;
endclass
typedef N #(I #(4), 5) in_t;
class D extends N #(I #(4), 5);
endclass
typedef N #(D, 6) out_t;
class Box #(type T = in_t);
  T h;
  static T sh;
  T q [$];
  function int rd(); return h.m; endfunction
  function int rq(); return q[0].m * 10 + this.h.m; endfunction
  function void wr(int v); h.m = v; endfunction
  static function int rs(); return sh.m; endfunction
endclass
class Swap #(type T = in_t, type U = out_t) extends Box #(U);
  T own;
  function int both(); return own.m * 10 + h.m; endfunction
endclass
class W;
  static in_t si;
  static out_t so;
  static N #(I #(4), 5) sa;
  static N #(D, 6) sb;
  Box #(in_t) bi = new;
  Box #(out_t) bo = new;
  function int own(); return si.m * 1000 + so.m * 100 + sa.m * 10 + sb.m; endfunction
  static function int st(); return si.m * 1000 + so.m * 100 + sa.m * 10 + sb.m; endfunction
  static function int hide(D si, out_t o);
    out_t sa = o;
    return si.m * 10 + sa.m;
  endfunction
endclass
module top;
  out_t o = new;
  D d;
  W w = new;
  Swap #(in_t, out_t) s1 = new;
  Swap #(out_t, in_t) s2 = new;
  Box #(in_t) b = new;
  initial begin
    d = o;
    W::si = d;
    W::so = o;
    W::sa = d;
    W::sb = o;
    w.bi.h = d;
    w.bo.h = o;
    s1.own = d;
    s1.h = o;
    s2.own = o;
    s2.h = d;
    b.h = d;
    w.bi.q.push_back(d);
    w.bo.q.push_back(o);
    Box #(in_t)::sh = d;
    Box #(out_t)::sh = o;
    for (int i = 0; i < 80; i++) begin
      automatic string t[7];
      t[0] = $sformatf("%0d %0d %0d %0d", W::si.m, W::so.m, W::sa.m, W::sb.m);
      t[1] = $sformatf("%0d %0d %0d %0d %0d", w.own(), W::st(), W::hide(d, o), w.si.m, w.so.m);
      t[2] = $sformatf("%0d %0d %0d %0d %0d", w.bi.h.m, w.bo.h.m, w.bi.rd(), w.bo.rd(), b.h.m);
      t[3] = $sformatf("%0d %0d", w.bi.rq(), w.bo.rq());
      t[4] = $sformatf("%0d %0d %0d %0d", s1.both(), s2.both(), s1.own.m, s1.h.m);
      t[5] = $sformatf("%0d %0d", Box #(in_t)::rs(), Box #(out_t)::rs());
      w.bi.wr(7);
      w.bo.wr(8);
      t[6] = $sformatf("%0d %0d", W::si.m, W::so.m);
      W::si.m = 9;
      W::so.m += 1;
      t[6] = {t[6], $sformatf(" %0d %0d", w.bi.h.m, w.bo.h.m)};
      w.bi.h.m = 5;
      w.bo.h.m = 6;
      t[6] = {t[6], $sformatf(" %0d %0d", W::si.m, W::so.m)};
      if (i % 79 == 0) foreach (t[n]) $display("T|%0d: %s", n, t[n]);
    end
  end
endmodule
