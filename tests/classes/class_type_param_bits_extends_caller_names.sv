// The names and functions in an argument of `extends` are those that the class
// sees where it is declared. The code that calls `new` has others of each name.
package pk;
  localparam int PQ = 5;
  typedef enum {E0, E7 = 7} en_t;
  function automatic int twice(int x); return 2 * x; endfunction
  class math;
    static function int twice(int x); return 2 * x; endfunction
  endclass
  class item #(type T = logic [2:0]);
    function int cut(int x); T l; l = x; return l; endfunction
  endclass
  class base #(int K = 3);
    item #(logic [K-1:0]) one;
    function new; one = new; endfunction
    function int size(); return K; endfunction
    function int cut(); return one.cut(100000); endfunction
  endclass
  class plain extends base #(math::twice(PQ)); endclass
  class sum extends base #(math::twice(PQ) + 1); endclass
  class own #(int N = 4) extends base #(math::twice(N)); endclass
  class both #(int N = 4) extends base #(math::twice(N) + PQ); endclass
  class lit extends base #(math::twice(E7)); endclass
  class outer;
    localparam int LL = 9;
    class inner extends base #(math::twice(LL)); endclass
    class deep #(int N = 4) extends base #(LL + N); endclass
  endclass
  class func extends base #(twice(9)); endclass
endpackage
module top;
  import pk::plain, pk::sum, pk::own, pk::both, pk::lit, pk::outer, pk::func;
  localparam int LL = 1;
  function automatic int twice(int x); return 1; endfunction
  class user;
    int PQ = 1, E7 = 1, N = 1;
    function void show();
      plain a; sum b; own #(6) c; both #(6) d; lit e; outer::inner f; outer::deep #(9) g; func h;
      a = new; b = new; c = new; d = new; e = new; f = new; g = new; h = new;
      $display("T|method %0d %0d %0d %0d %0d", a.size(), b.size(), c.size(), d.size(), e.size());
      $display("T|cut %0d %0d %0d %0d %0d", a.cut(), b.cut(), c.cut(), d.cut(), e.cut());
      $display("T|whole %0d %0d %0d", f.cut(), g.cut(), h.cut());
    endfunction
  endclass
  initial begin
    int PQ, E7, N;
    user u;
    plain a; sum b; own #(6) c; both #(6) d; lit e; outer::inner f; outer::deep #(9) g; func h;
    PQ = 1; E7 = 1; N = 1;
    a = new; b = new; c = new; d = new; e = new; f = new; g = new; h = new;
    $display("T|block %0d %0d %0d %0d %0d", a.size(), b.size(), c.size(), d.size(), e.size());
    $display("T|cut %0d %0d %0d %0d %0d", a.cut(), b.cut(), c.cut(), d.cut(), e.cut());
    $display("T|whole %0d %0d %0d", f.cut(), g.cut(), h.cut());
    u = new;
    u.show();
  end
endmodule
