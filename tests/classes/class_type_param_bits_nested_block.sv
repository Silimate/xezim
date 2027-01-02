// After a block with a `d` of its own, `d = new` builds the class of the outer
// `d` again, also if a call or a delay is between them.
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
class narrow extends part #(1); endclass
class broad extends part #(4); endclass
class user;
  static function void helper(); begin part #(2) d; d = new; end endfunction
  static function string show(part #(4) d); return $sformatf("%0d %0d", d.size(), d.keep(1000000)); endfunction
  static function void arguments();
    part #(4) d;
    begin part #(1) d; d = new; end
    d = new;
    $display("T|arguments %0d %0d", d.size(), d.keep(1000000));
    helper();
    d = new;
    $display("T|call %0d %0d", d.size(), d.keep(1000000));
  endfunction
  static function void classes();
    part #(4) d;
    begin narrow d; d = new; end
    d = new;
    $display("T|class %0d %0d", d.size(), d.keep(1000000));
  endfunction
  static function void plain();
    broad d;
    begin part #(1) d; d = new; end
    d = new;
    $display("T|plain %0d %0d", d.size(), d.keep(1000000));
  endfunction
  static function void loop();
    part #(4) d;
    for (int i = 0; i < 3; i++) begin narrow d; d = new; helper(); end
    d = new;
    $display("T|loop %0d %0d", d.size(), d.keep(1000000));
  endfunction
  static function void formal(part #(4) d);
    if (d == null) begin part #(1) d; d = new; end
    helper();
    d = new;
    $display("T|formal %0d %0d", d.size(), d.keep(1000000));
  endfunction
  static function void three();
    part #(4) d;
    begin
      part #(3) d;
      begin narrow d; d = new; end
      d = new;
      $display("T|middle %0d", d.size());
    end
    d = new;
    $display("T|outer %0d %0d", d.size(), d.keep(1000000));
  endfunction
  task waits(string who, part #(4) d);
    begin narrow d; d = new; #1; end
    d = new;
    $display("T|%s %0d %0d", who, d.size(), d.keep(1000000));
    #2;
    d = new;
    $display("T|%s later %0d %0d", who, d.size(), d.keep(1000000));
  endtask
endclass
module top;
  user u = new;
  function automatic void of_module();
    part #(4) d;
    begin narrow d; d = new; end
    d = new;
    $display("T|module %0d %0d", d.size(), d.keep(1000000));
  endfunction
  initial begin
    user::arguments();
    user::classes();
    user::plain();
    user::loop();
    user::formal(null);
    user::three();
    of_module();
    u.waits("one", null);
    fork
      u.waits("two", null);
      #2 user::plain();
    join
  end
endmodule
