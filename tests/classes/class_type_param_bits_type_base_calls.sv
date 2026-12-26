// §8.13, §8.20, §8.25: a method of a class whose base is a type parameter runs with the object's own base,
// also when it is called through a variable of that class and the base of the default type has the same names
module top;
  class plain;
    localparam int J = 5;
    typedef enum int {L = 500} e_t;
    static function int sf(); return 50; endfunction
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
  endclass
  class C #(int W = 4);
    localparam int J = W * 3 + 1;
    typedef enum int {L = 600} e_t;
    static function int sf(); return 60; endfunction
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
  endclass
  class G #(type T = plain) extends T;
    static int made = 0;
    function int read(); return J + 1000; endfunction
    function int up(); return super.read(); endfunction
    function int loop(int n); int s; for (int i = 0; i < n; i++) s += J; return s; endfunction
    virtual function int vr(); return J + 2000; endfunction
    virtual function int vup(); return super.vr(); endfunction
    function int bare(); return loop(2) + read(); endfunction
    function int names(); return L + sf(); endfunction
    function int count(); return ++made; endfunction
    task late(output int x); #1 x = J; endtask
  endclass
  class M #(type T = plain) extends G #(T);
    function int own(); return J + 5000; endfunction
    function int mup(); return super.read(); endfunction
  endclass
  class N extends G #(C #(8));
    function int own(); return J + 7000; endfunction
  endclass

  class user;
    G #(C #(6)) g = new; M #(C #(7)) m = new; N n = new; G #() d = new; G #(C #(8)) b;
    function new(); b = n; endfunction
    function string ask(int k);
      int a[24];
      for (int i = 0; i < k; i++) begin
        a[0] = g.read(); a[1] = g.up(); a[2] = g.loop(2); a[3] = g.vr(); a[4] = g.vup(); a[5] = g.bare(); a[6] = g.names();
        a[7] = m.read(); a[8] = m.up(); a[9] = m.own(); a[10] = m.mup(); a[11] = m.vr(); a[12] = m.bare(); a[13] = m.names();
        a[14] = n.read(); a[15] = n.own(); a[16] = b.read(); a[17] = b.bare(); a[18] = b.names();
        a[19] = d.read(); a[20] = d.bare(); a[21] = d.vr(); a[22] = d.names();
      end
      ask = $sformatf("%0d %0d %0d %0d %0d %0d %0d |", a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
      ask = {ask, $sformatf(" %0d %0d %0d %0d %0d %0d %0d |", a[7], a[8], a[9], a[10], a[11], a[12], a[13])};
      ask = {ask, $sformatf(" %0d %0d %0d %0d %0d | %0d %0d %0d %0d", a[14], a[15], a[16], a[17], a[18], a[19], a[20], a[21], a[22])};
    endfunction
    function int one(); return g.read(); endfunction
    function int other(); return m.read(); endfunction
    function int counted(); return g.count(); endfunction
    task run(output int x, y, z); g.late(x); m.late(y); d.late(z); endtask
  endclass

  // a caller with a constant of the same name
  class named #(int W = 4);
    localparam int J = W + 100;
    G #(C #(6)) g = new; G #() d = new;
    function int one(); return g.read(); endfunction
    function string ask();
      return $sformatf("%0d %0d %0d %0d %0d | %0d %0d", J, g.read(), g.up(), g.bare(), g.names(), d.read(), d.names());
    endfunction
  endclass

  named #(1) k = new; user u = new, v = new; G #(C #(6)) g = new; M #(C #(7)) m = new;
  int x, y, z, w;
  initial begin
    x = u.one(); y = u.other();
    $display("T|returned %0d %0d", x, y);
    $display("T|methods %s", u.ask(2));
    x = k.one();
    $display("T|named %0d %s", x, k.ask());
    x = g.read(); y = g.up(); z = g.bare(); w = g.names();
    $display("T|variable %0d %0d %0d %0d", x, y, z, w);
    x = m.read(); y = m.own(); z = m.mup(); w = m.names();
    $display("T|variable %0d %0d %0d %0d", x, y, z, w);
    begin
      automatic G #(C #(6)) l = g;
      x = l.read(); y = l.names();
      $display("T|local %0d %0d", x, y);
    end
    u.run(x, y, z);
    $display("T|tasks %0d %0d %0d", x, y, z);
    x = u.counted(); y = g.count(); z = v.counted();
    $display("T|static %0d %0d %0d", x, y, z);
  end
endmodule
