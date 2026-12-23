// §26.3: one of two packages, each in its own file, whose declarations sit
// at the same offsets as the other's (see pkg_decl_offsets.rs).
package pa;
  parameter logic [3:0] A = 4'd1;
  int n = 0;
  function automatic logic g(input logic [3:0] x); return x inside {4'd1}; endfunction
  function automatic logic f(input logic [3:0] x); return g(x); endfunction
  function automatic logic h(input logic [3:0] x); return x inside {A}; endfunction
  task automatic t2(input logic [3:0] x, output logic y); y = x == 4'd1; endtask
  task automatic t1(input logic [3:0] x, output logic y); t2(x, y); endtask
  function automatic logic k(input logic [3:0] x); return x[0] ^ 1'b0; endfunction
  function automatic void pv(input logic [3:0] x, output logic y); y = g(x); endfunction
endpackage
