// The parameters of a base that is several `extends T` below the class of the object.
class G #(int W = 4, string S = "g", type E = byte, real R = 1.5);
  static int made;
  int tag = W, own = value(), n;
  string text = S;
  logic [W-1:0] v;
  int row[W];
  localparam int J = W * 3;
  function new(); made++; n = W; endfunction
  function int value(); return W; endfunction
  function string f(); return $sformatf("%0d %0d %0d %0d %0d", W * 10, this.W, J, $bits(v), $size(row)); endfunction
  function string g(); return $sformatf("%s %s %0d %.2f", S, text, $bits(E), R * 2.0); endfunction
  function string h(); return $sformatf("%0d %0d %0d %0d", tag, own, n, made); endfunction
endclass
class D extends G #(9, "d", int, 2.5); endclass
class X #(type T = G #(3), int Z = 1) extends T;
  function int z(); return Z; endfunction
  function string g(); return $sformatf("%s,%0d", super.g(), Z); endfunction
endclass
class Y extends X #(X #(G #(5, "y", shortint), 2)); endclass
class K1 #(int A = 2, type U = int) extends X #(G #(A + 1, "k", U), A); endclass
class K2 #(int A = 2, type U = int) extends X #(X #(G #(12 - A, "l", U), A * 2), A); endclass
class K3 #(int A = 2, string N = "n") extends X #(X #(G #(.W(A), .S(N)), A), A); endclass
class K4 #(int A = 5) extends K1 #(A * 3, logic [A:0]); endclass
// The names of the parameters are those of the base.
class V #(int W = 20) extends X #(G #(W + 1), W);
  function string h(); return $sformatf("%0d %s", W, super.h()); endfunction
endclass
module top;
  X #(X #(G #(6, "a", shortint, 0.5), 3), 4) a = new;
  X #(X #(X #(G #(7, "b", int), 3), 4), 5) b = new;
  X #(G #(8, "c", longint), 3) c = new;
  X #(X #()) d = new;
  X #(X #(D)) e = new;
  Y y = new;
  K1 #(10) k1 = new;
  K2 #(-10, shortint) k2 = new;
  K3 #(12, "nn") k3 = new;
  K4 #() k4 = new;
  V #(5) v5 = new;
  V #() v = new;
  G #(6, "a", shortint, 0.5) base;
  initial begin
    base = a;
    for (int i = 0; i < 80; i++) begin
      automatic string r[12];
      r[0] = $sformatf("%s|%s|%s", a.f(), a.g(), a.h());
      r[1] = $sformatf("%s|%s|%s", b.f(), b.g(), b.h());
      r[2] = $sformatf("%s|%s|%s", c.f(), c.g(), c.h());
      r[3] = $sformatf("%s|%s|%s", d.f(), d.g(), d.h());
      r[4] = $sformatf("%s|%s|%s", e.f(), e.g(), e.h());
      r[5] = $sformatf("%s|%s|%s", y.f(), y.g(), y.h());
      r[6] = $sformatf("%s|%s|%s", k1.f(), k1.g(), k1.h());
      r[7] = $sformatf("%s|%s|%s", k2.f(), k2.g(), k2.h());
      r[8] = $sformatf("%s|%s|%s", k3.f(), k3.g(), k3.h());
      r[9] = $sformatf("%s|%s|%s", k4.f(), k4.g(), k4.h());
      r[10] = $sformatf("%s|%s", v5.h(), v.h());
      r[11] = $sformatf("%s|%s|%0d", base.f(), base.g(), a.z());
      if (i % 40 == 0) foreach (r[n]) $display("T|%0d: %s", n, r[n]);
    end
  end
endmodule
