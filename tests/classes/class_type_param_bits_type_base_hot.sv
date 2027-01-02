// §8.13, §8.25: the reads of class_type_param_bits_type_base_calls.sv in loops of 200 calls each, long enough for a
// method that starts interpreted to be compiled on the way. Each line has the number of wrong reads per form.
module top;
  class plain;
    localparam int J = 5;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
    static function int sf(); return J + 50; endfunction
  endclass
  class other;
    localparam int J = 19;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
    static function int sf(); return J + 50; endfunction
  endclass
  class C #(int W = 4);
    localparam int J = W * 3 + 1;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
    static function int sf(); return J + 50; endfunction
  endclass
  class E #(int W = 4) extends C #(9);
    localparam int J = W * 100;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
    static function int sf(); return J + 50; endfunction
  endclass
  class G #(type T = plain) extends T;
    function int own(); return J; endfunction
    function int up(); return super.read(); endfunction
    function int sum(); int s; for (int i = 0; i < 3; i++) s += J; return s; endfunction
    virtual function int vr(); return super.vr() + J; endfunction
    function int through(); return own() + sf(); endfunction
  endclass
  class M #(type T = plain) extends G #(T);
    function int mine(); return J + own(); endfunction
  endclass

  // o: the object, v: its J
`define ADD(b, x, w) if ((x) != (w)) b++;
`define READS(o, v) `METHODS(o, v) `ADD(bad[6], o.sf(), v + 50)
`define METHODS(o, v) \
    `ADD(bad[0], o.own(), v) `ADD(bad[1], o.read(), v) `ADD(bad[2], o.up(), v) `ADD(bad[3], o.sum(), 3 * (v)) \
    `ADD(bad[4], o.vr(), 2 * (v)) `ADD(bad[5], o.through(), 2 * (v) + 50)
`define SHOW(name) \
    $display("T|%s: %0d %0d %0d %0d %0d %0d %0d", name, bad[0], bad[1], bad[2], bad[3], bad[4], bad[5], bad[6]);

  // a caller with a constant of the same name
  class named #(int W = 4);
    localparam int J = W + 100;
    G #(other) g = new; G #(C #(6)) c = new; G #(E #(6)) e = new; G #() d = new; M #(C #(7)) m = new;
    function void ask(int n);
      int bad[8];
      for (int i = 0; i < n; i++) begin `READS(g, 19) end
      `SHOW("class, plain base")
      bad = '{default: 0};
      for (int i = 0; i < n; i++) begin `READS(c, 19) end
      `SHOW("class, base with a parameter")
      bad = '{default: 0};
      for (int i = 0; i < n; i++) begin `READS(e, 600) end
      `SHOW("class, two levels")
      bad = '{default: 0};
      for (int i = 0; i < n; i++) begin `READS(d, 5) end
      `SHOW("class, default")
      bad = '{default: 0};
      for (int i = 0; i < n; i++) begin `READS(m, 22) `ADD(bad[7], m.mine(), 44) end
      `SHOW("class, derived")
      $display("T|class, own: %0d %0d", bad[7], J);
    endfunction
  endclass
  // one without parameters, whose loop goes through several specializations
  class mixed;
    G #(other) g = new; G #(C #(8)) c = new; G #(C #(10)) k = new; G #() d = new;
    function void ask(int n);
      int bad[8];
      for (int i = 0; i < n; i++) begin `READS(g, 19) `READS(c, 25) `READS(k, 31) `READS(d, 5) end
      `SHOW("plain class, in turn")
    endfunction
  endclass

  named #(1) a = new; mixed b = new; G #(other) g = new; G #(C #(12)) c = new; G #() d = new;
  int bad[8];
  initial begin
    a.ask(200);
    b.ask(200);
    for (int i = 0; i < 200; i++) begin `METHODS(g, 19) `METHODS(d, 5) end
    `SHOW("module, plain base")
    bad = '{default: 0};
    for (int i = 0; i < 200; i++) begin `METHODS(c, 37) end
    `SHOW("module, base with a parameter")
  end
endmodule
