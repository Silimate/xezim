// §6.24.1, §8.23, §8.25: a cast to a class typedef of `C#(W)::t`, a type
// argument that is a class typedef sized by `$bits(T)`, and the width that an
// element of `T [1:0]` gives a shift (§11.6.1).
class C #(int N = 2);
  typedef logic [N-1:0] t;
endclass

class H #(type U = logic [1:0]);
  static U s;
  static function U pass(U x);
    return x;
  endfunction
endclass

class user #(int W = 3, type T = logic [2:0]);
  typedef C#(W)::t cast_t;
  typedef logic [$bits(T)-1:0] bits_t;
  C#(W)::t p;
  T [1:0] f [3];
  function void go(logic [23:0] x);
    p = x;
    case (p)
      cast_t'(x): $display("T|%0d cast %h %b", W, cast_t'(x), p == cast_t'(x));
      default: $display("T|%0d no match", W);
    endcase
    H #(bits_t)::s = x;
    $display("T|%0d arg %h %h", W, H #(bits_t)::pass(x), H #(bits_t)::s);
    f[1] = x;
    f[0] = f[1] << 3;
    f[2] = f[1] >> 1;
    $display("T|%0d shift %h %h", W, f[0], f[2]);
  endfunction
endclass

class outer #(int W = 4);
  class inner;
    typedef C#(W)::t cast_t;
    C#(W)::t p;
    function void go(logic [11:0] x);
      p = x;
      case (p)
        cast_t'(x): $display("T|nested %0h %b", cast_t'(x), p == cast_t'(x));
        default: $display("T|nested no match");
      endcase
    endfunction
  endclass
endclass

module top;
  function automatic int twelve();
    return 12;
  endfunction
  user #(12, logic [11:0]) a;
  user #(5, logic [4:0]) b;
  user c;
  outer #(12)::inner n;
  outer #(twelve())::inner k;
  initial begin
    a = new; b = new; c = new; n = new; k = new;
    a.go(24'hbcdef1); b.go(24'hbcdef1); c.go(24'hbcdef1); a.go(24'h5);
    n.go(12'h005); n.go(12'hcd4);
    k.go(12'h005); k.go(12'hcd4);
  end
endmodule
