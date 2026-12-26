// §8.13, §8.25: `class G #(type T) extends T` with a base E whose own base C has a constant of the same name:
// methods of G and of E read E's
module top;
  class plain;
    localparam int J = 5;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
  endclass
  class C #(int W = 4);
    localparam int J = W * 3 + 1;
    function int read(); return J; endfunction
    virtual function int vr(); return J; endfunction
  endclass
  class E #(int W = 4) extends C #(9);
    localparam int J = W * 100;
    function int read(); return J; endfunction
  endclass
  class G #(type T = plain) extends T;
    function int read(); return J + 1000; endfunction
    function int up(); return super.read(); endfunction
    virtual function int vr(); return J + 2000; endfunction
  endclass

  class user;
    G #(E #(6)) e = new;
    function string two(); return $sformatf("%0d %0d %0d", e.read(), e.up(), e.vr()); endfunction
  endclass
  // a caller with a constant of the same name
  class named #(int W = 4);
    localparam int J = W + 100;
    G #(E #(6)) e = new;
    function string two(); return $sformatf("%0d %0d %0d, own %0d", e.read(), e.up(), e.vr(), J); endfunction
  endclass

  G #(E #(6)) e = new; user u = new; named #(1) k = new;
  initial begin
    $display("T|module %0d %0d %0d", e.read(), e.up(), e.vr());
    $display("T|user %s", u.two());
    $display("T|named %s", k.two());
  end
endmodule
