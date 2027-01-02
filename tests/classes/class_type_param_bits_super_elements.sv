// super.s[i][b] of a static array that the class hides with one of another type.
class base #(int W = 8);
  typedef logic [W-1:0] w_t;
  static logic [W-1:0] a [2];
  static w_t b [2];
  static logic [W+3:4] c [2];
  static logic [0:W-1] d [2];
  static logic [1:0][W-1:0] e [2];
  static logic [W-1:0] f [2][2];
endclass

class fixed extends base #(12);
  static logic [3:0] a [2];
  static byte b [2];
  static logic [31:0] c [2];
  static logic [31:0] d [2];
  static logic [23:0] e [2];
  static logic [3:0] f [2][2];
  function void put(int x);
    super.a[1][x] = 1;
    super.b[1][x] = 1;
    super.c[1][x+4] = 1;
    super.d[1][x] = 1;
    super.e[1][1][x] = 1;
    super.f[1][0][x] = 1;
  endfunction
  function string get(int x);
    return $sformatf("%b%b%b%b%b%b", super.a[1][x], super.b[1][x], super.c[1][x+4],
                     super.d[1][x], super.e[1][1][x], super.f[1][0][x]);
  endfunction
endclass

class param #(int N = 4) extends base #(N);
  static logic [3:0] a [2];
  static byte b [2];
  static logic [31:0] c [2];
  static logic [31:0] d [2];
  static logic [23:0] e [2];
  static logic [3:0] f [2][2];
  function void put(int x);
    super.a[1][x] = 1;
    super.b[1][x] = 1;
    super.c[1][x+4] = 1;
    super.d[1][x] = 1;
    super.e[1][1][x] = 1;
    super.f[1][0][x] = 1;
  endfunction
  function string get(int x);
    return $sformatf("%b%b%b%b%b%b", super.a[1][x], super.b[1][x], super.c[1][x+4],
                     super.d[1][x], super.e[1][1][x], super.f[1][0][x]);
  endfunction
endclass

module top;
  typedef base #(12) base_t;
  fixed s;
  param #(12) p;

  function void clear();
    foreach (base_t::a[i]) begin
      base_t::a[i] = 0;
      base_t::b[i] = 0;
      base_t::c[i] = 0;
      base_t::d[i] = 0;
      base_t::e[i] = 0;
      base_t::f[1][i] = 0;
    end
  endfunction

  function void show(string name, string bits);
    $display("T|%s %s %h %h %h %h %h %h", name, bits, base_t::a[1], base_t::b[1], base_t::c[1],
             base_t::d[1], base_t::e[1], base_t::f[1][0]);
  endfunction

  initial begin
    s = new;
    p = new;
    for (int x = 2; x < 12; x += 3) begin
      clear();
      s.put(x);
      show("fixed", s.get(x));
      clear();
      p.put(x);
      show("param", p.get(x));
    end
    $finish;
  end
endmodule
