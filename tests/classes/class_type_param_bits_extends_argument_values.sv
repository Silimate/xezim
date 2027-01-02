// The value of a parameter in the arguments of a specialized class that an
// `extends` calls: negative, of 64 bits, real, or a string with any characters.
// A name in a string, after `.` or `::`, or in a literal is no parameter.
package consts;
  localparam int Q = 21;
endpackage
class base #(longint N = 1, string S = "none");
  function string show(); return $sformatf("%0d %s", N, S); endfunction
endclass
class twice #(int A = 2);
  static function int get(); return A * 2; endfunction
endclass
class wide #(longint A = 2);
  static function longint get(); return A; endfunction
endclass
class cents #(real A = 2.0);
  static function int get(); return int'(A * 100); endfunction
endclass
class text #(string A = "none", int B = 1);
  static function string get(); return {"<", A, ">"}; endfunction
  static function int size(); return A.len() * 10 + B; endfunction
endclass
class minus_three extends base #(twice #(-3)::get()); endclass
class minus #(int Q = 5) extends base #(twice #(8 - Q)::get()); endclass
class long_value #(longint Q = 5) extends base #(wide #(Q)::get()); endclass
class real_value #(real Q = 5.0) extends base #(cents #(1.0 - Q / 4)::get()); endclass
class real_minus #(real Q = 5.0) extends base #(cents #(1.0 - Q)::get()); endclass
class in_string #(int Q = 5) extends base #(text #("Q, (Q)", Q)::size(), text #("Q, (Q)", Q)::get()); endclass
class of_string #(string Q = "none") extends base #(.S(text #(Q)::get())); endclass
class same_name #(int A = 5) extends base #(twice #(.A(A))::get()); endclass
class scoped #(int Q = 5) extends base #(twice #(consts::Q + Q)::get()); endclass
class in_literal #(int b1 = 5, int hA = 6) extends base #(twice #(4'b1 + 8'hA + hA)::get()); endclass
module top;
  minus_three a;
  minus #(-3) b;
  long_value #(64'sh123456789abcdef0) c;
  long_value #(-64'sd5000000000) d;
  real_value #(2.0) e;
  real_minus #(-0.5) f;
  in_string #(7) g;
  of_string #("a\"b") h;
  of_string #("a, b") i;
  of_string #("a)b(") j;
  same_name #(-3) k;
  scoped l;
  in_literal m;
  function automatic void build();
    int Q = 9, A = 9, b1 = 9, hA = 9;
    a = new; b = new; c = new; d = new; e = new; f = new; g = new;
    h = new; i = new; j = new; k = new; l = new; m = new;
    if (Q + A + b1 + hA != 36) $display("T|locals changed");
  endfunction
  initial begin
    build();
    $display("T|%s, %s", a.show(), b.show());
    $display("T|%s, %s", c.show(), d.show());
    $display("T|%s, %s", e.show(), f.show());
    $display("T|%s, %s, %s, %s", g.show(), h.show(), i.show(), j.show());
    $display("T|%s, %s, %s", k.show(), l.show(), m.show());
  end
endmodule
