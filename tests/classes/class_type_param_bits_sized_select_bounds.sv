// Part-selects of formals and block variables whose bounds are sized literals.
class bits_c #(type T = byte);
  function logic [31:0] parts(T d); logic [31:0] r; r = {d[3'd7:3'd0], d[4'd3 +: 4]} + 1; return r; endfunction
  function int less(T d); logic [11:0] q; q = 8'd200 < (d[3'd7:3'd0] - 8'd201); return q; endfunction
endclass

module top;
  bits_c #(int) o = new;
  function automatic logic [15:0] shifted(logic [15:0] d); return (d[4'd7:4'd4] + d[4'd3:4'd0]) << 2; endfunction
  initial begin
    for (int i = 0; i < 3; i++) begin
      automatic logic [15:0] v = 16'h12ff + i;
      automatic logic [15:0] q;
      q = v[4'd7:4'd0] + 8'd1;
      $display("T|%0d %0h %0d %0h %0h %0d", i, o.parts(i + 200), o.less(i + 200), shifted(v), q, $bits(v[4'd7:4'd0]));
      $display("T|%s", v[4'd7:4'd4] > 3 ? "above" : "below");
    end
    $finish;
  end
endmodule
