// The bounds of the argument of a local's class can be a constant expression:
// `[7-1:0]` is the class of `[6:0]`.
class word #(type T = logic [2:0]);
  T v;
  function int keep(int i); v = i; return int'(v); endfunction
endclass
typedef word #(logic [6:0]) w7_t;
typedef word #(logic [31:0]) w32_t;
module top;
  word #(logic [32-1:0]) h;
  function automatic void shows(string who, input w7_t h, int i);
    $display("T|%s %0d %0d", who, h.v, i);
  endfunction
  function automatic void of_local(input word #(logic [7-1:0]) h);
    word #(logic [7-1:0]) d;
    d = new;
    shows("local", d, d.keep(2147483647));
    h = new;
    shows("formal", h, h.keep(2147483647));
  endfunction
  function automatic void in_block(input word #(logic [17-1:0]) d);
    word #(logic [3:0]) h = new;
    begin
      word #(logic [7-1:0]) h;
      h = new;
      shows("block", h, h.keep(2147483647));
    end
    d = new;
    $display("T|wide formal %0d %0d", d.keep(2147483647), h.keep(2147483647));
  endfunction
  function automatic void of_property(input word #(logic [4-1:0]) h);
    begin
      word #(logic [2*4-1:0]) h;
      h = new;
      $display("T|product %0d", h.keep(2147483647));
    end
    h = new;
    h.v = 2147483647;
    $display("T|property %0d", h.v);
  endfunction
  initial begin
    repeat (2) begin
      automatic w32_t h = new;
      begin
        automatic word #(logic [4-1:0]) h;
        h = new;
        of_local(null);
        in_block(null);
        of_property(null);
        $display("T|own %0d", h.keep(2147483647));
      end
      #1;
    end
  end
endmodule
