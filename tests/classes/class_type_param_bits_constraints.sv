class C #(type T = byte);
  rand bit [$bits(T)-1:0] r;
  constraint top_bit { r[$bits(T)-1] == 1; r[0] == 0; }
endclass
module top;
  C c0; C #(shortint) c1; C #(logic [4:0]) c2;
  initial begin
    c0 = new; c1 = new; c2 = new;
    repeat (3) begin
      if (!c0.randomize() || !c1.randomize() || !c2.randomize()) $display("T|fail");
      $display("T|%b%b %b%b %b%b %0d %0d", c0.r[7], c0.r[0], c1.r[15], c1.r[0], c2.r[4], c2.r[0], $bits(c1.r), $bits(c2.r));
    end
  end
endmodule
