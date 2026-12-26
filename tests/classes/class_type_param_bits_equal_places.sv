// The files of the modules and packages are made by the test.
class word #(type T = logic [2:0]);
  T v;
  function int keep(int i); v = i; return int'(v); endfunction
endclass
module top;
  one o ();
  two t ();
  six s ();
  initial repeat (2) begin
    word #(logic [16:0]) d;
    d = new;
    o.set();
    t.set();
    s.set();
    p1::set();
    p2::set();
    $display("T|own %0d", d.keep(2147483647));
  end
endmodule
