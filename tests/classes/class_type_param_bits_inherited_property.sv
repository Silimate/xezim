// A property of a base class, built in a derived class whose parameter has
// the name of the base's: its type reads the base's parameter.
class item #(type T = logic [5:0]);
  function int cut(T x); return x; endfunction
endclass
class base #(int N = 6);
  typedef item #(logic [N-1:0]) alias_t;
  item #(logic [N-1:0]) plain;
  alias_t named;
  item #(logic [N-1:0]) plain_q [$];
  alias_t named_q [$];
endclass
class other_name #(int K = 4) extends base #(8);
  function string s(int x);
    plain = new; named = new;
    plain_q.push_back(null); plain_q[0] = new;
    named_q.push_back(null); named_q[0] = new;
    return $sformatf("%0d %0d %0d %0d", plain.cut(x), named.cut(x), plain_q[0].cut(x), named_q[0].cut(x));
  endfunction
endclass
class same_name #(int N = 4) extends base #(8);
  item #(logic [N-1:0]) own;
  function string s(int x);
    plain = new; named = new; own = new;
    plain_q.push_back(null); plain_q[0] = new;
    named_q.push_back(null); named_q[0] = new;
    return $sformatf("%0d %0d %0d %0d own %0d", plain.cut(x), named.cut(x), plain_q[0].cut(x), named_q[0].cut(x), own.cut(x));
  endfunction
endclass
class two_up #(int N = 4) extends same_name #(N+1);
  function string t(int x);
    plain = new; named = new;
    return $sformatf("%0d %0d", plain.cut(x), named.cut(x));
  endfunction
endclass
module top;
  other_name #(3) a;
  same_name #(3) b;
  two_up #(3) c;
  task show(int x);
    $display("T|other %s", a.s(x));
    $display("T|same %s", b.s(x));
    $display("T|two up %s | %s", c.s(x), c.t(x));
  endtask
  initial begin
    a = new; b = new; c = new;
    show(200);
    show(1000);
    b.plain = new; b.named = new;
    $display("T|outside %0d %0d", b.plain.cut(1000), b.named.cut(1000));
  end
endmodule
