// The parameter `W` of the class around `kid` has its default there, and a
// string argument also has a `W` in its text.
class label #(string S = "none", int N = 6);
  function string s(); return S; endfunction
endclass
class outer #(int W = 6);
  class kid extends label #("W = µm é", W); endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::kid open;
  outer #(9)::kid known;
  initial begin
    open = new; known = new;
    $display("T|%s", open.s());
    $display("T|%s", known.s());
  end
endmodule
