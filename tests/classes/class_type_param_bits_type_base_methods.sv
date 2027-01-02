// Calls of methods that the class of a type parameter has, from compiled methods.
module top;
  class plain;
    int id = 1;
    function int read(); return id * 10 + 1; endfunction
    function int add(int a, int b = 7); return id + a + b; endfunction
    static function int sf(int k); return k + 1; endfunction
    task step(output int o); o = id + 100; endtask
  endclass
  class other;
    int id = 2;
    function int read(); return id * 10 + 2; endfunction
    function int add(int a, int b = 8); return id * 2 + a + b; endfunction
    static function int sf(int k); return k + 2; endfunction
    task step(output int o); o = id + 200; endtask
  endclass
  class below extends other;
    function int read(); return id * 10 + 3; endfunction
    static function int sf(int k); return k + 3; endfunction
  endclass
  class G #(type T = plain) extends T;
    function int bare(); int s; for (int i = 0; i < 2; i++) s += read() + sf(i); return s; endfunction
    function int up(); return super.read(); endfunction
    function int args(); return add(1) + add(1, 2); endfunction
    task go(output int o); step(o); endtask
  endclass
  class M #(type T = plain) extends G #(T);
    function int deep(); return bare() + read() + sf(5); endfunction
  endclass
  class leaf extends G #(other);
    function int read(); return 1000; endfunction
  endclass
  class user;
    G #() d = new; G #(other) g = new; G #(below) b = new; M #(below) m = new; M #() n = new; leaf l = new;
    G #(other) up;
    function void ask();
      int s0, s1, s2, s3, s4, s5, s6;
      up = l;
      s0 = d.read(); s1 = g.read(); s2 = b.read(); s3 = m.read(); s4 = n.read(); s5 = l.read(); s6 = up.read();
      $display("T|read %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s0 = d.sf(1); s1 = g.sf(1); s2 = b.sf(1); s3 = m.sf(1); s4 = n.sf(1); s5 = l.sf(1); s6 = up.sf(1);
      $display("T|static %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s0 = d.bare(); s1 = g.bare(); s2 = b.bare(); s3 = m.bare(); s4 = n.bare(); s5 = l.bare(); s6 = up.bare();
      $display("T|bare %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s0 = d.up(); s1 = g.up(); s2 = b.up(); s3 = m.up(); s4 = n.up(); s5 = l.up(); s6 = up.up();
      $display("T|super %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s0 = d.args(); s1 = g.args(); s2 = b.args(); s3 = m.args(); s4 = n.args(); s5 = l.args(); s6 = up.args();
      $display("T|args %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s0 = d.add(3); s1 = g.add(3); s2 = b.add(3); s3 = m.add(3); s4 = n.add(3); s5 = l.add(3); s6 = up.add(3);
      $display("T|default %0d %0d %0d %0d %0d %0d %0d", s0, s1, s2, s3, s4, s5, s6);
      s3 = m.deep(); s4 = n.deep();
      $display("T|deep %0d %0d", s3, s4);
    endfunction
    task run();
      int s0, s1, s2;
      d.go(s0); g.go(s1); m.go(s2);
      $display("T|task %0d %0d %0d", s0, s1, s2);
    endtask
  endclass
  user u = new;
  initial begin
    for (int i = 0; i < 3; i++) u.ask();
    u.run();
  end
endmodule
