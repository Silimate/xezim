// `target = new` for a property with type arguments, by the class that has the
// property, how it is declared and the way to its object.
class item #(type T = logic [2:0], int N = 3);
  T value;
  function int cut(T x); return x; endfunction
  function int cut_n(logic [N-1:0] x); return x; endfunction
  function int store(int x); value = x; return value; endfunction
  function string s();
    return $sformatf("%0d %0d %0d %0d", cut(100), cut(1000), cut_n(100), store(100));
  endfunction
endclass
class plain;
  typedef item #(logic [6:0], 7) item_t;
  item #(logic [6:0], 7) a;
  item #(logic [6:0], 7) fixed [2];
  item_t named [2];
  function void by_this(); this.named[0] = new; endfunction
endclass
class by_type #(type T = logic [1:0]);
  item #(T, 7) q [$];
  item #(T [1:0]) wide;
endclass
class by_value #(int W = 2);
  item #(logic [W-1:0], W) dyn [];
  item #(logic [W-1:0], W) by_text [string];
  static item #(logic [W-1:0], W) shared;
  function string of_shared(); return shared.s(); endfunction
endclass
class derived #(int K = 1) extends by_value #(K + 3);
  function void make(); by_text["m"] = new; endfunction
endclass
class same #(int W = 1) extends by_value #(7);
endclass
class outer #(int W = 2);
  class inner; item #(logic [W-1:0], W) grid [2][2]; endclass
  class sibling; inner i; function new(); i = new; i.grid[0][1] = new; endfunction endclass
endclass
// Verilator 5.046 fails on this class.
class keep #(type H = int);
  H h;
  function void make(); h.grid[0][0] = new; endfunction
endclass
class scaled #(real R = 0.5); function real get(); return R; endfunction endclass
class real_base #(int W = 1, real R = 1.5);
  scaled #(R) a;
  function real make(); a = new; return a.get(); endfunction
endclass
class real_derived extends real_base #(2, 2.75); endclass
class holder;
  plain p;
  int calls;
  function new(); p = new; endfunction
  function plain get(); calls++; return p; endfunction
endclass
module top;
  typedef by_value #(7) value_t;
  plain p, copy, array [2];
  holder h;
  by_type #(logic [6:0]) t;
  value_t v;
  derived #(4) d;
  same #(4) s, queue [$];
  outer #(7)::inner n;
  outer #(7)::sibling b;
  keep #(outer #(7)::inner) k;
  real_derived r;
  int i;
  initial begin
    p = new; h = new; t = new; v = new; d = new; s = new; n = new; b = new;
    array[1] = new; queue.push_back(s);
    p.fixed[1] = new;             $display("T|element %s", p.fixed[1].s());
    copy = new p;                 $display("T|copied %s", copy.fixed[1].s());
    p.named[1] = new;             $display("T|typedef %s", p.named[1].s());
    p.by_this();                  $display("T|this %s", p.named[0].s());
    h.p.a = new;                  $display("T|two handles %s", h.p.a.s());
    h.p.fixed[0] = new;           $display("T|two handles, element %s", h.p.fixed[0].s());
    array[1].fixed[1] = new;      $display("T|array of handles %s", array[1].fixed[1].s());
    t.q.push_back(null);
    t.q[0] = new;                 $display("T|type parameter %s", t.q[0].s());
    t.wide = new;                 $display("T|array of it %0d", t.wide.cut(1000));
    v.dyn = new[2]; v.dyn[1] = new; $display("T|value parameter %s", v.dyn[1].s());
    v.shared = new;              $display("T|static %s", v.of_shared());
    d.by_text["k"] = new;         $display("T|derived %s", d.by_text["k"].s());
    d.make();                     $display("T|derived, own method %s", d.by_text["m"].s());
    s.by_text["k"] = new;         $display("T|same name %s", s.by_text["k"].s());
    queue[0].shared = new;        $display("T|same name, queue %s", s.of_shared());
    n.grid[1][0] = new;           $display("T|nested %s", n.grid[1][0].s());
    b.i.grid[1][1] = new;         $display("T|sibling %s | %s", b.i.grid[0][1].s(), b.i.grid[1][1].s());
    k = new; k.h = n; k.make();   $display("T|handle of type parameter %s", n.grid[0][0].s());
    r = new;                      $display("T|real %0.2f", r.make());
    // An index and a call in the target run once.
    p.fixed[i++] = new;           $display("T|index %s i %0d", p.fixed[0].s(), i);
    h.p.a = null;
    h.get().a = new;              $display("T|call %0d %s", h.calls, h.p.a.s());
  end
endmodule
