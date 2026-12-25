// §6.20.3, §8.25, §10.7: `unknown()` has no value, so that `W` has its default
// in the object: in an element as in a scalar.
class sized #(int N = 1);
  typedef logic [N-1:0] t;
endclass

class outer #(int W = 4);
  class inner;
    typedef logic [W-1:0] w_t;
    typedef struct packed {logic [W-1:0] a; logic b;} pair_t;
    logic [W-1:0] pv [2], ps;
    sized #(W)::t pc [2], pcs, pd [], pm [int];
    static logic [W-1:0] sv [2], ss;
    static sized #(W)::t sc [2];

    function void locals();
      logic [W-1:0] v [2], s;
      w_t t [2], ts;
      sized #(W)::t c [2], cs;
      pair_t r [2], rs;
      v[0] = 12'habc;
      s = v[0];
      t[0] = 12'habc;
      ts = t[0];
      c[0] = 12'habc;
      cs = c[0];
      r[0] = 12'habc;
      rs = r[0];
      $display("T|local %h %h %h %h %h %h %h %h", v[0], s, t[0], ts, c[0], cs, r[0], rs);
    endfunction

    function void members();
      pv[0] = 12'habc;
      ps = 12'habc;
      pc[0] = 12'habc;
      pcs = 12'habc;
      sv[0] = 12'habc;
      ss = 12'habc;
      sc[0] = 12'habc;
      $display("T|member %h %h %h %h %h %h %h", pv[0], ps, pc[0], pcs, sv[0], ss, sc[0]);
    endfunction

    function void bits();
      pc[1] = '0;
      pc[1][2] = 1'b1;
      pcs = '0;
      pcs[2] = 1'b1;
      pd = new [1];
      pd[0] = '0;
      pd[0][2] = 1'b1;
      pm[7] = '0;
      pm[7][2] = 1'b1;
      $display("T|bits %h %h %h %h", pc[1], pcs, pd[0], pm[7]);
    endfunction
  endclass
endclass

module top;
  function automatic integer unknown();
    return 'x;
  endfunction
  outer #(unknown())::inner k;
  initial begin
    k = new;
    k.locals();
    k.members();
    k.bits();
  end
endmodule
