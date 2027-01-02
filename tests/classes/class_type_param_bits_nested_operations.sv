// Operations on real parameters in the arguments of a nested class, one and two levels
// deep, in an `extends` and in the type of a member.
class S #(int K = 1, real R = 1.5, parameter U = 2);
  real r = R;
  function string f(); return $sformatf("%0d %.3f %.3f %.3f", K, R, r, U / 2.0); endfunction
endclass
class X #(type T = S #(), int Z = 9) extends T;
endclass
class A1 #(real V = 4.0) extends X #(S #(1, V + 1));
endclass
class A2 #(real V = 4.0) extends X #(X #(S #(V * 2, V / 3), 3));
endclass
class A3 #(real V = -4.0) extends X #(S #(1, -V));
endclass
class A4 #(parameter V = 4.0) extends X #(S #(2, V + 1, V - 1));
endclass
class A5 #(real V = 4.0, int M = 3) extends X #(X #(S #(M, V > 2.5 ? V : 0.5, (V + M) * 2)));
endclass
class A6 #(real V = 4.0, string N = "V + 1.5") extends X #(S #(V > 2.5, V * 0.5 - 1, V));
endclass
class M #(real V = 4.0);
  X #(S #(1, V + 1)) a = new;
  X #(S #(V + 1, V / 3, V * 2), V) b = new;
endclass
module top;
  A1 a1 = new;
  A1 #(6.0) a2 = new;
  A1 #(6.5) a3 = new;
  A2 b1 = new;
  A2 #(6.0) b2 = new;
  A3 c1 = new;
  A3 #(6.0) c2 = new;
  A4 d1 = new;
  A4 #(6.0) d2 = new;
  A5 e1 = new;
  A5 #(1.0) e2 = new;
  A6 f1 = new;
  A6 #(1.0) f2 = new;
  M g1 = new;
  M #(6.0) g2 = new;
  initial begin
    for (int i = 0; i < 80; i++) begin
      automatic string t[15];
      t[0] = a1.f();
      t[1] = a2.f();
      t[2] = a3.f();
      t[3] = b1.f();
      t[4] = b2.f();
      t[5] = c1.f();
      t[6] = c2.f();
      t[7] = d1.f();
      t[8] = d2.f();
      t[9] = e1.f();
      t[10] = e2.f();
      t[11] = f1.f();
      t[12] = f2.f();
      t[13] = {g1.a.f(), " ", g1.b.f()};
      t[14] = {g2.a.f(), " ", g2.b.f()};
      if (i % 79 == 0) foreach (t[n]) $display("T|%0d: %s", n, t[n]);
    end
  end
endmodule
