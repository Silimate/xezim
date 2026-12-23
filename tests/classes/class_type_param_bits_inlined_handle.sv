// A void function builds the class of its own `d`, also if the function that
// calls it has another `d`, and the caller keeps its own.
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
module top;
  broad m;
  function automatic void uses_formal(part #(4) d);
    d = new;
    $display("T|formal %0d %0d", d.size(), d.keep(1000000));
  endfunction
  function automatic void uses_plain(broad d);
    d = new;
    $display("T|plain %0d %0d", d.size(), d.keep(1000000));
  endfunction
  function automatic void uses_local();
    broad d;
    d = new;
    $display("T|local %0d %0d", d.size(), d.keep(1000000));
  endfunction
  function automatic void uses_block();
    begin
      part #(4) d;
      d = new;
      $display("T|block %0d %0d", d.size(), d.keep(1000000));
    end
  endfunction
  function automatic void uses_module();
    m = new;
    $display("T|module %0d %0d", m.size(), m.keep(1000000));
  endfunction
  function automatic void with_arguments();
    part #(1) d;
    d = new;
    uses_formal(null);
    uses_plain(null);
    uses_local();
    uses_block();
    d = new;
    $display("T|caller %0d", d.size());
  endfunction
  function automatic void with_plain();
    narrow d;
    narrow m;
    d = new;
    m = new;
    uses_formal(null);
    uses_plain(null);
    uses_local();
    uses_block();
    uses_module();
    d = new;
    $display("T|caller %0d %0d", d.size(), m.size());
  endfunction
  function automatic void after_block();
    begin narrow m; m = new; end
    m = new;
    $display("T|after block %0d %0d", m.size(), m.keep(1000000));
  endfunction
  initial begin
    with_arguments();
    with_plain();
    after_block();
  end
endmodule
