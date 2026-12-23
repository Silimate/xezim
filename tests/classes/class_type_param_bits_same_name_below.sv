// A base class builds `leaf` of the compilation unit; the object's class has
// a nested class of that name.
class leaf #(int K = 1);
  function int k(); return K; endfunction
endclass
class base;
  leaf #(6) p;
  function int local_var(); leaf #(4) m; m = new; return m.k(); endfunction
  function int initialized(); leaf #(5) m = new; return m.k(); endfunction
  function int queue(); leaf #(8) q [$]; q.push_back(null); q[0] = new; return q[0].k(); endfunction
  function int prop_p(); p = new; return p.k(); endfunction
  static function int stat(); leaf #(9) m; m = new; return m.k(); endfunction
endclass
class derived #(int V = 7) extends base;
  class leaf #(int J = 2);
    function int k(); return V * 100 + J; endfunction
  endclass
  leaf #(1) mine;
  function int own(); leaf #(3) m = new; mine = new; return m.k() * 1000 + mine.k(); endfunction
endclass
module top;
  base b;
  derived #(5) d;
  initial begin
    b = new; d = new;
    $display("T|base %0d %0d %0d %0d %0d", b.local_var(), b.initialized(), b.queue(), b.prop_p(), b.stat());
    $display("T|derived %0d %0d %0d %0d %0d", d.local_var(), d.initialized(), d.queue(), d.prop_p(), d.stat());
    $display("T|own %0d", d.own());
  end
endmodule
