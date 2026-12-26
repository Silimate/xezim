// §6.20.3, §10.7: an element of a local array of a type parameter has the size
// and the sign of the type that the parameter is bound to.
typedef logic signed [4:0] five_t;
typedef struct packed {logic [3:0] x; logic [3:0] y;} pair_t;
typedef struct {int n; string s;} record_t;

class store #(type T = byte);
  function void go(string name, int v);
    T a [2];
    T m [2][2];
    T d [];
    a[0] = v;
    a[1] = -1;
    m[1][0] = v;
    d = new [2];
    d[1] = v;
    $display("T|%s %0d %0d %0d %0d %0d", name, a[0], a[1], m[1][0], d[1], $bits({a[0], a[1]}));
    a[0] += 1;
    a[1] = a[0];
    a[1]++;
    $display("T|%s %0d %0d", name, a[0], a[1]);
  endfunction
endclass

class keep #(type T = string);
  function T go(T v);
    T a [2];
    T b [2];
    a[1] = v;
    b = a;
    b[0] = b[1];
    return b[0];
  endfunction
endclass

module top;
  store #(byte) s1;
  store #(five_t) s2;
  store #(logic [6:0]) s3;
  store #(pair_t) s4;
  store #(int unsigned) s5;
  store #(longint) s6;
  store #(logic [99:0]) s7;
  keep #(string) k1;
  keep #(real) k2;
  keep #(record_t) k3;
  record_t r;
  initial begin
    s1 = new; s2 = new; s3 = new; s4 = new; s5 = new; s6 = new; s7 = new;
    k1 = new; k2 = new; k3 = new;
    s1.go("byte", 300);
    s2.go("five_t", 300);
    s3.go("logic [6:0]", 300);
    s4.go("pair_t", 300);
    s5.go("int unsigned", 300);
    s6.go("longint", 300);
    s7.go("logic [99:0]", 300);
    r = '{7, "seven"};
    r = k3.go(r);
    $display("T|keep %s %0.2f %0d %s", k1.go("text"), k2.go(2.5), r.n, r.s);
  end
endmodule
