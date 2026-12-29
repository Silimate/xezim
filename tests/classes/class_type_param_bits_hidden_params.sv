// A base class and one below it have a parameter, a constant or a property of one name.
class base #(int WIDTH = 8);
  int n;
  localparam int TWICE = WIDTH * 2;
  function int w(); n++; return WIDTH; endfunction
  function int sum(int k); return WIDTH * k + this.n * 0; endfunction
  function int twice(); n++; return TWICE; endfunction
  virtual function int v(); n++; return WIDTH + 1; endfunction
endclass
class wide #(int WIDTH = 8) extends base #(WIDTH * 2);
  function int ww(); return w() + WIDTH; endfunction
  function int both(); return super.w() * 100 + WIDTH; endfunction
  virtual function int v(); return super.v() * 1000 + WIDTH; endfunction
endclass
class wider #(int WIDTH = 3) extends wide #(WIDTH + 1);
  function int www(); return ww() * 100 + WIDTH; endfunction
endclass
class prop extends base #(4);
  int WIDTH = 77;
  function int own(); return WIDTH; endfunction
endclass
class cons extends base #(6);
  localparam int WIDTH = 55, TWICE = 9;
  function int own(); return WIDTH + TWICE; endfunction
endclass
class stat extends base #(12);
  static int WIDTH = 5;
endclass
class named #(string N = "base", real R = 1.5, bit [3:0] M = 3, logic signed [7:0] S = -3, longint L = 64'h1_0000_0001);
  function string name(); return N; endfunction
  function real twice(); return R * 2.0; endfunction
  function longint sum(); return int'(M) + S * 2 + L; endfunction
endclass
class leaf #(string N = "leaf", real R = 9.25, bit [3:0] M = 12, logic signed [7:0] S = 100, longint L = 5) extends named #("arg", 2.5, 6, -50, 64'h2_0000_0000);
  function string both(); return $sformatf("%s %s %.2f %.2f %0h", name(), N, twice(), R, sum()); endfunction
endclass
class plain #(string N = "plain", real R = 7.5, bit [3:0] M = 1, logic signed [7:0] S = 1, longint L = 5) extends named;
  function string both(); return $sformatf("%s %s %.2f %.2f %0h", name(), N, twice(), R, sum()); endfunction
endclass
module top;
  wide #(16) a = new; wide b = new; wider #(5) c = new; prop p = new; cons k = new; stat s = new; base #(30) z = new; base d;
  leaf #("own") l = new; plain q = new;
  initial begin
    for (int i = 0; i < 80; i++) begin
      automatic int r[12];
      r[0] = a.w(); r[1] = a.ww(); r[2] = a.both(); r[3] = b.w(); r[4] = c.w(); r[5] = c.www();
      r[6] = p.w() * 100 + p.own(); r[7] = k.w() * 100 + k.own(); r[8] = s.w();
      r[9] = z.w(); r[10] = a.sum(3) + p.sum(3); r[11] = a.twice() * 100 + k.twice();
      if (i % 40 == 0) $display("T|%0d %0d %0d %0d %0d %0d, %0d %0d %0d, %0d %0d %0d, %0d %0d", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], r[10], r[11], a.v(), c.v());
      if (i % 40 == 0) $display("T|%s, %s", l.both(), q.both());
    end
  end
endmodule
