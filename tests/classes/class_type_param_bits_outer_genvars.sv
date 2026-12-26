// §23.9, §27.4: the genvars in the arguments of `outer`, where other modules
// have parameters of those names.
class outer #(int W = 4, type T = logic [W-1:0]);
  class inner;
    T p;
    function void go(string name);
      p = 40'hff_ffff_ffff;
      $display("T|%s %0d %h", name, W, p);
    endfunction
  endclass
endclass

module other;
  parameter int j = 5;
  initial if (j == 0) $display("no");
endmodule

module leaf #(int N = 1);
  for (genvar i = 8; i < 10; i++) begin : l
    typedef outer #(i + N)::inner sum_t;
    outer #(i)::inner plain;
    sum_t sum;
    outer #(.W(i))::inner queue [$];
    outer #(i)::inner row [2];
    initial begin
      plain = new;
      sum = new;
      queue.push_back(plain);
      row[1] = new;
      #(N + i) plain.go("plain");
      sum.go("sum");
      queue[0].go("queue");
      row[1].go("row");
    end
    if (i > 8) begin : g
      localparam int L = i + 5;
      outer #(L + i)::inner k;
      initial begin
        k = new;
        #(N + i + 1) k.go("localparam");
      end
    end
    // This `i` is another constant.
    begin : b
      localparam int i = 9;
      outer #(i)::inner k;
      initial begin
        k = new;
        #(N + 12) k.go("hidden");
      end
    end
  end
endmodule

module top;
  localparam int i = 3;
  function automatic int own(int k);
    return k;
  endfunction
  // The blocks of these have no names.
  for (genvar j = 1; j < 3; j++) begin
    for (genvar k = 1; k < 3; k++) begin
      outer #(j * 4 + k)::inner both;
      outer #(own(j * 4 + k))::inner call;
      outer #(j)::inner first;
      initial begin
        both = new;
        call = new;
        first = new;
        #(60 + j * 4 + k) both.go("both");
        call.go("call");
        first.go("first");
      end
    end
  end
  for (genvar d = 1; d >= -1; d--) begin : down
    outer #(d + 5)::inner k;
    initial begin
      k = new;
      #(80 - d) k.go("down");
    end
  end
  leaf #(20) u0 ();
  leaf #(40) u1 ();
  other o ();
  initial if (i == 0) $display("no");
endmodule
