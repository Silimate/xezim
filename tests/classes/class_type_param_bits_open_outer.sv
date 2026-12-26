// One declaration has an outer argument that is the result of a function.
// The others of the same classes have their own sizes.
class item #(type T = logic [5:0]);
  function int cut(T x); return x; endfunction
endclass
class sized #(int N = 6, int M = N + 1);
  item #(logic [N-1:0]) by_n;
  item #(logic [M-1:0]) by_m;
  item #(logic [5:0]) six;
  function string s(int x);
    by_n = new; by_m = new; six = new;
    return $sformatf("%0d %0d %0d", by_n.cut(x), by_m.cut(x), six.cut(x));
  endfunction
endclass
class below #(int Z = 6) extends sized #(Z);
endclass
class outer #(int W = 6, int V = 2);
  class inner #(int K = 4);
    item #(logic [W-1:0]) wide;
    item #(logic [V-1:0]) small_v;
    item #(logic [K-1:0]) own;
    function int cut(int x); wide = new; return wide.cut(x); endfunction
    function int cut_v(int x); small_v = new; return small_v.cut(x); endfunction
    function int cut_k(int x); own = new; return own.cut(x); endfunction
    function int cut_l(int x); item #(logic [W-1:0]) l = new; return l.cut(x); endfunction
  endclass
  class passing #(type U = logic [W-1:0]);
    sized #(W) w;
    sized #(V) known;
    below #(W) b;
    item #(U) by_u;
    function string s(int x);
      w = new; known = new; b = new; by_u = new;
      return $sformatf("%s | %s | %s | %0d", w.s(x), known.s(x), b.s(x), by_u.cut(x));
    endfunction
  endclass
  class mid;
    inner sub_i;
    function int cut(int x); sub_i = new; return sub_i.cut(x); endfunction
  endclass
endclass
class user;
  static function int f(); return 9; endfunction
  outer #(f())::inner #(f()) both;
  outer #(7)::inner #(f()) own;
  outer #(f())::inner #(3) around;
  function string s();
    both = new; own = new; around = new;
    return $sformatf("%0d %0d %0d %0d %0d %0d", both.cut(300), both.cut_k(300), own.cut(300),
                     own.cut_k(300), around.cut(300), around.cut_k(300));
  endfunction
endclass
module sub #(int W = 5)();
  function int f(); return W; endfunction
  outer #(f(), 3)::inner o;
  outer #(f())::mid m;
  outer #(.V(3))::inner v;
  outer #()::inner d;
  outer #(f(), 3)::passing p;
  outer #(8, 3)::passing p8;
  item #(logic [5:0]) c;
  user u;
  initial begin
    #1 o = new; m = new; v = new; d = new; c = new;
    // 300 has 9 bits, as the types have: it is not cut to the 6 bits of the
    // default.
    $display("T|open %0d %0d %0d", o.cut(300), o.cut_l(300), m.cut(300));
    $display("T|known %0d %0d %0d %0d %0d", o.cut_v(65535), v.cut(65535), v.cut_v(65535), v.cut_l(65535), d.cut(65535));
    p = new; p8 = new;
    $display("T|passed %s", p.s(300));
    $display("T|passed 8 %s", p8.s(300));
    u = new;
    $display("T|own %s", u.s());
    $display("T|item %0d", c.cut(65535));
  end
endmodule
module top;
  sub #(9) i ();
endmodule
