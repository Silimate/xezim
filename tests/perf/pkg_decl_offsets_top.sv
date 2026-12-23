// §26.3: the top of pkg_decl_offsets_a.sv and pkg_decl_offsets_b.sv.
module sub(input logic [3:0] x, output logic a, b, c, d, e, u, w);
  import pa::f; import pb::g; import pa::h; import pb::A; import pb::t2; import pa::pv;
  assign a = f(x); assign b = g(x); assign c = h(x); assign d = x inside {A}; assign e = pa::h(x);
  always_comb pb::t3(x, u);
  always_comb pv(x, w);
endmodule
module sub2(input logic [3:0] x, output logic a, b, c, k);
  import pa::*; localparam logic [3:0] A = 4'd5;
  assign a = f(x); assign b = g(x); assign c = h(x); assign k = pa::k(x) ^ pb::k(x);
endmodule
module sub3(input logic [3:0] x, output logic k);
  assign k = pb::k(x) | pa::k(x);
endmodule
module top;
  import pa::f; import pb::g; import pa::h;
  logic [3:0] x; wire a, b, c, d, e, u, w, a2, b2, c2, k2, k3; int n = 0;
  sub s(.*); sub2 t(x, a2, b2, c2, k2); sub3 m(x, k3);
  // Each called often enough to be compiled: `c0` before a checkpoint at
  // 300 ns, whose function table a restored run reads back, `c3` after it.
  function automatic int c0(input logic [3:0] i); return 100 * f(i) + 10 * g(i) + h(i); endfunction
  function automatic int c3(input logic [3:0] i); return 100 * f(i) + 10 * g(i) + h(i); endfunction
  initial begin
    for (int i = 0; i < 300; i++) begin
      n += c0(i[3:0]);
      #1;
    end
    for (int i = 0; i < 6; i++) begin
      x = i;
      #1 $display("T|%0d sub=%b%b%b%b%b%b%b sub2=%b%b%b%b sub3=%b", i, a, b, c, d, e, u, w, a2, b2, c2, k2, k3);
    end
    for (int i = 0; i < 300; i++) begin
      n += c3(i[3:0]);
      #1;
    end
    $display("T|n=%0d", n);
    $finish;
  end
endmodule
