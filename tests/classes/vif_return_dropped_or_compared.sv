interface ifc(input int id); endinterface

class holder;
  virtual ifc v, copy;
  static virtual ifc shared;
  function virtual ifc get(); return v; endfunction
  function void keep(); copy = get(); endfunction
  function void share(); shared = get(); endfunction
endclass

class node;
  int id;
  node nxt;
  static node kept;
  function new(int i); id = i; endfunction
  static function node fetch(); node n; n = kept; return n; endfunction
  function node next_of(); node n; n = nxt; return n; endfunction
endclass

class box #(type T = int);
  T val;
  function T read(); return val; endfunction
  function void get(output T value); value = read(); endfunction
endclass

module top;
  ifc i1(1);
  ifc i2(2);
  holder h, unset;
  node x;
  virtual ifc w;
  box #(virtual ifc) b;
  initial begin
    node::kept = new(7);
    node::kept.nxt = new(8);
    h = new;
    h.v = i2;
    w = i1;
    for (int k = 0; k < 3; k++) begin
      void'(h.get());
      x = node::fetch();
      $display("T|dropped %0d %0d", x == node::kept, x.id);
      if (h.get() != w) x = node::kept.next_of();
      $display("T|compared %0d %0d", x == node::kept.nxt, x.id);
    end
    w = h.get();
    $display("T|variable %0d", w.id);
    h.keep();
    w = i1;
    w = h.copy;
    $display("T|property %0d", w.id);
    h.share();
    w = i1;
    w = holder::shared;
    $display("T|static %0d", w.id);
    holder::shared = i1;
    holder::shared = h.get();
    w = i1;
    w = holder::shared;
    $display("T|scoped %0d", w.id);
    holder::shared = i1;
    holder::shared = h.get;
    w = holder::shared;
    $display("T|no parentheses %0d %0d", w.id, holder::shared.id);
    unset = new;
    holder::shared = unset.get();
    $display("T|null %0d", holder::shared == unset.v);
    b = new;
    b.val = h.get();
    w = i1;
    b.get(w);
    $display("T|output %0d", w.id);
  end
endmodule
