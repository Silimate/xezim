// Elements of queues, arrays and associative arrays have the width that the
// object's specialization gives them, also once a method is compiled.
class C #(type T = logic [2:0], int W = 3);
  T qt [$]; T at [3]; T mt [int];
  logic [W-1:0] qw [$]; logic [W-1:0] aw [3]; logic [W-1:0] mw [int];
  logic [$bits(T)-1:0] qb [$]; logic [$bits(T)-1:0] ab [3]; logic [$bits(T)-1:0] mb [int];
  function void put(longint x); qt.push_front(x); qw.push_front(x); qb.push_front(x); mt[0] = x; mw[0] = x; mb[0] = x; endfunction
  function string sums();
    longint a, b, c;
    at[2] = qt[0] + mt[0]; aw[2] = qw[0] + mw[0]; ab[2] = qb[0] + mb[0];
    a = qt[0] + at[2]; b = qw[0] + aw[2]; c = qb[0] + ab[2];
    return $sformatf("%h %h %h %0d %0d %0d", at[2], aw[2], ab[2], a, b, c);
  endfunction
  function string tests();
    int n; n = (qt[0] == mt[0]) + 2 * (qw[0] == mw[0]) + 4 * (qb[0] == mb[0]) + 8 * (qb[0] > ab[2]) + 16 * (qw[0] > aw[2]);
    return $sformatf("%0d", n);
  endfunction
endclass
class C1 extends C #(shortint, 16); endclass
class C2 extends C #(logic [9:0], 10); endclass
class C3 extends C #(int, 32); endclass
class C4 extends C; endclass
class C5 extends C2; endclass
class D #(type T = int);
  T q [$]; T a [2]; T m [int]; T t;
  function int go(T x, int k);
    if (q.size() < 3) q.push_back(x);
    a[1] = q[0]; m[k] = a[1]; t = m[k];
    return (q[0] == a[1]) + 2 * (m[k] == x) + 4 * (t == q[0]) + 8 * (q[0] != m[k]);
  endfunction
endclass
class D1 extends D #(real); endclass
class D2 extends D #(string); endclass
class D3 extends D #(byte); endclass
module top;
  string line; int x;
  C #(shortint, 16) o = new; C #() d = new; C1 c1 = new; C2 c2 = new; C3 c3 = new; C4 c4 = new; C5 c5 = new;
  D #(real) r = new; D #(int) i = new; D1 d1 = new; D2 d2 = new; D3 d3 = new;
  `define SHOW(x) line = x; if (n < 2 || n == 39) $display("T|%s", line);
  `define ALL(name, x) x.put(v); `SHOW($sformatf("%s %s", name, x.sums())) `SHOW($sformatf("%s %s", name, x.tests()))
  initial begin
    for (int n = 0; n < 40; n++) begin
      automatic int v = 777 + n * 4321;
      `ALL("o", o) `ALL("d", d) `ALL("c1", c1) `ALL("c2", c2) `ALL("c3", c3) `ALL("c4", c4) `ALL("c5", c5)
      `SHOW($sformatf("t %0d %0d %0d %0d %0d", r.go(2.75, n), i.go(20000, n), d1.go(2.75, n), d2.go("a longer string", n), d3.go(-5, n)))
    end
    $finish;
  end
endmodule
