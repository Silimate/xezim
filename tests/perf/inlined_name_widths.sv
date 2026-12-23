// §6.21, §13.4: the names an inlined function declares (a formal, a local,
// its result, a loop variable, a structure formal and its member) keep their
// declared widths where the calling module has wider signals of those names.
package p;
  typedef struct packed { logic [3:0] k; logic [3:0] m; } t;
  function automatic logic fa(input logic [7:0] w); return ~w inside {4'h3}; endfunction
  function automatic logic fb(input logic [7:0] v); logic [7:0] w; w = v; return ~w == 4'h3; endfunction
  function automatic logic [7:0] fc(input logic [7:0] v);
    fc = v; fc = {7'd0, ~fc inside {4'h3}};
  endfunction
  function automatic logic fd(input t w); return ~w inside {8'h03} && ~w.m == 4'h3; endfunction
  function automatic logic fe(input logic [7:0] v);
    logic r; r = 0;
    for (int i = 0; i < 2; i++) r |= (~i == 32'hffff_fffe) && v[0];
    return r;
  endfunction
  function automatic logic ff(input logic [7:0] v); byte w; w = v; return -w inside {8'h04}; endfunction
endpackage

module sub(input logic [7:0] v, output logic [3:0] r);
  logic [13:0] w, i;
  function automatic logic ma(input logic [7:0] w); return ~w inside {4'h3}; endfunction
  function automatic logic mb(input logic [7:0] v); logic [7:0] w; w = v; return ~w == 4'h3; endfunction
  function automatic logic mc(input logic [7:0] v);
    logic r; r = 0;
    for (int i = 0; i < 2; i++) r |= (~i == 32'hffff_fffe) && v[0];
    return r;
  endfunction
  assign r = {mc(v), mb(v), ma(v), p::fa(v)};
endmodule

module top;
  import p::*;
  logic [13:0] w, i, fc;
  logic clk = 0;
  logic [7:0] v;
  wire [5:0] a;
  logic [5:0] c, q;
  wire [3:0] s;
  sub u(v, s);
  assign a = {ff(v), fe(v), fd(v), p::fc(v) == 8'd1, fb(v), fa(v)};
  always_comb c = {ff(v), fe(v), fd(v), p::fc(v) == 8'd1, fb(v), fa(v)};
  always @(posedge clk) q <= {ff(v), fe(v), fd(v), p::fc(v) == 8'd1, fb(v), fa(v)};
  initial begin
    w = '1; i = '1; fc = '1;
    for (int n = 0; n < 6; n++) begin
      v = n == 0 ? 8'hfc : n == 1 ? 8'hfd : n == 2 ? 8'hf0 : n == 3 ? 8'h0c : n == 4 ? 8'h01 : 8'hfb;
      #1 clk = 1; #1 clk = 0;
      $display("T|v=%h assign=%b comb=%b clocked=%b sub=%b", v, a, c, q, s);
    end
    $finish;
  end
endmodule
