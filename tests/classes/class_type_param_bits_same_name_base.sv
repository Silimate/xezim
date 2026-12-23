// `T` and `N` in `base` are its own, not those of the class derived from it.
class item #(type T = logic [2:0]);
  function int cut(T x); return x; endfunction
endclass
class base #(type T = logic [2:0], int N = 2);
  typedef item #(T) item_t;
  item #(T) x;
  item #(T) q [$];
  item #(logic [N-1:0]) y;
  item_t z;
  function int in_base(int v); x = new; return x.cut(v); endfunction
endclass
class derived #(type T = byte unsigned, int N = 1) extends base #(logic [6:0], 7);
  item #(T) own;
  function string s(int v);
    this.x = new; y = new; z = new; own = new; q.push_back(null); q[0] = new;
    return $sformatf("%0d %0d %0d %0d own %0d in base %0d",
                     x.cut(v), y.cut(v), z.cut(v), q[0].cut(v), own.cut(v), in_base(v));
  endfunction
endclass
class passes #(type T = byte unsigned, int N = 1) extends base #(T, N + 4);
  function string s(int v);
    x = new; y = new; z = new;
    return $sformatf("%0d %0d %0d", x.cut(v), y.cut(v), z.cut(v));
  endfunction
endclass
module top;
  derived a;
  derived #(logic [3:0]) b;
  passes #(logic [4:0]) c;
  initial begin
    a = new; b = new; c = new;
    $display("T|default %s", a.s(1000));
    $display("T|narrow %s", b.s(1000));
    $display("T|passed on %s", c.s(1000));
    b.x = new; c.x = new;
    $display("T|from outside %0d %0d", b.x.cut(1000), c.x.cut(1000));
  end
endmodule
