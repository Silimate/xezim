// §8.25, §23.9: packed ranges sized by `$bits` of a type of the class and by a
// constant around it, where two scopes have a class of the same name.
package pa;
  localparam int N = 3;
  class cfg #(int W = 4);
    typedef logic [W-1:0] a_t;
    logic [$bits(a_t)-1:0] p;
    logic [$bits(a_t)+N-1:0] q;
    function void go(string name);
      p = '1;
      q = '1;
      $display("T|%s %h %h", name, p, q);
    endfunction
  endclass
endpackage

package pb;
  localparam int N = 5;
  class cfg #(int W = 4);
    typedef logic [W+0:0] a_t;
    logic [$bits(a_t)-1:0] p;
    logic [$bits(a_t)+N-1:0] q;
    function void go(string name);
      p = '1;
      q = '1;
      $display("T|%s %h %h", name, p, q);
    endfunction
  endclass
endpackage

module sub #(int M = 3);
  class box #(int W = 4);
    typedef logic [W-1:0] w_t;
    typedef logic [$bits(w_t)*M-1:0] all_t;
    // No parameter changes this one.
    typedef logic [7:0] byte_t;
    typedef logic [$bits(byte_t)*2-1:0] two_t;
    logic [$bits(w_t)+M-1:0] p;
    all_t q;
    two_t two;
    function void go(string name);
      p = '1;
      q = '1;
      two = '1;
      $display("T|%s %0d %0d %0d %h %h %h", name, $bits(p), $bits(q), $bits(two), p, q, two);
    endfunction
  endclass
  box #(12) a;
  box b;
  initial begin
    a = new;
    b = new;
    #M a.go("instance, 12");
    b.go("instance, default");
  end
endmodule

module top;
  localparam int M = 1;
  localparam int N = 1;
  pa::cfg #(12) a;
  pb::cfg #(12) b;
  pa::cfg #() c;
  pb::cfg #() d;
  sub #(5) u0 ();
  sub u1 ();
  initial begin
    a = new;
    b = new;
    c = new;
    d = new;
    a.go("pa, 12");
    b.go("pb, 12");
    c.go("pa, default");
    d.go("pb, default");
    if (M + N == 0) $display("no");
  end
endmodule
