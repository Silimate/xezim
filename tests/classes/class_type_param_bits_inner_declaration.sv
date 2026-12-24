// `d = new` builds the class of the `d` in scope, after a block that declares
// another `d`, whatever class the callers' `d` has.
class word #(type T = logic [2:0]);
  T v;
  function int keep(int i); v = i; return int'(v); endfunction
endclass
typedef word #(logic [3:0]) w4_t;
typedef word #(logic [6:0]) w7_t;
typedef word #(logic [31:0]) w32_t;
module top;
  word #(logic [7:0]) d;
  task automatic wide_formal(string who, input word #(logic [31:0]) d);
    begin w4_t d; end
    d = new;
    $display("T|wide formal %s %0d", who, d.keep(2147483647));
  endtask
  function automatic void narrow_formal(string who, input word #(logic [16:0]) d);
    begin w7_t d; end
    d = new;
    $display("T|formal %s %0d", who, d.keep(2147483647));
  endfunction
  task automatic of_local(string who);
    word #(logic [7:0]) d = new;
    begin w7_t d; end
    d = new;
    $display("T|local %s %0d", who, d.keep(2147483647));
  endtask
  task automatic all(string who);
    wide_formal(who, null);
    narrow_formal(who, null);
    of_local(who);
  endtask
  task automatic after_block(string who, input word #(logic [31:0]) d);
    begin word #(logic [3:0]) d = new; end
    begin word #(logic [3:0]) e = new; all(who); end
  endtask
  initial begin
    all("plain");
    repeat (2) begin
      automatic w4_t d = new;
      begin
        automatic w32_t d = new;
        all("wide");
        $display("T|wide own %0d", d.keep(2147483647));
      end
      begin
        automatic word #(logic [16:0]) d;
        d = new;
        all("outer");
        $display("T|outer own %0d", d.keep(2147483647));
      end
      after_block("nested", null);
      d = new;
      $display("T|own %0d", d.keep(2147483647));
      #1;
    end
  end
endmodule
