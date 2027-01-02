// Arguments that name one type in different ways: a typedef, a class typedef, the vector itself.
typedef logic [8:0] vec_t;
typedef vec_t alias_t;
typedef logic signed [8:0] sig_t;
typedef bit [8:0] two_t;

class names;
  typedef logic [8:0] vec_t2;
endclass

class cell_c #(type U = logic [4:0]);
  function longint wide(U z); return longint'(z); endfunction
  function string hex(U z); return $sformatf("%h", z); endfunction
  function int bits(U z); return $bits(z); endfunction
  virtual function longint sum(U z, U y = 12'hfff); return longint'(z) + longint'(y); endfunction
  function string show(int i);
    automatic logic [11:0] x = 12'hfff - i;
    return $sformatf("%0d %s %0d %0d %0d", wide(x), hex({x[5:0], 6'h3f} + 1), bits(x), sum(x), sum(x, i));
  endfunction
endclass

module top;
  // One specialization each, seen first through the typedef and first through the vector.
  cell_c #(vec_t) a = new;
  cell_c #(logic [8:0]) b = new;
  cell_c #(names::vec_t2) c = new;
  cell_c #(alias_t) d = new;
  cell_c #(logic signed [8:0]) e = new;
  cell_c #(sig_t) f = new;
  cell_c #(two_t) g = new;
  cell_c #(bit [8:0]) h = new;
  initial begin
    for (int i = 0; i < 2; i++) begin
      $display("T|a %s", a.show(i));
      $display("T|b %s", b.show(i));
      $display("T|c %s", c.show(i));
      $display("T|d %s", d.show(i));
      $display("T|e %s", e.show(i));
      $display("T|f %s", f.show(i));
      $display("T|g %s", g.show(i));
      $display("T|h %s", h.show(i));
    end
    $finish;
  end
endmodule
