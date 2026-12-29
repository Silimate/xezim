// A base of a specialization is another one of the same class, with other arguments.
class B0;
  function int raw(); return 1; endfunction
  virtual function int kind(); return 1; endfunction
  function int bits(); return 0; endfunction
  function int constant(); return 0; endfunction
  function string name(); return ""; endfunction
endclass
class L #(type T = B0, int K = 1, type W = byte, string S = "d") extends T;
  localparam int J = K * 2;
  static int made;
  int tag = K, n;
  W v;
  function new(); made++; endfunction
  function int raw(); return super.raw() * 10 + K; endfunction
  virtual function int kind(); return super.kind() * 10 + K; endfunction
  function int bits(); return super.bits() * 100 + $bits(W); endfunction
  function int constant(); n++; return super.constant() * 100 + J; endfunction
  function string name(); return {super.name(), S}; endfunction
  function int own(); return tag * 100 + $bits(v) + made * 1000; endfunction
endclass
class P extends L #(L #(L #(B0, 2, shortint, "x"), 3, int, "y"), 4, longint, "z");
  function int up(); return super.raw(); endfunction
endclass
module top;
  L #(L #(B0, 2, shortint, "x"), 3, int, "y") b = new;
  L #(L #(L #(B0, 2, shortint, "x"), 3, int, "y"), 4, longint, "z") c = new;
  P p = new;
  L #(B0, 7) a = new;
  L #(L #(), 5) d = new;
  initial for (int i = 0; i < 80; i++) begin
    automatic string s;
    s = $sformatf("%0d %0d %0d %0d %0d, %0d %0d %0d %0d", a.raw(), b.raw(), c.raw(), p.up(), d.raw(), b.kind(), c.kind(), p.kind(), d.kind());
    s = {s, $sformatf(", %0d %0d %0d %0d", a.bits(), b.bits(), c.bits(), d.bits())};
    s = {s, $sformatf(", %0d %0d %0d %0d", a.constant(), b.constant(), c.constant(), d.constant())};
    s = {s, $sformatf(", %s %s %s %s, %0d %0d", a.name(), b.name(), c.name(), d.name(), b.own(), c.own())};
    if (i % 40 == 0) $display("T|%s", s);
  end
endmodule
