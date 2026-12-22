// §6.11.1, §7.4, §7.4.6, §11.8.1: the elements of a compiled function's
// local array keep the sign and the 2-state-ness of the element type. e1 to
// e7 store into a signed array (`byte`, `shortint`, `integer`,
// `logic signed [7:0]`) and read the element back into a wider context: by
// a constant and a run-time index, in foreach, through `return`, `>>>`, a
// comparison and a call. e8 writes and reads an `int` array at an x index:
// the store does nothing and the read gives 0. e9 reads a 2-state packed
// struct array out of range (0); e10 is an unsigned array. Each line holds
// the compiled values (a continuous assignment and a clocked block) and,
// after `|`, the interpreter's (the initial block's call).
module top;
  typedef struct packed { bit [3:0] h; bit [3:0] l; } bs_t;
  function automatic int h(input int x);
    return x;
  endfunction
  function automatic logic [31:0] e1(input logic [7:0] v, input logic [1:0] k);
    byte a [2];
    int c;
    a[1] = v;
    c = a[1];
    return c;
  endfunction
  function automatic logic [31:0] e2(input logic [7:0] v, input logic [1:0] k);
    byte a [4];
    foreach (a[j]) a[j] = v + 8'(j);
    return a[k];
  endfunction
  function automatic logic [31:0] e3(input logic [7:0] v, input logic [1:0] k);
    shortint a [2];
    a[0] = {v, v};
    a[1] = v;
    return {30'b0, a[0] < 0, a[1] < 0};
  endfunction
  function automatic logic [31:0] e4(input logic [7:0] v, input logic [1:0] k);
    byte a [2];
    a[k[0]] = v;
    return 32'(a[k[0]] >>> 2);
  endfunction
  function automatic logic [31:0] e5(input logic [7:0] v, input logic [1:0] k);
    integer a [2];
    a[0] = $signed(v);
    a[1] = a[0] / 2;
    return a[k[1]];
  endfunction
  function automatic logic [31:0] e6(input logic [7:0] v, input logic [1:0] k);
    logic signed [7:0] a [3];
    a[0] = v; a[1] = ~v; a[2] = v ^ 8'h0f;
    return a[k % 3] * 2;
  endfunction
  function automatic logic [31:0] e7(input logic [7:0] v, input logic [1:0] k);
    byte a [2];
    a[1] = v;
    return h(a[1]);
  endfunction
  function automatic logic [31:0] e8(input logic [7:0] v, input logic [1:0] k);
    int c [2];
    c[0] = 7; c[1] = 9;
    c[v[0]] = 5;
    return c[v[0]];
  endfunction
  function automatic logic [31:0] e9(input logic [7:0] v, input logic [1:0] k);
    bs_t a [3];
    a[0] = v; a[1] = ~v; a[2] = 8'h5a;
    return a[k];
  endfunction
  function automatic logic [31:0] e10(input logic [7:0] v, input logic [1:0] k);
    bit [7:0] a [2];
    int c;
    a[1] = v;
    c = a[1];
    return c;
  endfunction
  logic clk = 0;
  logic [7:0] v;
  logic [1:0] k;
  logic [31:0] c [11];
  logic [31:0] q [11];
  assign c[1] = e1(v, k); assign c[2] = e2(v, k); assign c[3] = e3(v, k); assign c[4] = e4(v, k); assign c[5] = e5(v, k);
  assign c[6] = e6(v, k); assign c[7] = e7(v, k); assign c[8] = e8(v, k); assign c[9] = e9(v, k); assign c[10] = e10(v, k);
  always @(posedge clk) begin
    q[1] <= e1(v, k); q[2] <= e2(v, k); q[3] <= e3(v, k); q[4] <= e4(v, k); q[5] <= e5(v, k);
    q[6] <= e6(v, k); q[7] <= e7(v, k); q[8] <= e8(v, k); q[9] <= e9(v, k); q[10] <= e10(v, k);
  end
  initial begin
    for (int n = 0; n < 8; n++) begin
      case (n)
        0: v = 8'h81; 1: v = 8'b1x000001; 2: v = 8'b1z000010; 3: v = 8'h7f;
        4: v = 8'b1000000x; 5: v = 8'hff; 6: v = 8'b0x1z0101; 7: v = 8'hc4;
      endcase
      k = 2'(n + n / 4);
      #1 clk = 1;
      #1 clk = 0;
      #1;
      $display("T|e1 %0d %h %h | %h", n, c[1], q[1], e1(v, k));
      $display("T|e2 %0d %h %h | %h", n, c[2], q[2], e2(v, k));
      $display("T|e3 %0d %h %h | %h", n, c[3], q[3], e3(v, k));
      $display("T|e4 %0d %h %h | %h", n, c[4], q[4], e4(v, k));
      $display("T|e5 %0d %h %h | %h", n, c[5], q[5], e5(v, k));
      $display("T|e6 %0d %h %h | %h", n, c[6], q[6], e6(v, k));
      $display("T|e7 %0d %h %h | %h", n, c[7], q[7], e7(v, k));
      $display("T|e8 %0d %h %h | %h", n, c[8], q[8], e8(v, k));
      $display("T|e9 %0d %h %h | %h", n, c[9], q[9], e9(v, k));
      $display("T|e10 %0d %h %h | %h", n, c[10], q[10], e10(v, k));
    end
    $finish;
  end
endmodule
