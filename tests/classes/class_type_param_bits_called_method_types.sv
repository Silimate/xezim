// The formals and the result of a method are written in its class, whatever
// class has the call.
class leaf #(int K = 1);
  function int k(); return K; endfunction
endclass
class box #(int W = 6);
  class cell_c #(int K = 1);
    function int k(); return W * 100 + K; endfunction
  endclass
  function int formal(cell_c #(3) x); x = new; return x.k(); endfunction
  function cell_c #(5) result(); result = new; endfunction
  task timed(cell_c #(7) x, output int y); x = new; #1 y = x.k(); endtask
  static function int stat(cell_c #(2) x); x = new; return x.k(); endfunction
endclass
class unit;
  function int formal(leaf #(3) x); x = new; return x.k(); endfunction
  function leaf #(7) result(); result = new; endfunction
  task timed(leaf #(4) x, output int y); x = new; #1 y = x.k(); endtask
endclass
class plain;
  box #(9) p;
  unit u;
  int y, z;
  function int a(); p = new; return p.formal(null); endfunction
  function int b(); box #(9)::cell_c #(5) r; p = new; r = p.result(); return r.k(); endfunction
  function string c(); u = new; return $sformatf("%0d %0d", u.formal(null), u.result().k()); endfunction
  function int e(); p = new; return p.stat(null); endfunction
  task d(); p = new; u = new; p.timed(null, y); u.timed(null, z); endtask
endclass
class nested #(int V = 7);
  class cell_c #(int J = 2, int L = 3);
  endclass
  class leaf #(int J = 2);
  endclass
  box #(9) p;
  unit u;
  int y, z;
  function int a(); p = new; return p.formal(null); endfunction
  function int b(); box #(9)::cell_c #(5) r; p = new; r = p.result(); return r.k(); endfunction
  function string c(); u = new; return $sformatf("%0d %0d", u.formal(null), u.result().k()); endfunction
  function int e(); p = new; return p.stat(null); endfunction
  task d(); p = new; u = new; p.timed(null, y); u.timed(null, z); endtask
endclass
module top;
  box #(9) p;
  unit u;
  plain s;
  nested #(5) n;
  int y, z;
  initial begin
    p = new; u = new; s = new; n = new;
    p.timed(null, y); u.timed(null, z);
    $display("T|module %0d %0d %0d %0d %0d", p.formal(null), u.formal(null), u.result().k(), y, z);
    s.d();
    $display("T|plain %0d %0d %s %0d %0d", s.a(), s.b(), s.c(), s.y, s.z);
    n.d();
    $display("T|static %0d %0d %0d", p.stat(null), s.e(), n.e());
    $display("T|nested %0d %0d %s %0d %0d", n.a(), n.b(), n.c(), n.y, n.z);
  end
endmodule
