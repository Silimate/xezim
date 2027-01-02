// Two levels of one class in an object: each has its own properties, with its own parameters.
class I #(int A = 1); int a = A; endclass
class N #(type T = I #(), int M = 2) extends T;
  int m = M, own = value(), body;
  I #(M) part = new, late;
  string s;
  function new(); body = M * 10; late = new; s = $sformatf("s%0d", M); endfunction
  function int value(); return M; endfunction
  function int inner(); return part.a * 100 + late.a; endfunction
  function void put(int v); body = v; endfunction
  function string f(); return $sformatf("%0d %0d %0d %s", m, own, body, s); endfunction
endclass
class NV #(type T = I #(), int M = 2) extends T;
  int m = M;
  virtual function int value(); return M * 100 + m; endfunction
endclass
class R #(int M = 2, type T = I #()) extends T; int m; function new(); m = M; endfunction endclass
// A class between the levels, so that a handle of its type can have the object.
class D extends N #(I #(4), 5);
  function string g(); return $sformatf("%0d %0d %s", m, body, super.f()); endfunction
endclass
class E extends N #(D, 6); endclass
class H;
  N #(D, 6) outer = new;
  N #(I #(4), 5) inner;
  function new(); D d = outer; inner = d; endfunction
  function string f(); return $sformatf("%0d %0d %0d %0d", outer.m, inner.m, outer.part.a, inner.part.a); endfunction
endclass
// Elements of collections of handles, each with the level of its own type.
class C;
  N #(I #(4), 5) q[$], f[2];
  N #(D, 6) as[int];
  function void put(E e); D d = e; q.push_back(d); f[1] = d; as[3] = e; endfunction
  function string s(); return $sformatf("%0d %0d %0d|%0d", q[0].m, f[1].m, as[3].m, this.q[0].m); endfunction
endclass
module top;
  typedef N #(I #(4), 5) one_t;
  typedef N #(D, 6) two_t;
  typedef N #(E, 7) three_t;
  one_t one, plain = new;
  two_t two = new, mid, list[$];
  three_t three = new;
  N #(N #(), 6) by_default = new;
  N #(N #(I #(4), 5), 6) direct = new;
  N #(D, 6) row[2];
  D d;
  E e;
  NV #(NV #(I #(4), 5), 6) v = new;
  R #(6, R #(5, I #(4))) r = new;
  H h = new;
  C c = new;
  N #(I #(4), 5) mq[$];
  N #(D, 6) md[];
  N #(E, 7) ma[string];
  function automatic int both(one_t x, two_t y); return x.m * 100 + y.m; endfunction
  initial begin
    d = two;
    one = d;
    e = three;
    mid = e;
    list.push_back(two);
    row[1] = two;
    c.put(e);
    mq.push_back(d);
    md = new[2];
    md[1] = e;
    ma["x"] = three;
    for (int i = 0; i < 80; i++) begin
      automatic string t[10];
      two.body = 60;
      one.body = 50;
      t[0] = $sformatf("%0d %0d %0d %s|%s|%0d %0d %0d", two.m, two.own, two.body, two.s, two.f(), two.part.a, two.late.a, two.inner());
      t[1] = $sformatf("%0d %0d %0d %s|%0d %0d", one.m, one.own, one.body, one.s, one.part.a, one.late.a);
      t[2] = $sformatf("%0d %0d %0d %s|%s|%0d", three.m, three.own, three.body, three.s, three.f(), three.part.a);
      t[3] = $sformatf("%0d %0d %0d %s|%0d", mid.m, mid.own, mid.body, mid.s, mid.part.a);
      t[4] = $sformatf("%0d %0d %0d|%0d %0d|%0d", plain.m, plain.body, plain.part.a, by_default.m, by_default.part.a, both(d, two));
      t[5] = $sformatf("%s|%0d %0d|%s|%0d", direct.f(), direct.m, direct.part.a, d.g(), e.m);
      t[6] = $sformatf("%0d %0d|%0d %0d %0d|%s", list[0].m, row[1].m, v.m, v.value(), r.m, h.f());
      two.put(3);
      one.body = 4;
      two.body += 10;
      one.body++;
      t[7] = $sformatf("%0d %0d", two.body, one.body);
      t[8] = $sformatf("%s|%0d %0d %0d", c.s(), c.q[0].m, c.f[1].m, c.as[3].m);
      t[9] = $sformatf("%0d %0d %0d", mq[0].m, md[1].m, ma["x"].m);
      if (i % 40 == 0) foreach (t[n]) $display("T|%0d: %s", n, t[n]);
    end
  end
endmodule
