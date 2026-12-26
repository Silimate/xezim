// Static methods that an object with an unknown outer argument calls, with
// calls of others and other processes in between. They cut nothing; those of
// `known` do.
class item #(type T = logic [5:0]);
  static T cell_s;
  struct packed { T a; logic [3:0] b; } ps;
  static function int cut(T x); return x; endfunction
  static function int hold(int x); cell_s = x; return cell_s; endfunction
  function int member(int x); ps.a = x; return ps.a; endfunction
  static function string calls(int x);
    return $sformatf("%0d %0d %0d %0d", cut(x), known::go(x), cut(x), item#(T)::cut(x));
  endfunction
  static task slow(int x, int d, output string s);
    s = $sformatf("%0d", cut(x));
    #d s = {s, $sformatf(" %0d", cut(x))};
    fork
      begin #1; s = {s, $sformatf(" %0d", cut(x))}; end
      begin #2; s = {s, $sformatf(" %0d", known::go(x))}; end
    join
    s = {s, $sformatf(" %0d", cut(x))};
  endtask
endclass
class known;
  static function int go(int x); return item#(logic [6:0])::cut(x); endfunction
endclass
class outer #(int W = 6);
  class inner;
    typedef item #(logic [W-1:0]) t;
    t a;
    function string s(int x);
      a = new;
      return $sformatf("%s | %s | %0d %0d %0d", t::calls(x), a.calls(x), t::cut(x), known::go(x), a.cut(x));
    endfunction
    function string shared(int x); a = new; return $sformatf("%0d %0d", a.hold(x), a.member(x)); endfunction
    task slow(int x, int d, output string s); t::slow(x, d, s); s = {s, $sformatf(" %0d", t::cut(x))}; endtask
  endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::inner open;
  outer #(8)::inner k;
  item d;
  string a, b, c;
  initial begin
    open = new; k = new; d = new;
    $display("T|open %s", open.s(500));
    $display("T|known %s", k.s(500));
    $display("T|default %s", d.calls(500));
    fork
      open.slow(500, 3, a);
      k.slow(500, 2, b);
      d.slow(500, 4, c);
    join
    $display("T|slow open %s", a);
    $display("T|slow known %s", b);
    $display("T|slow default %s", c);
    // `open` and `d` have one static and one declaration of the struct.
    repeat (2) begin
      $display("T|shared open %s", open.shared(500));
      $display("T|shared default %0d %0d", d.hold(500), d.member(500));
    end
  end
endmodule
