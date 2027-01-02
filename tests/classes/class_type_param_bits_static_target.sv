// §8.7, §8.9, §8.25: `held #(..)::one = new` with the arguments by name, out of order, and with those of
// the class that runs it. Each value has the width of T, N and the number of the object.
package pk;
  class held #(type T = logic [11:0], int N = 3);
    static held #(T, N) one;
    held #(T, N) next_one;
    int id;
    function new(int i); id = i; endfunction
    function int plain(); return $bits(T) * 10000 + N * 1000 + id * 10; endfunction
    function int max(int x); return $bits(T) * 10000 + N * 1000 + id * 10 + x; endfunction
  endclass
endpackage

import pk::*;

class user #(type T = byte, int N = 2);
  static function void mk(int i);
    pk::held #(T, N)::one = new(i);
    pk::held #(T, N)::one.next_one = new(i + 1);
    held #(.N(N + 1), .T(T))::one = new(i + 2);
  endfunction
  static function string calls();
    return $sformatf("%0d %0d %0d %0d", pk::held #(T, N)::one.plain(), pk::held #(T, N)::one.next_one.max(3),
      held #(.N(N + 1), .T(T))::one.plain(), held #(.N(N + 1), .T(T))::one.max(3));
  endfunction
endclass

module top;
  int later;
  string s, was;
  initial begin
    pk::held #(.N(6), .T(shortint))::one = new(1);
    pk::held #(.N(6), .T(shortint))::one.next_one = new(2);
    held #(.T(byte))::one = new(3);
    $display("T|module, by name: %0d %0d %0d %0d", pk::held #(.N(6), .T(shortint))::one.plain(),
      pk::held #(.N(6), .T(shortint))::one.max(3), pk::held #(.N(6), .T(shortint))::one.next_one.plain(),
      held #(.T(byte))::one.plain());
    user #(logic [22:0], 5)::mk(4);
    user #(.N(7))::mk(7);
    for (int i = 0; i < 100; i++) begin
      s = {user #(logic [22:0], 5)::calls(), " ", user #(.N(7))::calls()};
      if (i == 0) $display("T|class: %s", s);
      else if (s != was) later++;
      was = s;
    end
    $display("T|later: %0d", later);
    $finish;
  end
endmodule
