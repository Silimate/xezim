// The base of a specialization is the default one of the same class.
class B0;
  int made = 1;
  function new(); made += 1; endfunction
  virtual function int depth(); return 0; endfunction
  virtual function int run(); return depth(); endfunction
  function int plain(); return 3; endfunction
  virtual task step(output int o); o = 1; endtask
endclass
class B1 extends B0; function int plain(); return 5; endfunction endclass
class L #(type T = B0) extends T;
  int own = 2;
  function new(); super.new(); made = made * 10 + own; endfunction
  virtual function int depth(); return 1 + super.depth(); endfunction
  virtual function int run(); return super.run() + 100; endfunction
  function int plain(); return 1 + super.plain(); endfunction
  function int bare(); return plain() * 10; endfunction
  function int by_this(); return this.plain() * 10; endfunction
  function int up(); return super.plain() * 1000 + bare() + by_this(); endfunction
  virtual task step(output int o); int k; super.step(k); o = k * 2 + 1; endtask
endclass
class M #(type T = B0) extends L #(T);
  function int plain(); return 7 + super.plain(); endfunction
  function int all(); return plain() * 10000 + this.plain() * 100 + super.bare(); endfunction
endclass
class user;
  L #(L #(B0)) a = new; L #(L #(L #(B0))) b = new; L #(L #(B1)) c = new; L #(L #()) d = new; M #(L #(B0)) m = new;
  function void show();
    int x, y, z;
    x = a.run(); y = b.run(); z = d.run(); $display("T|run %0d %0d %0d %0d", x, y, z, m.run());
    x = a.bare(); y = b.bare(); z = c.bare(); $display("T|bare %0d %0d %0d %0d", x, y, z, m.bare());
    x = a.by_this(); y = b.by_this(); z = c.by_this(); $display("T|this %0d %0d %0d", x, y, z);
    x = a.up(); y = b.up(); z = c.up(); $display("T|up %0d %0d %0d %0d", x, y, z, m.up());
    x = m.all(); $display("T|all %0d", x);
  endfunction
endclass
module top;
  L #(L #(B0)) a = new; L #(L #(L #(B0))) b = new; user u = new; int x, y;
  initial begin
    repeat (2) u.show();
    a.step(x); b.step(y);
    $display("T|top %0d %0d, %0d %0d, %0d %0d, %0d %0d", a.run(), b.run(), a.up(), b.up(), a.made, b.made, x, y);
  end
endmodule
