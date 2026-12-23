// The elements of static arrays of a two-state or signed type, in an object
// whose outer argument is unknown.
class cells #(type T = bit [5:0]);
  static T fixed [2];
  static T grid [2][2];
  function string of(logic [11:0] x);
    fixed[1] = x;
    grid[1][0] = x;
    return $sformatf("%0d %0d", fixed[1], grid[1][0]);
  endfunction
  function string of_signed(logic signed [11:0] x);
    fixed[1] = x;
    grid[1][0] = x;
    return $sformatf("%0d %0d", fixed[1], grid[1][0]);
  endfunction
endclass
class outer #(int W = 6);
  class inner;
    cells #(bit [W-1:0]) two_state;
    cells #(logic signed [W-1:0]) is_signed;
    function new(); two_state = new; is_signed = new; endfunction
  endclass
endclass
module top;
  function int f(); return 12; endfunction
  outer #(f())::inner open;
  outer #(12)::inner known;
  initial begin
    open = new; known = new;
    $display("T|open %s | %s", open.two_state.of(12'b0001_x100_z001), open.is_signed.of_signed(-12'd5));
    $display("T|known %s | %s", known.two_state.of(12'b0001_x100_z001), known.is_signed.of_signed(-12'd5));
  end
endmodule
