// A method of a class of a module reads, writes and calls the same object
// through a variable of the module, also when the caller has one of the name.
class node;
  int x;
  function new(int i = 0); x = i; endfunction
  function int set(int i); x = i; return x; endfunction
  function int get(); return x; endfunction
endclass
class held;
  int x;
endclass
module child #(int I = 0);
  class held;
    int x;
    function void set(int i); x = i; endfunction
    function int get(); return x; endfunction
  endclass
  held held;
  node kept;
  class user;
    function int put(int i); held.set(i); return held.x; endfunction
    function int read(int i); held.x = i; return held.get(); endfunction
    static function int fixed(int i); held.set(i); return held.x; endfunction
    function int other(int i); kept.set(i); return kept.x; endfunction
  endclass
  user u;
  initial begin held = new; kept = new(1); u = new; end
endmodule
module top;
  child #(1) a();
  child #(2) b();
  node held;
  int kept = 1;
  initial begin
    held = new(100);
    #1;
    $display("T|a %0d %0d", a.u.put(7), a.u.read(8));
    $display("T|b %0d %0d", b.u.read(9), b.u.put(10));
    $display("T|static %0d %0d", a.u.fixed(11), b.u.fixed(12));
    $display("T|objects %0d %0d %0d", a.held.x, b.held.x, held.x);
    $display("T|other %0d %0d", a.u.other(13), b.u.other(14));
  end
endmodule
