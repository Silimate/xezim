// §8.23, §8.25, §11.2.1: the argument of `outer` is a constant expression of
// each kind, and is evaluated in the scope that has the declaration.
package pk;
  typedef enum int {LOW = 3, HIGH = 11} level_t;
  localparam int P = 13;
  function automatic int plus(int k);
    return k + P;
  endfunction
endpackage

class sizes;
  static function int of(int k);
    return k + 1;
  endfunction
endclass

class outer #(int W = 4, type T = bit [W-1:0]);
  class inner;
    bit [W-1:0] p;
    T t;
    function void go(string name);
      bit [W-1:0] l;
      p = '1;
      t = '1;
      l = '1;
      $display("T|%s %0d %0d %0d %0d", name, W, $countones(p), $countones(t), $countones(l));
    endfunction
  endclass
endclass

// The argument reads a parameter of the class around the declaration.
class plain #(int W = 4);
  class inner;
    bit [W-1:0] p;
    function void go();
      p = '1;
      $display("T|class %0d %0d", W, $countones(p));
    endfunction
  endclass
endclass

class host #(int N = 5);
  plain #(sizes::of(N))::inner k;
  function void go();
    k = new;
    k.go();
  endfunction
endclass

interface bus #(int B = 6) ();
  logic [B-1:0] d;
endinterface

module sub #(int N = 8) (bus b, output logic [N-1:0] o);
  import pk::HIGH;
  typedef struct packed {logic [N-1:0] a; logic [2:0] b;} pair_t;
  typedef struct packed {byte a; byte b;} cfg_t;
  localparam cfg_t CFG = '{a: 8'(N), b: 8'(N + 2)};
  localparam int LIST [3] = '{N, N + 1, N + 2};
  logic [N-1:0] sig;
  logic [3:0] arr [N][2];
  function automatic int own(int k);
    for (int i = 0; i < 3; i++) k++;
    return k + N;
  endfunction
  outer #(own(1))::inner k1;
  outer #(pk::plus(N))::inner k2;
  outer #(sizes::of(N))::inner k3;
  outer #($bits(pair_t))::inner k4;
  outer #($bits(sig) + 1)::inner k5;
  outer #($size(arr) + $size(arr, 2))::inner k6;
  outer #(CFG.b)::inner k7;
  outer #(LIST[own(0) - N - 2])::inner k8;
  outer #(HIGH)::inner k9;
  outer #($bits(b.d))::inner k10;
  outer #($bits(o))::inner k11;
  outer #($clog2(1 << N))::inner k12;
  initial begin
    #N;
    k1 = new; k2 = new; k3 = new; k4 = new; k5 = new; k6 = new;
    k7 = new; k8 = new; k9 = new; k10 = new; k11 = new; k12 = new;
    k1.go("own function");
    k2.go("package function");
    k3.go("class function");
    k4.go("bits of a type");
    k5.go("bits of a signal");
    k6.go("array query");
    k7.go("member");
    k8.go("element");
    k9.go("enum name");
    k10.go("bits in an interface");
    k11.go("bits of a port");
    k12.go("clog2");
  end
  for (genvar g = N; g < N + 2; g++) begin : loop
    localparam int L = g + 3;
    outer #(g)::inner of_genvar;
    outer #(L)::inner of_local;
    outer #(own(g))::inner of_call;
    initial begin
      #(20 + g + N * 2);
      of_genvar = new; of_local = new; of_call = new;
      of_genvar.go("genvar");
      of_local.go("localparam");
      of_call.go("call with a genvar");
    end
  end
endmodule

module top;
  bus #(7) b1 ();
  bus #(9) b2 ();
  logic [9:0] o1;
  logic [10:0] o2;
  sub #(10) s1 (b1, o1);
  sub #(11) s2 (b2, o2);
  host #(6) h6;
  host #(14) h14;
  initial begin
    h6 = new; h14 = new;
    h6.go();
    h14.go();
  end
endmodule
