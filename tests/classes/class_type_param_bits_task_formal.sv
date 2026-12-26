// `d = new` in a task builds the class of the formal `d`, also after a delay in
// which another process, or before which the caller, uses a `d` of its own.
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
class user;
  task formal(string who, part #(4) d);
    #2 d = new;
    $display("T|%s %0d %0d", who, d.size(), d.keep(1000000));
    #2 d = new;
    $display("T|%s later %0d %0d", who, d.size(), d.keep(1000000));
  endtask
  task default_formal(part d);
    #2 d = new;
    $display("T|default %0d %0d", d.size(), d.keep(1000));
  endtask
  static function void sets(); part #(6) d; d = new; endfunction
  task local_d(string who);
    part #(1) d;
    #1 d = new;
    #2 d = new;
    $display("T|%s %0d", who, d.size());
  endtask
  task calls();
    part #(1) d;
    d = new;
    formal("called", null);
    d = new;
    $display("T|caller %0d", d.size());
  endtask
  task calls_function(part #(4) d);
    sets();
    #1 sets();
    d = new;
    $display("T|function between %0d %0d", d.size(), d.keep(1000000));
  endtask
  task twice(); part #(1) d; d = new; calls_function(null); endtask
endclass
module top;
  user u = new;
  task automatic of_module(string who, part #(4) d);
    #2 d = new;
    $display("T|%s %0d %0d", who, d.size(), d.keep(1000000));
  endtask
  task automatic module_caller();
    part #(1) d;
    d = new;
    of_module("module called", null);
    d = new;
    $display("T|module caller %0d", d.size());
  endtask
  initial begin
    fork u.formal("process", null); u.local_d("other"); join
    fork u.default_formal(null); u.local_d("other"); join
    fork of_module("module", null); u.local_d("other"); join
    u.calls();
    u.twice();
    module_caller();
    fork u.calls(); u.local_d("other"); join
  end
endmodule
