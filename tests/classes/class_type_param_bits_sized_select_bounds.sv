// Part-selects of a formal of type `T` whose bounds are sized literals.
class bits_c #(type T = byte);
  function logic [31:0] parts(T d); logic [31:0] r; r = {d[3'd7:3'd0], d[4'd3 +: 4]} + 1; return r; endfunction
  function int less(T d); logic [11:0] q; q = 8'd200 < (d[3'd7:3'd0] - 8'd201); return q; endfunction
endclass

module top;
  bits_c #(int) o = new;
  initial begin
    for (int i = 0; i < 3; i++) $display("T|%0d %0h %0d", i, o.parts(i + 200), o.less(i + 200));
    $finish;
  end
endmodule
