// §8.9, §8.25: methods of the object of a static handle, `pk::held #(..)::one.max()`, among them
// methods with the names of built-in ones of arrays, strings and enumerations. Each value has the
// width of T, N and the number of the object: 165010 is `held #(logic [15:0], 5)`, object 1.
package pk;
  int log;
  class held #(type T = logic [11:0], int N = 3);
    static held #(T, N) one;
    static int q [$];
    static int d [];
    static int a [string];
    int id;
    int own [$];
    rand int r;
    constraint c { r == N; }
    function new(int i); id = i; own = '{i, N}; endfunction
    static function void put(held #(T, N) o); one = o; q = '{N, 9, 1}; d = new[N]; a["k"] = N; endfunction
    function int value(); return $bits(T) * 10000 + N * 1000 + id * 10; endfunction
    function int plain(); return $bits(T) * 10000 + N * 1000 + id * 10; endfunction
    function int max(int x); return $bits(T) * 10000 + N * 1000 + id * 10 + x; endfunction
    function int size(); return value(); endfunction
    function int len(); return value(); endfunction
    function int name(); return $bits(T) * 10000 + N * 1000 + id * 10; endfunction
    function int num(); return value(); endfunction
    function void delete(int x); log = value() + x; endfunction
    task push_back(int x); log = value() + x; endtask
    virtual function int first(); return $bits(T) * 10000 + N * 1000 + id * 10; endfunction
    virtual function int exists(int x); return value() + x; endfunction
    static function int sum(); return $bits(T) * 10000 + N * 1000; endfunction
    // The handle of another specialization, and that of the class itself.
    function string from_class();
      return $sformatf("%0d %0d %0d, %0d %0d %0d", one.max(1), held::one.size(), held #(T, N)::one.len(),
        held #(logic [15:0], 5)::one.max(1), held #(logic [15:0], 5)::one.size(), held #()::one.name());
    endfunction
  endclass
  // §8.20: `first` is virtual, the others are not.
  class over #(type T = logic [11:0], int N = 3) extends held #(T, N);
    function new(int i); super.new(i); endfunction
    function int max(int x); return -1; endfunction
    function int size(); return -2; endfunction
    virtual function int first(); return super.first() + 5; endfunction
  endclass
endpackage

class unit_held #(type T = logic [11:0]);
  static unit_held #(T) one;
  int id;
  function new(int i); id = i; endfunction
  static function void put(unit_held #(T) o); one = o; endfunction
  function int max(int x); return $bits(T) * 10000 + id * 10 + x; endfunction
  function int size(); return $bits(T) * 10000 + id * 10; endfunction
endclass

import pk::*;

class user #(type T = byte, int N = 2);
  int made [3];
  function new();
    made[0] = pk::held #(T, N)::one.max(3);
    made[1] = held #(T, N)::one.size();
    made[2] = pk::held #(T, N)::one.first();
  endfunction
  function string calls();
    string s;
    s = $sformatf("%0d %0d %0d %0d %0d %0d", pk::held #(T, N)::one.plain(), pk::held #(T, N)::one.max(3),
      held #(T, N)::one.size(), held #(T, N)::one.len(), pk::held #(T, N)::one.name(), held #(T, N)::one.num());
    pk::held #(T, N)::one.delete(3);
    return {s, $sformatf(" %0d", log)};
  endfunction
  static function string others();
    return $sformatf("%0d %0d %0d %0d", pk::held #(T, N)::one.first(), held #(T, N)::one.exists(3),
      pk::held #(T, N)::one.sum(), unit_held #(T)::one.max(3));
  endfunction
  task run(output int v);
    pk::held #(T, N)::one.push_back(4);
    v = log;
  endtask
endclass

module top;
  string first_run [32];
  int line, later;
  user #(logic [15:0], 5) u16;
  user #(byte, 2) u8;
  // Print the text of the first round and count others in the rounds after it.
  function automatic void show(int round, string what, string text);
    if (round == 0) begin
      $display("T|%s: %s", what, text);
      first_run[line] = text;
    end else if (first_run[line] != text) later++;
    line++;
  endfunction

  initial begin
    for (int none = 1; none >= 0; none--) begin
      begin held #(logic [15:0], 5) o; o = new(1); pk::held #(logic [15:0], 5)::put(o); end
      begin held #(byte, 2) o; o = new(2); pk::held #(byte, 2)::put(o); end
      begin unit_held #(logic [15:0]) o; o = new(4); unit_held #(logic [15:0])::put(o); end
      begin unit_held #(byte) o; o = new(5); unit_held #(byte)::put(o); end
      // The default specialization's handle is null at first.
      if (!none) pk::held #()::one = new(3);
      for (int i = 0; i < 100; i++) begin
        automatic string at = none ? "" : ", default too";
        automatic int v;
        line = 0;
        show(i, {"module", at}, $sformatf("%0d %0d %0d %0d %0d %0d", pk::held #(logic [15:0], 5)::one.plain(),
          pk::held #(logic [15:0], 5)::one.max(3), held #(logic [15:0], 5)::one.size(), held #(byte, 2)::one.len(),
          pk::held #(byte, 2)::one.name(), held #(byte, 2)::one.num()));
        pk::held #(byte, 2)::one.delete(3);
        v = log;
        pk::held #(logic [15:0], 5)::one.push_back(4);
        show(i, {"module, statements", at}, $sformatf("%0d %0d", v, log));
        show(i, {"module, virtual and static", at}, $sformatf("%0d %0d %0d %0d %0d",
          pk::held #(logic [15:0], 5)::one.first(), held #(byte, 2)::one.exists(3), pk::held #(byte, 2)::one.sum(),
          unit_held #(logic [15:0])::one.max(3), unit_held #(byte)::one.size()));
        u16 = new;
        u8 = new;
        show(i, {"class 16", at}, u16.calls());
        show(i, {"class 8", at}, u8.calls());
        show(i, {"class, others", at}, {user #(logic [15:0], 5)::others(), " ", user #(byte, 2)::others()});
        show(i, {"constructor", at}, $sformatf("%0d %0d %0d %0d %0d %0d", u16.made[0], u16.made[1], u16.made[2],
          u8.made[0], u8.made[1], u8.made[2]));
        u16.run(v);
        show(i, {"task", at}, $sformatf("%0d", v));
        // The built-in methods themselves.
        show(i, {"built-in", at}, $sformatf("%0d %0d %0d %0d %0d, %0d %0d", pk::held #(logic [15:0], 5)::q.size(),
          pk::held #(logic [15:0], 5)::q.sum(), pk::held #(byte, 2)::d.size(), pk::held #(byte, 2)::a.num(),
          pk::held #(byte, 2)::a.exists("k"), pk::held #(logic [15:0], 5)::one.own.size(),
          pk::held #(logic [15:0], 5)::one.own.sum()));
        v = pk::held #(logic [15:0], 5)::one.randomize();
        show(i, {"randomize", at}, $sformatf("%0d %0d", v, pk::held #(logic [15:0], 5)::one.r));
        // An object of a derived class (§8.20).
        begin over #(logic [15:0], 5) o; o = new(6); pk::held #(logic [15:0], 5)::put(o); end
        show(i, {"derived object", at}, $sformatf("%0d %0d %0d", pk::held #(logic [15:0], 5)::one.max(3),
          held #(logic [15:0], 5)::one.size(), pk::held #(logic [15:0], 5)::one.first()));
        begin held #(logic [15:0], 5) o; o = new(1); pk::held #(logic [15:0], 5)::put(o); end
      end
    end
    // From the class itself.
    for (int i = 0; i < 100; i++) begin
      line = 0;
      show(i, "inside", pk::held #(byte, 2)::one.from_class());
    end
    $display("T|later: %0d", later);
    $finish;
  end
endmodule
