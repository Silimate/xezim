// `d[i] = new` builds the element class of the `d` in scope, also if a type
// names the collection, or a caller has a `d` of another class.
class word #(type T = logic [2:0]);
  T v;
  function int keep(int i); v = i; return int'(v); endfunction
endclass
class part #(int K = 5);
  word #(logic [K-1:0]) w;
  function new(); w = new; endfunction
  function int size(); return K; endfunction
  function int keep(int i); return w.keep(i); endfunction
endclass
class broad #(int N = 1) extends part #(N * 5); endclass
typedef word #(logic [5:0]) pair_t[2];
typedef word #(logic [7:0]) queue_t[$];
typedef word #(logic [8:0]) table_t[string];
function automatic void of_queue(string who);
  broad #(4) d[$];
  d.push_back(null);
  d[0] = new;
  $display("T|queue %s %0d %0d", who, d[0].size(), d[0].keep(2147483647));
endfunction
function automatic void of_array(string who);
  broad #(4) d[2];
  d[1] = new;
  $display("T|array %s %0d %0d", who, d[1].size(), d[1].keep(2147483647));
endfunction
class user #(type T = int);
  static function void arrays(); T d[2]; of_queue("in arrays"); of_array("in arrays"); endfunction
  static function void handle(); T d; of_queue("in handle"); of_array("in handle"); endfunction
endclass
class typed;
  word #(logic [11:0]) d[$];
  function void hides(int i);
    queue_t d;
    d.push_back(null);
    d[0] = new;
    $display("T|hides %0d %0d", i, d[0].keep(2147483647));
  endfunction
  function void of_property(int i);
    if (d.size() == 0) d.push_back(null);
    d[0] = new;
    $display("T|property %0d %0d", i, d[0].keep(2147483647));
  endfunction
  function void both(int i);
    table_t d;
    pair_t e;
    d["a"] = new;
    e[1] = new;
    hides(i);
    of_property(i);
    d["a"] = new;
    e[1] = new;
    $display("T|both %0d %0d %0d", i, d["a"].keep(2147483647), e[1].keep(2147483647));
  endfunction
endclass
module top;
  typed o = new;
  function automatic void blocks(int i);
    pair_t d;
    d[0] = new;
    begin
      queue_t d;
      d.push_back(null);
      d[0] = new;
      $display("T|inner %0d %0d", i, d[0].keep(2147483647));
    end
    d[0] = new;
    $display("T|outer %0d %0d", i, d[0].keep(2147483647));
  endfunction
  initial begin
    of_queue("alone");
    user #(broad #(3))::arrays();
    user #(broad #(3))::handle();
    for (int i = 0; i < 2; i++) begin
      word #(logic [12:0]) d[$];
      d.push_back(null);
      blocks(i);
      o.both(i);
      d[0] = new;
      $display("T|caller %0d %0d", i, d[0].keep(2147483647));
    end
  end
endmodule
