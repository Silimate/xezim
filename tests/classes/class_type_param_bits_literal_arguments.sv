// Strings with the name of a parameter in them, and reals with a sign or a whole value.
class S #(string N = "d", real R = 1.5, int K = 1);
  real r = R;
  int k = K;
  string n = N;
  function string f(); return $sformatf("%s %s %.2f %.2f %0d", N, n, R * 2.0, r, k); endfunction
endclass
class X #(type T = S #(), int Z = 9) extends T; endclass
class A1 #(string N = "nn", int K = 4) extends X #(S #("K N", 1.0, K)); endclass
class A2 #(string N = "nn", int K = 4) extends X #(X #(S #("(N, K) K", 2.5, K), 3)); endclass
class A3 #(int K = 4, string N = "N, K)") extends X #(S #(N, 0.75, K)); endclass
class B1 #(string N = "p", real R = -0.5, int K = 7) extends X #(S #(N, R, K), 4); endclass
class B2 #(string N = "p", real R = -2.0) extends X #(X #(S #(N, R), 4), 5); endclass
class B3 #(string N = "p", real R = -(0.25), int K = 3) extends X #(S #(N, R, K + 1), 4); endclass
class B4 #(string N = "p", parameter R = -1.5) extends X #(S #(N, R), 4); endclass
// A whole real is no integer: `V / 2` keeps its fraction.
class U #(parameter V = 1); function string h(); return $sformatf("%.2f", V / 2); endfunction endclass
class D1 #(string N = "p", parameter V = 3.0) extends X #(U #(V), 4); endclass
class D2 #(parameter V = 3.0) extends U #(V * 1); endclass
class D3 #(real V = 3.0) extends X #(S #("m", -V)); endclass
// One specialization for each value of a parameter that has a type.
class W #(int I = 1, real R = 1.0); static int n; function void add(); n++; endfunction endclass
module top;
  A1 a1 = new;
  A1 #("K", 7) a2 = new;
  A2 a3 = new;
  A2 #("q", 9) a4 = new;
  A3 a5 = new;
  A3 #(6) a6 = new;
  B1 b1 = new;
  B1 #("z", -3.5, 8) b2 = new;
  B1 #("w") b3 = new;
  B2 b4 = new;
  B3 b5 = new;
  B4 b6 = new;
  D1 d1 = new;
  D1 #("q", 5.0) d2 = new;
  D1 #("r", -5.0) d3 = new;
  D2 d4 = new;
  D2 #(5.0) d5 = new;
  D3 d6 = new;
  D3 #(0.5) d7 = new;
  W #(2, 3.0) w1 = new;
  W #(2.0, 3) w2 = new;
  initial begin
    for (int i = 0; i < 80; i++) begin
      automatic string t[16];
      t[0] = a1.f();
      t[1] = a2.f();
      t[2] = a3.f();
      t[3] = a4.f();
      t[4] = a5.f();
      t[5] = a6.f();
      t[6] = b1.f();
      t[7] = b2.f();
      t[8] = b3.f();
      t[9] = b4.f();
      t[10] = b5.f();
      t[11] = b6.f();
      t[12] = {d1.h(), " ", d2.h(), " ", d3.h(), " ", d4.h(), " ", d5.h()};
      t[13] = d6.f();
      t[14] = d7.f();
      w1.add();
      w2.add();
      t[15] = $sformatf("%0d", w1.n + w2.n);
      if (i % 40 == 0) foreach (t[n]) $display("T|%0d: %s", n, t[n]);
    end
  end
endmodule
