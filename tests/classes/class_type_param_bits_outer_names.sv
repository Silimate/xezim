// §8.25, §23.9: what a name in an argument of `outer` is, where other scopes
// have something else of that name.
class outer #(int W = 4, type T = logic [W-1:0]);
  class inner;
    T p;
    function void go(string name);
      p = 40'hff_ffff_ffff;
      $display("T|%s %0d %h", name, W, p);
    endfunction
  endclass
endclass

class sized #(int N = 1);
  typedef logic [N-1:0] t;
  static function int of(int k);
    return N + k;
  endfunction
endclass

// Objects with equal strings have one specialization, and share `n`.
class text #(string S = "x");
  class inner;
    static int n;
    function void go(string name);
      n++;
      $display("T|%s %s %0d %0d", name, S, S.len(), n);
    endfunction
  endclass
endclass

package pk;
  localparam int IMPORTED = 7;
endpackage

module other;
  parameter int width = 8;
  parameter int IMPORTED = 5;
  parameter int N = 6;
  initial if (width + IMPORTED + N == 0) $display("no");
endmodule

module sub #(int N = 5);
  localparam int L = N + 1;
  function automatic int own(int k);
    return k + N;
  endfunction
  outer #($bits(sized #(N)::t))::inner bits;
  outer #(sized #(L)::of(1))::inner of;
  outer #(sized #(own(1))::of(L))::inner nested;
  initial begin
    bits = new;
    of = new;
    nested = new;
    #N bits.go("bits");
    of.go("of");
    nested.go("nested");
  end
endmodule

import pk::IMPORTED;

module top;
  // A value that elaboration leaves for the start.
  function automatic int twice(int k);
    int q [$];
    q.push_back(k);
    q.push_back(k);
    return q[0] + q[1];
  endfunction
  localparam int P = twice(3);
  localparam int R = twice(P);
  localparam int N = 3;
  localparam int L = 2;

  function automatic int next();
    return P + 1;
  endfunction
  function automatic int width(int k);
    return k;
  endfunction
  function automatic string name();
    return "abc";
  endfunction

  outer #(P)::inner late;
  outer #(R)::inner later;
  outer #(next())::inner reads_late;
  outer #(width(12))::inner call;
  outer #(IMPORTED)::inner imported;
  text #(name())::inner s0;
  text #("abc")::inner s1;
  text #({name(), "d"})::inner s2;
  if (1) begin : blk
    outer #(P)::inner late;
  end
  for (genvar i = 1; i < 3; i++) begin : l
    outer #(P)::inner late;
    outer #(next() + i)::inner both;
  end

  class user;
    outer #(P)::inner late;
    outer #(next())::inner reads_late;
    function void go();
      late = new;
      reads_late = new;
      late.go("late in a class");
      reads_late.go("reads_late in a class");
    endfunction
  endclass

  user u;
  sub #(10) u0 ();
  sub #(11) u1 ();
  other o ();
  initial begin
    late = new;
    later = new;
    reads_late = new;
    call = new;
    imported = new;
    s0 = new;
    s1 = new;
    s2 = new;
    u = new;
    blk.late = new;
    l[1].late = new;
    l[1].both = new;
    l[2].both = new;
    late.go("late");
    later.go("later");
    reads_late.go("reads_late");
    call.go("call");
    imported.go("imported");
    s0.go("function");
    s1.go("literal");
    s2.go("concatenation");
    blk.late.go("late in a block");
    l[1].late.go("late in a loop");
    l[1].both.go("both 1");
    l[2].both.go("both 2");
    u.go();
  end
endmodule
