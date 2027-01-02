// §8.23, §23.9: `cfg::p` names a static property of the class `cfg` also where
// a variable `cfg` of another class is visible; `cfg.p` names the variable's.
class item #(type T = logic [2:0]);
  int id;
  function new(int i = 0);
    id = i;
  endfunction
  function int cut(T x);
    return x;
  endfunction
endclass

class cfg;
  static item #(logic [6:0]) i;
  static item #(logic [6:0]) a [2];
  static item #() j;
endclass

class other;
  static item #(logic [3:0]) i;
  static item #(int) j;
endclass

class user;
  function void go();
    item #() l;
    cfg::j = new(7);
    l = cfg::j;
    $display("T|method %0d %0d, %0d %0d", cfg::j.id, cfg::j.cut(100), l.id, l.cut(100));
  endfunction
endclass

module top;
  other cfg = new;
  user u = new;
  initial #1 begin
    cfg::i = new(1);
    cfg.i = new(2);
    cfg::a[1] = new(3);
    $display("T|module %0d %0d, %0d %0d", cfg::i.id, cfg::i.cut(100), cfg::a[1].id, cfg::a[1].cut(100));
    cfg::j = new(4);
    $display("T|module %0d %0d %b", cfg::j.id, cfg::j.cut(100), cfg.j == null);
    u.go();
  end
endmodule
