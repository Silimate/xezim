// The constants of a class have the names of a class and a type of the module instance.
module child;
  class G #(int N = 7); int z; endclass
  class H; int z; endclass
  typedef logic [6:0] word;
  class K #(int W = 4);
    localparam logic [3:0] G = W;
    localparam int SUM = G + 4'd12, NOT = ~G;
    localparam int H = W + 4, word = 3;
    localparam int NEXT = H + 1, OTHER = word * 2 + G;
    function string show(); return $sformatf("%0d %0d %0d %0d", SUM, NOT, NEXT, OTHER); endfunction
    static function int next(); return NEXT; endfunction
  endclass
  // This one reads the type outside: the constant comes after it.
  class F; localparam int BITS = $bits(word); localparam int LAST = BITS + 1; function int last(); return LAST; endfunction endclass
  K #() a = new;
  K #(5) b = new;
  F f = new;
  initial begin
    #1 $display("T|%s, %s", a.show(), b.show());
    $display("T|%0d %0d %0d", K #()::next(), K #(6)::next(), f.last());
  end
endmodule
module top;
  child c ();
endmodule
