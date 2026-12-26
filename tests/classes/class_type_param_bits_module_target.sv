// A subroutine that sets a variable of the module builds the variable's class,
// also if its caller has a local of the name, or an instance has another class.
class word #(type T = logic [2:0]);
  T v;
  function int keep(int i); v = i; return int'(v); endfunction
endclass
typedef word #(logic [3:0]) w4_t;
module child #(parameter int W = 4);
  word #(logic [W-1:0]) e;
  function automatic void put(string who);
    e = new;
    $display("T|child %0d %s %0d", W, who, e.keep(2147483647));
  endfunction
  task automatic hides(string who);
    w4_t e = new;
    put(who);
    $display("T|child %0d %s own %0d", W, who, e.keep(2147483647));
  endtask
endmodule
module top;
  word #(logic [7:0]) e;
  word #(logic [16:0]) q[$];
  child #(9) c9 ();
  child #(20) c20 ();
  task automatic set(string who);
    e = new;
    $display("T|module %s %0d", who, e.keep(2147483647));
    if (q.size() == 0) q.push_back(null);
    q[0] = new;
    $display("T|element %s %0d", who, q[0].keep(2147483647));
  endtask
  task automatic hides(string who);
    begin
      automatic w4_t e = new;
      begin
        automatic word #(logic [6:0]) e;
        automatic w4_t q[2];
        begin automatic word #(logic [7:0]) e = new; end
        q[1] = new;
        begin automatic word #(logic [11:0]) h = new; set(who); end
      end
    end
  endtask
  initial begin
    set("plain");
    repeat (2) begin
      automatic word #(logic [6:0]) e;
      begin
        automatic word #(logic [11:0]) e = new;
        hides("nested");
        $display("T|own %0d", e.keep(2147483647));
      end
      e = new;
      set("block");
      c9.hides("hidden");
      c20.hides("hidden");
      c9.put("top");
      #1;
    end
  end
endmodule
