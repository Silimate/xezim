// A write to an index outside the declared range of a property.
class sized #(type T = logic [6:0], int W = 7);
  logic [$bits(T):1] p; logic [W:1] q; logic [1:$bits(T)] r; logic [$bits(T)+2:3][3:0] s;
  function new(); p = '1; q = '1; r = '0; s = '0; endfunction
  function void below(); p[0] = 0; q[0] = 0; r[0] = 1; s[2] = 4'hf; endfunction
  function void ends(); p[1] = 0; q[1] = 0; r[1] = 1; s[3] = 4'h9; endfunction
  function void at(int i); p[i] = 0; q[i] = 0; r[i] = 1; endfunction
  function void flip(); p[0] = ~p[0]; q[0] ^= 1; endfunction
endclass
class derived extends sized #(logic [8:0], 9);
  function void own(); p[0] = 0; this.p[10] = 0; p[9] = 0; endfunction
endclass
class fixed;
  logic [7:1] p = '1; bit [1:7] r = '0; logic [11:4] s = '0;
  function void below(); p[0] = 0; r[0] = 1; s[3] = 1; s[0] = 1; endfunction
  function void ends(); p[1] = 0; r[1] = 1; s[4] = 1; endfunction
endclass
module top;
  sized #() a = new; sized #(logic [8:0], 9) b = new; derived d = new; fixed f = new;
  `define SHOW(text, obj) $display("T|%s %b %b %b %h", text, obj.p, obj.q, obj.r, obj.s);
  initial begin
    a.below(); b.below(); f.below(); d.own();
    `SHOW("below", a) `SHOW("below", b) $display("T|below %b %b %b", f.p, f.r, f.s);
    a.ends(); b.ends(); f.ends();
    `SHOW("ends", a) `SHOW("ends", b) $display("T|ends %b %b %b", f.p, f.r, f.s);
    for (int i = 6; i <= 7; i++) a.at(i);
    a.at(0); a.at(8); a.at(-1); b.at(0); b.at(10); b.at(9);
    `SHOW("at", a) `SHOW("at", b)
    a.flip(); b.flip(); a.p[0] = 0; b.p[0] = 0; b.q[10] = 0;
    `SHOW("flip", a) `SHOW("flip", b) `SHOW("derived", d)
  end
endmodule
