// `new[n]` gives a row of an array of arrays its size, where the elements are
// objects with type arguments.
class item #(type T = logic [2:0], int N = 3);
  int id;
  function new(int i = 0); id = i; endfunction
  function int cut(T x); return x; endfunction
  function int bits(); return N; endfunction
endclass
class own #(int W = 2);
  typedef item #(logic [W-1:0], W) item_t;
  item #(logic [W-1:0], W) dyn [][];
  item_t named [][];
  item #(logic [W-1:0], W) fixed [2][];
  item #(logic [W-1:0], W) queue [$][];
  item #(logic [W-1:0], W) by_key [string][];
  item #(logic [W-1:0], W) deep [][][];
  static item #(logic [W-1:0], W) shared [][];
  function void make();
    dyn = new[2];
    dyn[1] = new[3];
    dyn[1][2] = new(46);
  endfunction
  function string of_shared();
    shared = new[2];
    shared[1] = new[5];
    shared[1][4] = new(6);
    return $sformatf("%0d %0d %0d %0d", shared.size(), shared[1].size(),
                     shared[1][4].id, shared[1][4].cut(300));
  endfunction
endclass
module top;
  own #(7) o, p;
  initial begin
    o = new; p = new;
    o.dyn = new[2]; o.dyn[1] = new[3]; o.dyn[1][2] = new(46);
    $display("T|dynamic %0d %0d id %0d cut %0d %0d", o.dyn.size(), o.dyn[1].size(),
             o.dyn[1][2].id, o.dyn[1][2].cut(300), o.dyn[1][2].bits());
    o.named = new[2]; o.named[1] = new[3]; o.named[1][0] = new(7);
    $display("T|typedef %0d %0d id %0d cut %0d", o.named.size(), o.named[1].size(),
             o.named[1][0].id, o.named[1][0].cut(300));
    o.fixed[1] = new[4]; o.fixed[1][3] = new(8);
    $display("T|fixed %0d id %0d cut %0d", o.fixed[1].size(), o.fixed[1][3].id,
             o.fixed[1][3].cut(300));
    o.queue.push_back(o.dyn[1]); o.queue[0] = new[6]; o.queue[0][5] = new(9);
    $display("T|queue %0d id %0d cut %0d", o.queue[0].size(), o.queue[0][5].id,
             o.queue[0][5].cut(300));
    o.by_key["a"] = new[4]; o.by_key["a"][0] = new(10);
    $display("T|by key %0d id %0d cut %0d", o.by_key["a"].size(), o.by_key["a"][0].id,
             o.by_key["a"][0].cut(300));
    o.deep = new[2]; o.deep[1] = new[3]; o.deep[1][2] = new[4]; o.deep[1][2][3] = new(11);
    $display("T|three %0d %0d id %0d cut %0d", o.deep[1].size(), o.deep[1][2].size(),
             o.deep[1][2][3].id, o.deep[1][2][3].cut(300));
    p.make();
    $display("T|own method %0d %0d id %0d cut %0d", p.dyn.size(), p.dyn[1].size(),
             p.dyn[1][2].id, p.dyn[1][2].cut(300));
    $display("T|static %s", p.of_shared());
  end
endmodule
