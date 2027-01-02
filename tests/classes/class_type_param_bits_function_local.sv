// `d = new` builds the class with which the `d` of its own scope is declared,
// also after a function that has another `d`.
class word #(type T = logic [31:0]);
  T v;
  function int keep(int i); v = i; return v; endfunction
endclass
class part #(int N = 2);
  word #(logic [N*5-1:0]) w;
  function new(); w = new; endfunction
  function int size(); return N * 5; endfunction
  function int keep(int i); return w.keep(i); endfunction
endclass
class funcs;
  static function int plain(); part #(3) d; d = new; return d.size(); endfunction
  static function int with_new(); part #(3) d = new; return d.size(); endfunction
  static function int deep(int n);
    part #(3) d;
    if (n > 0) void'(deep(n - 1));
    d = new;
    return d.size();
  endfunction
  static function int wide(); part #(6) d = new; return d.size(); endfunction
  static function int calls_wide();
    part #(3) d;
    int x;
    x = wide();
    d = new;
    return d.size() * 100 + x;
  endfunction
  static function int early(int n);
    part #(3) d = new;
    if (n == 1) return d.size();
    d = new;
    return 0;
  endfunction
  static function int disabled();
    part #(3) d = new;
    begin : inner
      part #(7) d;
      d = new;
      if (d.size() == 35) disable inner;
      d = new;
    end
    d = new;
    return d.size();
  endfunction
  function int formal(part #(3) d); d = new; return d.size(); endfunction
  function part #(3) result(); result = new; endfunction
endclass
class one; typedef part #(1) kind; static function void run(); kind t; t = new; endfunction endclass
module top;
  typedef part kind;
  funcs f = new;
  function automatic int from_function();
    part #(4) d;
    int x;
    x = funcs::plain() + funcs::calls_wide() + f.formal(null);
    d = new;
    return d.keep(1000000);
  endfunction
  task automatic from_task();
    part #(4) d;
    int x;
    x = f.formal(null);
    d = new;
    $display("T|task %0d %0d %0d", x, d.size(), d.keep(1000000));
  endtask
  initial begin
    part #(4) d;
    part #(4) result;
    kind t;
    int x, sum;
    #1;
    x = funcs::plain(); d = new;
    $display("T|plain %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = funcs::with_new(); d = new;
    $display("T|with new %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = funcs::deep(3); d = new;
    $display("T|recursive %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = funcs::calls_wide(); d = new;
    $display("T|calls %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = funcs::early(1); d = new;
    $display("T|return %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = funcs::disabled(); d = new;
    $display("T|disable %0d %0d %0d", x, d.size(), d.keep(1000000));
    x = f.formal(null); d = new;
    $display("T|formal %0d %0d %0d", x, d.size(), d.keep(1000000));
    void'(f.result()); result = new;
    $display("T|result %0d %0d", result.size(), result.keep(1000000));
    one::run(); t = new;
    $display("T|typedef %0d %0d", t.size(), t.keep(1000));
    $display("T|function %0d", from_function());
    from_task();
    for (int i = 0; i < 100; i++) begin
      x = funcs::plain() + funcs::calls_wide() + f.formal(null);
      d = new;
      if (d.keep(1000000) == 1000000) sum++;
    end
    $display("T|again %0d", sum);
  end
endmodule
