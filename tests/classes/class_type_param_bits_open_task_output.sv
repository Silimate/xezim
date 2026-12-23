// An `output T` of a task, with and without a delay, in an object whose outer
// argument is unknown and in one where it is 8.
class item #(type T = logic [2:0]);
  T value;
  task at_once(output T a); a = 300; endtask
  task delayed(output T a); #1 a = 301; endtask
  task both(inout T a); #1 a = a + 10; endtask
  task by_local(output T a); T l; #1 l = 303; a = l; endtask
  task early(output T a); a = 304; #1; endtask
  task by_property(output T a); #1 value = 305; a = value; endtask
endclass
class outer #(int W = 6);
  class inner;
    item #(logic [W-1:0]) x;
    task run(string name);
      int a, b, c, d, e, g;
      x = new;
      c = 290;
      x.at_once(a); x.delayed(b); x.both(c); x.by_local(d); x.early(e); x.by_property(g);
      $display("T|%s %0d %0d %0d %0d %0d %0d", name, a, b, c, d, e, g);
    endtask
  endclass
endclass
module top;
  function int f(); return 9; endfunction
  outer #(f())::inner open;
  outer #(8)::inner known;
  int a, b;
  initial begin
    open = new; known = new;
    open.run("open"); known.run("known");
    open.x.delayed(a); open.x.at_once(b);
    $display("T|open from outside %0d %0d", a, b);
    known.x.delayed(a); known.x.at_once(b);
    $display("T|known from outside %0d %0d", a, b);
  end
endmodule
