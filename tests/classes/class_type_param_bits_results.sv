// §8.25, §11.6.1, §13.4.1: the results of methods typed by a type parameter,
// by a vector or class typedef that a parameter sizes, or by a vector sized by
// `$bits(T)`: returned or assigned to the method's name, in static and object
// methods, and called from a class whose own parameter has the same name.
package pk;
  typedef struct packed {logic [3:0] h; logic signed [6:0] l;} st_t;
endpackage
class res #(type T = logic [15:0], int W = 8);
  typedef logic [W-1:0] w_t;
  typedef logic signed [W:0] sw_t;
  T kept;
  static function T add(T a, T b); return a + b; endfunction
  static function T add_n(T a, T b); add_n = a + b; endfunction
  static function T add_l(T a, T b); T r; bit o; {o, r} = a + b; return r ^ T'(o); endfunction
  static function T ones(); return '1; endfunction
  static function w_t wadd(w_t a, w_t b); return a + b; endfunction
  static function sw_t sadd(w_t a, w_t b); return a - b; endfunction
  static function logic [$bits(T):0] carry(T a, T b); return a + b; endfunction
  static function logic [W*2-1:0] cat2(w_t a, w_t b); return {a, b}; endfunction
  function T oadd(T a, T b); return a + b; endfunction
  function T oadd_n(T a, T b); oadd_n = a + b; endfunction
  function T oset(T a); kept = a; oset = kept; endfunction
  function T bits_of(T a); bits_of = '0; for (int i = 0; i < $bits(T); i++) bits_of = bits_of | (a & (T'(1) << i)); endfunction
  function w_t owadd(w_t a, w_t b); return a + b; endfunction
  function logic [$bits(T):0] ocarry(T a, T b); return a + b; endfunction
  virtual function int cmp(T a, T b); return (a < b) ? 1 : 0; endfunction
  function int neg(T a); return a >>> 1; endfunction
endclass
// A caller whose own parameter has the same name and another type.
class user #(type T = bit [7:0]);
  function longint via(longint x);
    res #(longint, 40) r = new;
    return r.oadd(x, 1) + res#(longint, 40)::add(x, 2) + r.oadd_n(x, 3);
  endfunction
  function int sgn(int x);
    res #(logic signed [5:0]) r = new;
    return r.neg(x) + r.cmp(x, 0) * 100;
  endfunction
  static function T own(T a); return res#(T)::add(a, a); endfunction
endclass
class derived extends res #(logic [39:0], 33);
  function logic [47:0] all(logic [39:0] a); return {oadd(a, 1), 8'(owadd(33'(a), 1))}; endfunction
endclass
module top;
  typedef logic [47:0] w48;
`define R(n, T, W) begin \
    res #(T, W) o = new; string s; \
    s = $sformatf("%h %h %h %h %h", res#(T, W)::add(a, b), res#(T, W)::add_n(a, b), res#(T, W)::add_l(a, b), res#(T, W)::ones(), res#(T, W)::carry(a, b)); \
    s = $sformatf("%s %h %h %h", s, res#(T, W)::wadd(a, b), res#(T, W)::sadd(b, a), res#(T, W)::cat2(a, b)); \
    s = $sformatf("%s | %h %h %h %h %h %h %0d %0d", s, o.oadd(a, b), o.oadd_n(a, b), o.oset(a), o.bits_of(a), o.owadd(a, b), o.ocarry(a, b), o.cmp(a, b), o.neg(a)); \
    if (k inside {0, 39}) $display("T|%s %0d %s", n, k, s); end
  initial begin
    user #() u = new; user #(w48) uw = new; derived d = new;
    logic [63:0] a, b;
    for (int k = 0; k < 40; k++) begin
      a = 64'hfedc_ba98_f654_32f0; b = 64'h8888_8888_8888_88a7;
      `R("l16", logic [15:0], 8)
      `R("l40", logic [39:0], 33)
      `R("lint", longint, 64)
      `R("s6", logic signed [5:0], 5)
      `R("byte", byte, 12)
      `R("st", pk::st_t, 3)
      `R("b1", bit, 1)
      if (k inside {0, 39}) $display("T|use %0d %0d %0d %0d %0d %h %h %h", k, u.via(64'h1_0000_0000), uw.via(64'h7_ffff_ffff), u.sgn(-7), uw.sgn(9), user#(byte)::own(200), user#(w48)::own(a), d.all(a));
      else begin void'(u.via(k)); void'(uw.via(k)); void'(u.sgn(k)); void'(uw.sgn(k)); void'(user#(byte)::own(k)); void'(user#(w48)::own(k)); void'(d.all(k)); end
    end
    $finish;
  end
endmodule
