// §6.20.4, §8.25: a method reads a constant of its class as the object's class has it
module top;
  class plain;
    localparam int J = 5;
    static int made = 3;
    function int read(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
    function int count(); return ++made; endfunction
  endclass
  class deeper extends plain;
    localparam int K = J * 2;
    function int own(int n); int s; for (int i = 0; i < n; i++) s += J * 100 + K; return s; endfunction
  endclass

  class C #(int W = 4);
    localparam int J = W * 3 + 1;
    localparam logic [W+3:0] V = ~W;
    static int made = W;
    function int read(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
    function int mask(int n); int s; for (int i = 0; i < n; i++) s ^= V; return s; endfunction
    function int count(); return ++made; endfunction
  endclass
  class fixed extends C #(7);
    function int own(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
    function int own_mask(int n); int s; for (int i = 0; i < n; i++) s ^= V; return s; endfunction
  endclass
  class below extends fixed;
    function int last(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  class mapped #(int Q = 3) extends C #(Q + 1);
    function int own(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
    function int own_mask(int n); int s; for (int i = 0; i < n; i++) s ^= V; return s; endfunction
  endclass
  class over #(int R = 1) extends fixed;
    function int last(int n); int s; for (int i = 0; i < n; i++) s += J + R; return s; endfunction
  endclass
  // the base is the argument
  class G #(type T = int) extends T;
    function int own(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
  endclass
  class two #(type T = int, int R = 1) extends T;
    localparam int L = R + 40;
    function int own(int n); int s; for (int i = 0; i < n; i++) s += J * 100 + L; return s; endfunction
  endclass

  // the specialization of this class is active when it calls the others
  class caller #(int Z = 4);
    localparam int A = Z + 100;
    plain p = new; deeper d = new; C #(5) c = new; fixed f = new; mapped #(5) m = new; G #(C #(6)) g = new; G #(fixed) h = new;
    function string ask(int n);
      string s;
      s = $sformatf("%0d: %0d %0d", A, p.read(n), d.own(n));
      s = {s, $sformatf(" | %0d %0d | %0d %0d", c.read(n), c.mask(n), f.read(n), f.own(n))};
      s = {s, $sformatf(" | %0d %0d | %0d %0d | %0d %0d: %0d", m.read(n), m.own(n), g.read(n), g.own(n), h.read(n), h.own(n), A)};
      return s;
    endfunction
  endclass

  plain p = new; deeper d = new; C #(5) c = new; C #(6) c6 = new; fixed f = new; below b = new; mapped #(5) m = new; over #(2) o = new;
  G #(C #(6)) g = new; G #(fixed) gf = new; G #(plain) gp = new; G #(mapped #(8)) gm = new;
  two #(C #(6), 2) t = new; two #(plain, 3) tp = new;
  caller #(1) k = new; caller #(2) k2 = new;
  int x;
  initial begin
    $display("T|plain %0d %0d %0d", p.read(3), d.read(3), d.own(3));
    $display("T|argument %0d %0d %0d %0d", c.read(3), c6.read(3), c.mask(3), c6.mask(3));
    $display("T|fixed %0d %0d %0d %0d", f.read(3), f.own(3), f.mask(3), f.own_mask(3));
    $display("T|below %0d %0d %0d %0d", b.read(3), b.last(3), o.own(3), o.last(3));
    $display("T|mapped %0d %0d %0d %0d", m.read(3), m.own(3), m.mask(3), m.own_mask(3));
    $display("T|type %0d %0d | %0d %0d | %0d %0d | %0d %0d", g.read(3), g.own(3), gf.read(3), gf.own(3), gp.read(3), gp.own(3), gm.read(3), gm.own(3));
    $display("T|two arguments %0d %0d %0d %0d", t.read(3), t.own(3), tp.read(3), tp.own(3));
    $display("T|called %s", k.ask(3));
    $display("T|called %s", k2.ask(3));
    x = c.count(); x = c6.count(); x = p.count(); x = d.count(); x = f.count(); x = m.count(); x = g.count();
    $display("T|statics %0d %0d %0d %0d %0d", c.made, c6.made, p.made, f.made, x);
  end
endmodule
