// The outer argument of `open` is the result of a function: a type of that
// object that names a parameter cuts nothing, however it is declared.
class item #(type T = logic [5:0]);
  T value;
  static int count;
  function int cut(T x); return x; endfunction
  function int keep(int x); value = x; return value; endfunction
  function void give(int x, output T o); o = x; endfunction
  function int out(int x); int y; give(x, y); return y; endfunction
  static function int scut(T x); return x; endfunction
  static function int add(); count++; return count; endfunction
endclass
class holder #(type T = item #(byte));
  T t;
  function int go(int x); t = new; return t.cut(x); endfunction
  function int local_go(int x); T l; l = new; return l.cut(x); endfunction
endclass
class outer #(int W = 6);
  typedef item #(logic [W-1:0]) outer_t;
  class types;
    typedef item #(logic [W-1:0]) alias_t;
    typedef alias_t alias2_t;
    alias_t a; alias2_t b; outer_t c; alias_t q [$]; alias_t aa [int]; alias_t fa [2];
    static alias_t st;
    item #(logic signed [W-1:0]) sg;
    item #(logic [5:0]) literal;
    function string props(int x);
      a = new; b = new; c = new; st = new; q.delete(); q.push_back(null); q[0] = new; aa[3] = new; fa[1] = new;
      return $sformatf("%0d %0d %0d %0d %0d %0d %0d", a.cut(x), b.cut(x), c.cut(x), st.cut(x), q[0].cut(x), aa[3].cut(x), fa[1].cut(x));
    endfunction
    function string locals(int x);
      alias_t l = new; alias_t m; outer_t n;
      m = new; n = new;
      return $sformatf("%0d %0d %0d", l.cut(x), m.cut(x), n.cut(x));
    endfunction
    function string rest(int x);
      sg = new; literal = new; a = new;
      return $sformatf("%0d %0d %0d %0d %0d literal %0d", sg.keep(200), a.keep(x), a.out(x), a.scut(x), alias_t::scut(x), literal.cut(x));
    endfunction
    function int count(); a = new; return a.add(); endfunction
  endclass
  class pass #(type U = item #(logic [W-1:0]));
    U u; holder #(U) h;
    function string s(int x);
      u = new; h = new;
      return $sformatf("%0d %0d %0d", u.cut(x), h.go(x), h.local_go(x));
    endfunction
  endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::types open;
  outer #(8)::types known;
  outer #(f())::pass open_p;
  outer #(8)::pass known_p;
  item d;
  initial begin
    open = new; known = new; open_p = new; known_p = new; d = new;
    $display("T|known %s | %s | %s", known.props(500), known.locals(500), known.rest(500));
    $display("T|open %s | %s | %s", open.props(500), open.locals(500), open.rest(500));
    $display("T|passed %s | %s", known_p.s(500), open_p.s(500));
    $display("T|known %s", known.props(500));
    $display("T|default %0d %0d %0d %0d", d.cut(500), d.keep(500), d.out(500), d.scut(500));
    // With `W` not known, the class has the static of the default type.
    $display("T|count %0d", d.add());
    $display("T|count %0d", open.count());
    $display("T|count %0d", d.add());
  end
endmodule
