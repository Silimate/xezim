class C #(type T = byte, int W = 8);
  function logic [$bits(T)*4-1:0] u(logic [15:0] p, logic [3:0] q); return p - q; endfunction
  function logic signed [$bits(T)-1:0] s(logic signed [7:0] p, logic [3:0] q); return p - q; endfunction
  function logic signed [W-1:0] v(logic signed [7:0] p, logic [3:0] q); return p - q; endfunction
  task io(inout logic [$bits(T)-1:0] a, input logic signed [$bits(T)-1:0] b, output logic [$bits(T)*2-1:0] o);
    #1 a = a + b;
    o = {a, a};
  endtask
endclass
module top;
  C c0;
  C #(int, 16) c1;
  logic [79:0] z;
  logic [39:0] a, o;
  initial begin
    c0 = new; c1 = new;
    z = c0.u(1, 5); $display("T|%h", z);
    z = c1.u(1, 5); $display("T|%h", z);
    z = c0.s(1, 5); $display("T|%h", z);
    z = c1.s(1, 5); $display("T|%h", z);
    z = c0.v(1, 5); $display("T|%h", z);
    z = c1.v(1, 5); $display("T|%h", z);
    a = 40'h1234567890; c0.io(a, -1, o); $display("T|%h %h", a, o);
    a = 40'h1234567890; c1.io(a, -1, o); $display("T|%h %h", a, o);
  end
endmodule
