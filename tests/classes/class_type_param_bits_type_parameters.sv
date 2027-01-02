// §6.20.3, §7.4.1: bounds of a class argument with type parameters, whose ranges depend
// on bits of a constant that doesn't end at bit 0.
class holder #(type T = logic [3:0]);
  T v;
  // The bits that stay of a value with n bits.
  function int keeps(int n);
    logic [63:0] all;
    all = 64'hffffffffffffffff >> (64 - n);
    v = all;
    return $countones(v);
  endfunction
endclass

module sub #(parameter type G = byte);
  localparam logic [4:1] K = 4'b1011;
  localparam type sized_t = logic [K[2:1]:0];
  localparam type alias_t = sized_t;
  typedef sized_t of_typedef_t;

  class types #(int W = 3);
    holder #(logic [$bits(sized_t) + W:0]) h0 = new;
    holder #(logic [$bits(alias_t) + W:0]) h1 = new;
    holder #(logic [$bits(of_typedef_t) + W:0]) h2 = new;
    holder #(logic [$bits(G) + W:0]) h3 = new;
    function void show();
      $display("T|%0d module types %0d %0d %0d %0d", W, h0.keeps(W + 5), h1.keeps(W + 5),
               h2.keeps(W + 5), h3.keeps(W + 5));
    endfunction
  endclass

  class sized #(type T = int);
    holder #(logic [$bits(T) + 4:0]) h0 = new;
    function void show();
      $display("T|class type %0d", h0.keeps(9));
    endfunction
  endclass

  types t0 = new;
  types #(9) t1 = new;
  sized #(sized_t) s0 = new;
  initial begin
    #1 t0.show();
    t1.show();
    s0.show();
  end
endmodule

module top;
  localparam logic [4:1] K = 4'b1011;
  sub #(.G(logic [K[2:1]:0])) s ();
endmodule
