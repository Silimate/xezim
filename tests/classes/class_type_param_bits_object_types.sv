// `T ch = new` in a class that extends its parameter `T` builds an object of the type given for it.
class Obj #(int W = 1, string N = "o"); int n = W; virtual function int vw(); return W * 10; endfunction virtual function string nm(); return N; endfunction endclass
class Mid #(int W = 7) extends Obj #(W * 3, "mid"); virtual function int vw(); return super.vw() + 4; endfunction endclass
class Pl extends Obj #(5, "pl"); virtual function int vw(); return 77; endfunction endclass
class H #(type T = Obj #(), int Z = 1) extends T;
  T ch, q[$], fx[2], as[int]; T init = new; static T one; typedef T t_t; t_t td; H #(T, Z) self; Obj #(Z, "z") oz; int iz = Z * 2; int bz = $bits(T::n) + Z;
  function void mk(); ch = new; q.push_back(null); q[0] = new; fx[1] = new; as[Z] = new; this.td = new; one = new; oz = new; endfunction
  function string show(); T x = new; T y; y = new; return $sformatf("%0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %s %0d %0d", ch.vw(), q[0].vw(), fx[1].vw(), as[Z].vw(), td.vw(), one.vw(), x.vw(), y.vw(), init.vw(), oz.vw(), ch.nm(), iz, bz); endfunction
  function string up(); return show(); endfunction
  static function T smk(); T x = new; return x; endfunction
  static function int so(); one = new; return one.vw(); endfunction
endclass
class N1 #(type T = Obj #(), int Z = 1) extends H #(T, Z); function string low(); return super.show(); endfunction endclass
class W1 #(type T = H #(), int Z = 9) extends T; function void mk1(); super.mk(); endfunction function string low(); return super.show(); endfunction endclass
class HH #(type T = Obj #(), int Z = 1) extends T; T ch; function void mk(); ch = new; endfunction function int w(); return ch.vw(); endfunction endclass
class O #(type T = Obj #(), type U = Obj #(2)) extends T;
  U u; H #(U, 2) h; H #(T, 3) ht;
  function string all(); u = new; h = new; h.mk(); ht = new; ht.mk(); return $sformatf("%0d %0d %0d", u.vw(), h.ch.vw(), ht.ch.vw()); endfunction
endclass
class C #(type T = Obj #()) extends Obj #(3); T ch = new; function void mk(); ch = new; endfunction endclass
module top;
  O #(Pl, Mid #(4)) o1 = new; O #(Mid #(4), Pl) o2 = new; C #(Pl) c1 = new;
  H #(Pl, 2) a = new; H #(Mid #(4), 3) b = new; H #(Obj #(6, "six"), 4) c = new; H #() d = new; N1 #(Mid #(5), 6) e = new; W1 #(H #(Mid #(4), 3)) f = new; W1 #(H #(Pl, 8), 5) g = new;
  H #(H #(Pl, 2), 3) hh = new; H #(H #(H #(Mid #(2), 4), 5), 6) h3 = new; HH #(HH #(Pl, 2), 3) i2 = new; HH #(HH #(HH #(Mid #(4), 2), 3), 4) i3 = new;
  initial begin
    a.mk(); b.mk(); c.mk(); d.mk(); e.mk(); f.mk1(); g.mk1(); hh.mk(); h3.mk(); i2.mk(); i3.mk();
    for (int i = 0; i < 80; i++) begin
      automatic string r[14]; if (i == 45) begin a.mk(); b.mk(); e.mk(); f.mk1(); hh.mk(); i2.mk(); i3.mk(); end
      r[0] = a.show(); r[1] = b.show(); r[2] = c.show(); r[3] = d.show(); r[4] = e.show(); r[5] = e.low(); r[6] = f.show(); r[7] = f.low(); r[8] = g.low(); r[9] = hh.show(); r[10] = h3.show();
      r[11] = $sformatf("%0d %0d", i2.w(), i3.w());
      r[12] = $sformatf("%0d %0d %0d", H #(Pl, 2)::so(), H #(Mid #(4), 3)::so(), H #(H #(Pl, 2), 3)::so());
      r[13] = $sformatf("%s, %s, %0d", o1.all(), o2.all(), c1.ch.vw()); if (i == 20) c1.mk();
      if (i % 40 == 0) foreach (r[n]) $display("T|%0d %0d: %s", i, n, r[n]);
    end
    a.ch = new; b.q[0] = new; hh.ch = new; i2.ch = new; i3.ch = new; $display("T|mod %0d %0d %0d %0d %0d", a.ch.vw(), b.q[0].vw(), hh.ch.vw(), i2.w(), i3.w());
  end
endmodule
