// In a method that runs often, `p = new` builds the class of the local or formal
// `p`, not that of the property it hides, and the property's outside the block.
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
  narrow p;
  static narrow s;
  function int plain(); begin broad p; p = new; return p.keep(1000000); end endfunction
  function int with_arguments(); begin part #(4) p; p = new; return p.keep(1000000); end endfunction
  function int of_static(); begin broad s; s = new; return s.keep(1000000); end endfunction
  function int formal(broad p); p = new; return p.keep(1000000); endfunction
  function int after();
    int x;
    begin broad p; p = new; x = p.keep(1000000); end
    p = new;
    return x + p.size();
  endfunction
  function int blocks();
    int x;
    begin narrow d; d = new; x = d.size(); end
    begin part #(4) d; d = new; x += d.keep(1000000); end
    return x;
  endfunction
endclass
module top;
  user u = new;
  int x;
  initial begin
    repeat (2) begin
      $display("T|%0d %0d %0d", u.plain(), u.with_arguments(), u.of_static());
      $display("T|%0d %0d %0d", u.formal(null), u.after(), u.blocks());
      for (int i = 0; i < 60; i++) begin
        x = u.plain() + u.with_arguments() + u.of_static();
        x = u.formal(null) + u.after() + u.blocks();
      end
    end
  end
endmodule
