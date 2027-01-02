// `.W()` and `.T()` give the default of the parameter (§8.25, §23.10.2.2). The
// types of the other arguments are known, wherever the target of `new` is.
class word #(int W = 8, type T = logic [3:0]);
  T x;
  static T s;
  function string show();
    T l;
    x = 16'h1ff;
    x = x + 1;
    s = 16'hffff;
    l = 16'hffff;
    return $sformatf("%0d %0d %h %h %h", W, $bits(T), x, s, l);
  endfunction
endclass
class holder #(int N = 5);
  class inner #(int W = 8, type T = logic [3:0]);
    T x;
    function string show();
      x = 16'hffff;
      return $sformatf("%0d %0d %h", W, $bits(T), x);
    endfunction
  endclass
  word #(.W(), .T(logic [7:0])) p;
  word #(.T(logic [N-1:0]), .W()) n;
  word #(.W(N), .T()) t;
  word #(.W(), .T()) e;
  word #(.W(), .T(logic [6:0])) i = new;
  word #(.W(), .T(logic [7:0])) a[2];
  static word #(.W(), .T(logic [5:0])) st;
  inner #(.W(), .T(logic [N:0])) k;
  inner #(.W(N), .T()) d;
  function void make();
    p = new;
    this.n = new;
    t = new;
    e = new;
    a[1] = new;
    st = new;
    k = new;
    d = new;
  endfunction
  function word #(.W(), .T(logic [7:0])) result();
    result = new;
  endfunction
  function void show();
    word #(.W(), .T(logic [N+1:0])) l = new;
    word #(.W(), .T(logic [7:0])) r = result();
    $display("T|%s, %s, %s, %s", p.show(), n.show(), t.show(), e.show());
    $display("T|%s, %s, %s", i.show(), a[1].show(), st.show());
    $display("T|%s, %s, %s, %s", k.show(), d.show(), l.show(), r.show());
  endfunction
endclass
module top;
  holder h;
  holder #(9) h9;
  holder #(9) q[$];
  word #(.W(), .T(logic [8:0])) m;
  initial begin
    h = new;
    h9 = new;
    h.make();
    h9.make();
    h.show();
    h9.show();
    h.p = new;
    h.n = new;
    h.a[1] = new;
    q.push_back(h9);
    q[0].n = new;
    q[0].t = new;
    h.show();
    h9.show();
    m = new;
    $display("T|%s", m.show());
  end
endmodule
