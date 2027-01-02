// §8.4, §8.25: `one` is null in `held #(logic [15:0], 5)` and has an object in other specializations.
// A method that is not virtual and reads no member of the object runs on the class of the handle.
package pk;
  class held #(type T = logic [11:0], int N = 3);
    static held #(T, N) one;
    held #(T, N) next_one;
    static function void put(held #(T, N) o); one = o; endfunction
    function int plain(); return $bits(T) * 10000 + N * 1000; endfunction
    function int max(int x); return $bits(T) * 10000 + N * 1000 + x; endfunction
    function int size(); return $bits(T) * 10000 + N * 1000; endfunction
    static function int name(); return $bits(T) * 10000 + N * 1000; endfunction
    function string from_class();
      return $sformatf("%0d %0d", held #(logic [15:0], 5)::one.max(1), held #(logic [15:0], 5)::one.plain());
    endfunction
  endclass
  class over #(type T = logic [11:0], int N = 3) extends held #(T, N);
    function string below(); return $sformatf("%0d %0d", over #(logic [15:0], 5)::one.max(1), one.max(1)); endfunction
  endclass
endpackage

class unit_held #(type T = logic [11:0]);
  static unit_held #(T) one;
  function int plain(); return $bits(T) * 10000; endfunction
  function int max(int x); return $bits(T) * 10000 + x; endfunction
endclass

import pk::*;

class user #(type T = byte, int N = 2);
  function string calls();
    return $sformatf("%0d %0d %0d %0d", pk::held #(T, N)::one.plain(), pk::held #(T, N)::one.max(3),
      held #(T, N)::one.size(), unit_held #(T)::one.max(3));
  endfunction
endclass

module top;
  string first_run [32];
  int line, later;
  user #(logic [15:0], 5) u16;
  held #(byte, 2) h;
  over #(byte, 2) o;
  function automatic void show(int round, string what, string text);
    if (round == 0) begin
      $display("T|%s: %s", what, text);
      first_run[line] = text;
    end else if (first_run[line] != text) later++;
    line++;
  endfunction

  initial begin
    u16 = new;
    h = new;
    o = new;
    for (int none = 1; none >= 0; none--) begin
      pk::held #(byte, 2)::put(h);
      if (!none) pk::held #()::one = new;
      for (int i = 0; i < 100; i++) begin
        automatic string at = none ? "" : ", default has one";
        line = 0;
        show(i, {"module", at}, $sformatf("%0d %0d %0d", pk::held #(logic [15:0], 5)::one.plain(),
          pk::held #(logic [15:0], 5)::one.max(3), held #(logic [15:0], 5)::one.size()));
        show(i, {"unit", at}, $sformatf("%0d %0d", unit_held #(logic [15:0])::one.plain(),
          unit_held #(logic [15:0])::one.max(3)));
        show(i, {"class", at}, u16.calls());
        show(i, {"inside", at}, {h.from_class(), " ", o.below()});
        // §8.10: a static method needs no object.
        show(i, {"static", at}, $sformatf("%0d %0d", pk::held #(logic [15:0], 5)::one.name(),
          pk::held #(byte, 2)::one.next_one.name()));
      end
    end
    $display("T|later: %0d", later);
    $finish;
  end
endmodule
