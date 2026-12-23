// §26.3: one of two packages, each in its own file, whose declarations sit
// at the same offsets as the other's (see pkg_decl_offsets.rs).
package pb;
  parameter logic [3:0] A = 4'd2;
  int n = 0;
  function automatic logic g(input logic [3:0] x); return x inside {4'd2}; endfunction
  function automatic logic e(input logic [3:0] x); return g(x); endfunction
  function automatic logic h(input logic [3:0] x); return x inside {A}; endfunction
  task automatic t2(input logic [3:0] x, output logic y); y = x == 4'd2; endtask
  task automatic t3(input logic [3:0] x, output logic y); t2(x, y); endtask
  function automatic logic k(input logic [3:0] x); n = 1; return x[0]; endfunction
  function automatic void pv(input logic [3:0] x, output logic y); y = g(x); endfunction
endpackage
