// Formals `T x` of a type parameter that is bound to an array or a queue.
package p;
  typedef logic [7:0] pa_t [3];
endpackage
typedef logic [7:0] arr_t [3];
typedef logic [7:0] dyn_t [];
typedef int q_t [$];
typedef arr_t alias_t;
class C #(type T = arr_t);
  function int count(T x); int n = 0; foreach (x[i]) n++; return n; endfunction
  function int sum(T x); int s = 0; foreach (x[i]) s += x[i]; return s; endfunction
  function int first(T x); return x[0]; endfunction
  static function int st(T x); return x[1] + 1; endfunction
  function int thru(T x); return first(x) + st(x); endfunction
  virtual function int vf(T x, int k); return x[k] * 2; endfunction
endclass
class D #(type T = arr_t) extends C #(T);
  function int g(T x); return super.vf(x, 1) + first(x); endfunction
endclass
class V #(type T = logic [7:0]);
  function int count(T x); int n = 0; foreach (x[i]) n += x[i]; return n; endfunction
endclass
module top;
  C c = new;
  C #(dyn_t) d = new;
  C #(q_t) q = new;
  C #(p::pa_t) pc = new;
  C #(alias_t) ac = new;
  D dc = new;
  D #(q_t) dq = new;
  V v = new;
  arr_t a;
  dyn_t dy;
  q_t qq;
  p::pa_t pa;
  alias_t al;
  initial begin
    dy = new[4];
    for (int i = 0; i < 80; i++) begin
      automatic string t[6];
      foreach (a[k]) begin
        a[k] = 8'(200 + i + k);
        pa[k] = 8'(i + 3 * k);
        al[k] = 8'(i + 5 * k);
      end
      foreach (dy[k]) dy[k] = 8'(i * k + 1);
      qq.push_back(i);
      t[0] = $sformatf("%0d %0d %0d %0d %0d %0d", c.count(a), c.sum(a), c.first(a), C#()::st(a), c.thru(a), c.vf(a, 2));
      t[1] = $sformatf("%0d %0d %0d %0d %0d", d.count(dy), d.sum(dy), d.first(dy), C#(dyn_t)::st(dy), d.vf(dy, 3));
      t[2] = $sformatf("%0d %0d %0d %0d", q.count(qq), q.sum(qq), q.first(qq), q.vf(qq, i));
      t[3] = $sformatf("%0d %0d %0d", pc.sum(pa), pc.first(pa), pc.vf(pa, 1));
      t[4] = $sformatf("%0d %0d %0d", ac.sum(al), ac.first(al), ac.vf(al, 1));
      t[5] = $sformatf("%0d %0d %0d", dc.g(a), dq.g(qq), v.count(8'(i)));
      if (i % 39 == 1) foreach (t[n]) $display("T|%0d: %s", n, t[n]);
    end
  end
endmodule
