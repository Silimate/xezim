// §10.8, §11.6.1: a class argument that calls a method is evaluated as wide as the parameter
module m #(parameter int K = 4);
  class S;
    static function logic [3:0] get(int x); return x[3:0]; endfunction
    static function logic signed [3:0] neg(int x); return x[3:0]; endfunction
    static function automatic int down(int x); return x == 0 ? 0 : down(x - 1); endfunction
    static function real half(int x); return x + 0.5; endfunction
    static function string name(int x); return x == 4 ? "four" : "other"; endfunction
  endclass
  class U #(int Q = 1); static function logic [3:0] get(); return Q[3:0]; endfunction endclass

  class I #(int N = 7);
    longint v = N; logic [N-1:0] x;
    static int made = 0;
    function int bits(); return $bits(x); endfunction
    function int count(); return ++made; endfunction
  endclass
  class I2 #(int M = 1, int N = 7); longint u = M, v = N; endclass
  class L #(longint N = 7); longint v = N; endclass
  class B #(logic [7:0] N = 7); longint v = N; endclass
  class Y #(byte N = 7); longint v = N; endclass
  class R #(parameter [7:0] N = 7); longint v = N; endclass
  class V #(int K = 8, logic [K-1:0] N = 7); longint v = N; endclass
  class X #(bit [1:0] N = 1); longint v = N; endclass
  class O #(parameter N = 7); longint v = N; int b = $bits(N); endclass
  class F #(real N = 7.25); real v = N; endclass
  class T #(string N = "seven"); string v = N; endclass

  // the operands are as wide as the parameter
  class E1 #(int W = 4) extends I #(S::get(W) + 4'd12); endclass
  class E2 #(int W = 4) extends I #(U #(W)::get() + 4'd12); endclass
  class E3 #(int W = 4) extends I #(.N(S::get(W) + 4'd12)); endclass
  class E4 #(int W = 4) extends I2 #(.N(S::get(W) + 4'd12), .M(S::get(W) * 4'd5)); endclass
  class E5 #(int W = 4) extends I #(~S::get(W)); endclass
  class E6 #(int W = 4) extends I #(-U #(W)::get()); endclass
  class E7 #(int W = 4) extends I #(S::get(W) << 2); endclass
  class E8 #(int W = 4) extends I #((S::get(W) + 4'd12) >> 1); endclass
  class E9 #(int W = 4) extends I #(W > 3 ? S::get(W) + 4'd12 : 1); endclass
  class E10 #(int W = 4) extends I #(S::neg(12) - 4'sd6); endclass
  class E11 #(int W = 4) extends I #(S::neg(12) + 4'd0); endclass
  // and no wider in the parts that have their own width
  class P1 #(int W = 4) extends I #({S::get(W) + 4'd12}); endclass
  class P2 #(int W = 4) extends I #({S::get(W) + 4'd12} + 4'd15); endclass
  class P3 #(int W = 4) extends I #(16'd1 << (S::get(W) + 4'd13)); endclass
  class P4 #(int W = 4) extends I #((S::get(W) + 4'd12) == 0); endclass
  class P5 #(int W = 4) extends I #(S::get(S::get(W) + 4'd13) + 4'd15); endclass
  // a comparison is as wide as its wider side, whatever the parameter
  class C1 #(int W = 4) extends I #((S::get(W) + 4'd12) == 4'd0); endclass
  class C2 #(int W = 4) extends I #(((S::get(W) + 4'd12) == 4'd0) + 4'd15); endclass
  class C3 #(int W = 4) extends I #((S::get(W) + 4'd12) < 4'd1 ? S::get(W) + 4'd12 : 5); endclass
  class C4 #(int W = 4) extends I #(({S::get(W)} + 4'd12) == 4'd0); endclass
  class C5 #(int W = 4) extends I #((S::neg(12) + 4'sd4) == 4'sd0); endclass
  class C6 #(int W = 4) extends I #(W > 9 ? (S::down(-1) + 4'd1 == 4'd0) : 3); endclass
  // §11.8.1: one operand without a sign makes all of them unsigned, also in the arm that is not taken
  class S1 #(int W = 4) extends I #((S::neg(13) >> 1) & S::get(W + 3)); endclass
  class S2 #(int W = 4) extends I #(W > 9 ? S::get(W) : S::neg(13)); endclass
  class S3 #(int W = 4) extends I #(W > 9 ? S::down(-1) : S::neg(13) + 4'sd1); endclass
  class S4 #(int W = 4) extends I #((7 - S::get(8)) & (~S::neg(W + 9))); endclass
  // the types of the parameter
  class T1 #(int W = 4) extends L #(S::get(W) - 4'd5); endclass
  class T2 #(int W = 4) extends L #(S::get(W) + 32'hffff_fffe); endclass
  class T3 #(int W = 4) extends B #(S::get(W) + 4'd12); endclass
  class T4 #(int W = 4) extends B #(S::get(W) - 4'd5); endclass
  class T5 #(int W = 4) extends Y #(~S::get(W)); endclass
  class T6 #(int W = 4) extends R #(S::get(W) + 4'd12); endclass
  class T7 #(int W = 4) extends V #(8, S::get(W) + 4'd12); endclass
  class T8 #(int W = 4) extends V #(.N(S::get(W) + 4'd12)); endclass
  class T9 #(int W = 4) extends X #((S::get(W) + 4'd14) >> 1); endclass
  // §6.20.2: one without a type or a range has the width of the argument
  class N1 #(int W = 4) extends O #(S::get(W) + 4'd12); endclass
  class N2 #(int W = 4) extends O #(S::get(W) + 4'd3); endclass
  class N3 #(int W = 4) extends F #(S::half(W) + 1); endclass
  class N4 #(int W = 4) extends F #(S::get(W) + 4'd12); endclass
  class N5 #(int W = 4) extends T #(S::name(W)); endclass
  // handed on to a base
  class H1 #(int W = 4) extends E1 #(S::get(W) + 4'd1); endclass
  class H2 #(int J = 7) extends I #(J); endclass
  class H3 #(int J = 7) extends I #(J + 1); endclass
  // a default and the ones after it
  class D1 #(int W = 4, int J = S::get(W) + 4'd12, int J2 = J + 1); int v = J, u = J2; endclass
  class D2 #(int W = 4, longint J = ~S::get(W)); longint v = J; endclass
  // nested classes
  class G #(int N = 7); class C; longint v = N; endclass endclass
  class GL #(longint N = 7); class C; longint v = N; endclass endclass
  G #(S::get(4) + 4'd12)::C g1; G #(~S::get(4))::C g2; GL #(S::get(4) - 4'd5)::C g3; G #({S::get(4) + 4'd12})::C g4;

  class Q #(int W = 4);
    localparam int J = S::get(W) + 4'd12;
    localparam longint JL = S::get(W) - 4'd5;
    localparam logic [3:0] JN = S::get(W) + 5'd13;
    I #(S::get(W) + 4'd12) a; L #(S::get(W) - 4'd5) b; I #(J) c; L #(JL) d; I #(J + S::get(W)) e; I #(JN) f; H2 #(S::get(W) + 4'd12) h; H3 #(S::get(W) + 4'd12) i;
    I #({S::get(W) + 4'd12}) j; O #(S::get(W) + 4'd12) k;
    function new(); a = new; b = new; c = new; d = new; e = new; f = new; h = new; i = new; j = new; k = new; endfunction
    function longint local_sum(); I #(S::get(W) + 4'd12) x = new; return x.v; endfunction
    function longint local_const(); I #(J) x = new; return x.v; endfunction
  endclass
  // constants and defaults that a method reads
  class K1 #(int W = 4, int D = S::get(W) + 4'd12);
    localparam int J = S::get(W) + 4'd12; localparam logic [W+3:0] NOT = ~S::get(W); localparam bit Z = (S::get(W) + 4'd12) == 4'd0;
    localparam logic [3:0] G = W; localparam int GS = G + 4'd12; localparam int GN = ~G;
    function int j(); return J; endfunction static function int sj(); return J; endfunction
    function string all(); return $sformatf("%0d %0d %0d %0d %0d %0d", J, NOT, Z, GS, GN, D); endfunction
  endclass
  class K2 #(int X = 4) extends K1 #(X); function int up(); return J; endfunction endclass
  class K3 extends K1 #(4); localparam int JZ = S::get(W) + 4'd12; function int z(); return JZ; endfunction function int up(); return J; endfunction endclass

  E1 #() e1 = new; E1 #(5) e1_5 = new; E2 #() e2 = new; E3 #() e3 = new; E4 #() e4 = new; E5 #() e5 = new; E6 #() e6 = new; E7 #() e7 = new; E8 #() e8 = new; E9 #() e9 = new; E10 #() e10 = new; E11 #() e11 = new;
  P1 #() p1 = new; P2 #() p2 = new; P3 #() p3 = new; P4 #() p4 = new; P5 #() p5 = new;
  C1 #() c1 = new; C1 #(5) c1_5 = new; C2 #() c2 = new; C3 #() c3 = new; C4 #() c4 = new; C5 #() c5 = new; C6 #() c6 = new;
  K1 #() k1 = new; K1 #(5) k1_5 = new; K2 #(5) k2 = new; K3 k3 = new;
  S1 #() s1 = new; S2 #() s2 = new; S3 #() s3 = new; S4 #() s4 = new;
  T1 #() t1 = new; T2 #() t2 = new; T3 #() t3 = new; T4 #() t4 = new; T5 #() t5 = new; T6 #() t6 = new; T7 #() t7 = new; T8 #() t8 = new; T9 #() t9 = new;
  N1 #() n1 = new; N2 #() n2 = new; N3 #() n3 = new; N4 #() n4 = new; N5 #() n5 = new;
  H1 #() h1 = new; H2 #(S::get(4) + 4'd12) h2 = new; H3 #(S::get(4) + 4'd12) h3 = new; D1 #() d1 = new; D1 #(5) d1_5 = new; D2 #() d2 = new;
  Q #() q = new; I #(16) same = new; I #(S::get(4) + 4'd12) made = new; O #(S::get(4) + 4'd12) own = new;

  initial begin
    g1 = new; g2 = new; g3 = new; g4 = new;
    $display("T|sum %0d %0d %0d %0d %0d %0d", e1.v, e1_5.v, e2.v, e3.v, e4.v, e4.u);
    $display("T|operators %0d %0d %0d %0d %0d %0d %0d", e5.v, e6.v, e7.v, e8.v, e9.v, e10.v, e11.v);
    $display("T|own width %0d %0d %0d %0d %0d", p1.v, p2.v, p3.v, p4.v, p5.v);
    $display("T|comparison %0d %0d %0d %0d %0d %0d %0d", c1.v, c1_5.v, c2.v, c3.v, c4.v, c5.v, c6.v);
    $display("T|sign %0d %0d %0d %0d", s1.v, s2.v, s3.v, s4.v);
    $display("T|types %0d %0d %0d %0d %0d %0d %0d %0d %0d", t1.v, t2.v, t3.v, t4.v, t5.v, t6.v, t7.v, t8.v, t9.v);
    $display("T|no type %0d %0d %0d %0d %0.1f %0.1f %s", n1.v, n1.b, n2.v, n2.b, n3.v, n4.v, n5.v);
    $display("T|handed on %0d %0d %0d", h1.v, h2.v, h3.v);
    $display("T|default %0d %0d %0d %0d %0d", d1.v, d1.u, d1_5.v, d1_5.u, d2.v);
    $display("T|nested %0d %0d %0d %0d", g1.v, g2.v, g3.v, g4.v);
    $display("T|property %0d %0d %0d %0d %0d", q.a.v, q.b.v, q.j.v, q.k.v, q.k.b);
    $display("T|constant %0d %0d %0d %0d", q.c.v, q.d.v, q.e.v, q.f.v);
    $display("T|property handed on %0d %0d", q.h.v, q.i.v);
    $display("T|local %0d %0d", q.local_sum(), q.local_const());
    $display("T|new %0d %0d %0d", made.v, own.v, own.b);
    $display("T|bits %0d %0d", e1.bits(), e1_5.bits());
    $display("T|in methods %0d %0d %0d %0d", k1.j(), k1_5.j(), K1 #(4)::sj(), K1 #(5)::sj());
    $display("T|in methods %s", k1.all()); $display("T|in methods %s", k1_5.all());
    $display("T|in subclasses %0d %0d %0d %0d", k2.up(), k2.j(), k3.up(), k3.z());
    $display("T|one specialization %0d", same.count()); $display("T|one specialization %0d", made.count());
  end
endmodule
module top; m #(4) u(); endmodule
