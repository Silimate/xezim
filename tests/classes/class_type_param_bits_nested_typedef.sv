// The arguments of a class around the type of a typedef are read where the typedef is.
class outer #(int W = 6, type T = byte);
  class inner #(int N = 1);
    static int made = W;
    T x;
    function int w(); return W * 100 + $bits(x) * 10 + N; endfunction
    static function int s(); return W; endfunction
  endclass
endclass
module child #(parameter int W = 12);
  localparam int N = W + 1;
  typedef outer #(W + 2)::inner #(N) named_t;
  typedef outer #(.T(logic [W-1:0]))::inner by_type_t;
  named_t a, c; named_t b = new; named_t q [$]; named_t r [2]; by_type_t t;
  function automatic int local_width(); named_t l; l = new; return l.w(); endfunction
  initial begin
    a = new; c = new(); q.push_back(null); q[0] = new; r[1] = new; t = new;
    #W $display("T|child %0d %0d %0d %0d %0d %0d %0d", a.w(), b.w(), c.w(), q[0].w(), r[1].w(), local_width(), t.w());
  end
endmodule
module top;
  localparam int W = 20, N = 9;
  typedef outer #(W)::inner #(N) named_t;
  named_t a, c; named_t b = new; named_t q [$]; named_t r [2];
  function automatic int local_width(); named_t l; l = new; return l.w(); endfunction
  child #(3) c3 ();
  child #(5) c5 ();
  if (1) begin : g
    localparam int W = 30;
    typedef outer #(W + 1)::inner #(N) named_t;
    named_t a, c; named_t b = new; named_t q [$]; named_t r [2];
    initial begin
      a = new; c = new(); q.push_back(null); q[0] = new; r[1] = new;
      #1 $display("T|block %0d %0d %0d %0d %0d", a.w(), b.w(), c.w(), q[0].w(), r[1].w());
    end
  end
  initial begin
    a = new; c = new(); q.push_back(null); q[0] = new; r[1] = new;
    #2 $display("T|top %0d %0d %0d %0d %0d %0d", a.w(), b.w(), c.w(), q[0].w(), r[1].w(), local_width());
  end
endmodule
