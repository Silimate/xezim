// §8.10, §8.25: the locals of a static method that are declared with a type
// parameter have the width, sign and value set of the type that the call's
// specialization binds, also once the method is compiled.
package pk;
  typedef struct packed {logic [3:0] h; logic [6:0] l;} st_t;
  class held #(type T = logic [11:0]);
    static function logic [47:0] sum(logic [47:0] a);
      bit o; T r;
      {o, r} = a;
      return {o, 40'(r)};
    endfunction
  endclass
endpackage

class box #(type T = logic [31:0]);
  typedef T alias_t;
  // A carry in the bit above the local (§11.4.12.1).
  static function logic [47:0] carry(logic [39:0] a, logic [39:0] b);
    bit o; T r;
    {o, r} = {1'b0, T'(a)} + {1'b0, T'(b)};
    return {o, 40'(r)};
  endfunction
  static function logic [47:0] join_it(logic [47:0] a); T r; r = a; return {r, 4'h9}; endfunction
  static function logic [47:0] aliased(logic [47:0] a); alias_t r; r = a; return {r, 4'h9}; endfunction
  static function logic [47:0] pair(logic [47:0] a);
    T r, s;
    r = a;
    s = a >> 1;
    return {r, s};
  endfunction
  static function logic [47:0] nested(logic [47:0] a);
    logic [47:0] z = 0;
    for (int i = 0; i < 3; i++) begin
      T r = a + i;
      z = {z[43:0], 4'(r >> 4)} + {r, 1'b1};
    end
    return z;
  endfunction
  static function logic [47:0] kept(logic [47:0] a); static T r; r = a; return {r, 4'h9}; endfunction
  static function string start(); T r; return $sformatf("%b", {r, 1'b1}); endfunction
  static function logic [47:0] both(logic [47:0] a); return join_it(a) ^ pair(a); endfunction
  static task put(logic [47:0] a, output logic [47:0] z); T r; r = a; z = {r, 4'h9}; endtask
  function logic [47:0] from_object(logic [47:0] a); return join_it(a) + pair(a); endfunction
endclass

// The parameter of a base class, bound by an `extends` clause.
class over #(type U = logic [5:0]) extends box #(U);
  static function logic [47:0] own(logic [47:0] a); U r; r = a; return {r, 4'h9}; endfunction
  static function logic [47:0] base(logic [47:0] a); T r; r = a; return {r, 4'h9}; endfunction
endclass
class wide_over #(int W = 4) extends box #(logic [W:0]);
  static function logic [47:0] of(logic [47:0] a); return join_it(a); endfunction
endclass
class plain8 extends box #(logic [7:0]);
  static function logic [47:0] of(logic [47:0] a); return join_it(a); endfunction
endclass
class plain20 extends box #(logic [19:0]);
  static function logic [47:0] of(logic [47:0] a); return join_it(a); endfunction
endclass

// A caller with a parameter of the same name.
class caller #(type T = logic [9:0]);
  static function logic [47:0] other(logic [47:0] a);
    T r;
    r = box#(logic [15:0])::join_it(a);
    return {r, 4'h9};
  endfunction
  static function logic [47:0] twice(logic [47:0] a);
    T r;
    r = a;
    return box#(logic [15:0])::join_it(box#(logic [6:0])::join_it(r));
  endfunction
endclass
class sized #(int N = 4);
  typedef logic [N-1:0] v_t;
  static function logic [47:0] of(logic [47:0] a); return box#(v_t)::join_it(a); endfunction
endclass

module top;
  typedef logic [15:0] b16;
  typedef logic signed [7:0] s8;
  typedef bit [39:0] b40;
  logic [47:0] v = 48'hfedc_ba98_7654, z;
  box #(b16) o16;
  box #(s8) o8;
`define SHOW(T) \
      box#(T)::put(v, z); \
      s = $sformatf("%h %h %h %h %h %h %h %h", box#(T)::carry(40'hff_ffff_f1f3, 40'h1f), box#(T)::join_it(v), \
          box#(T)::aliased(v), box#(T)::pair(v), box#(T)::nested(v), box#(T)::kept(v), box#(T)::both(v), \
          z); \
      if (k inside {0, 39}) $display("T|%0d %s", k, s);
  initial begin
    string s;
    o16 = new;
    o8 = new;
    for (int k = 0; k < 40; k++) begin
      `SHOW(b16)
      `SHOW(s8)
      `SHOW(b40)
      `SHOW(byte)
      `SHOW(pk::st_t)
      `SHOW(logic [4:0])
      s = $sformatf("%h %h %h %h", over#(b16)::own(v), over#(b16)::base(v), over#(s8)::pair(v), over#()::join_it(v));
      s = $sformatf("%s %h %h", s, wide_over#(8)::of(v), wide_over#()::of(v));
      s = $sformatf("%s %h %h", s, plain8::of(v), plain20::of(v));
      if (k inside {0, 39}) $display("T|%0d %s", k, s);
      s = $sformatf("%h %h %h %h", caller#(s8)::other(v), caller#(s8)::twice(v), sized#(6)::of(v), sized#()::of(v));
      s = $sformatf("%s %h %h", s, pk::held#(b16)::sum(v), pk::held#()::sum(v));
      s = $sformatf("%s %h %h", s, o16.from_object(v), o8.from_object(v));
      if (k inside {0, 39}) $display("T|%0d %s", k, s);
      // A 2-state local starts at 0, a 4-state one at x (§6.8).
      s = $sformatf("%s %s", box#(b40)::start(), box#(byte)::start());
      s = {s, " ", box#(b16)::start()};
      if (k == 39) $display("T|%0d %s", k, s);
    end
    $finish;
  end
endmodule
