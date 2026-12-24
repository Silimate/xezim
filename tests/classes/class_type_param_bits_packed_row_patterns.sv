// §10.9.1, §7.4.1, §8.25: an array of `T [1:0]` or `logic [1:0][W-1:0]` takes a
// pattern, a store and a stream at the width of the object's type.
class rows #(int W = 3, type T = logic [2:0]);
  T [1:0] t [3];
  logic [1:0][W-1:0] v [3];
  function void go();
    t = '{28'habcdef1, 28'h5a5a5a7, 28'h1};
    v = '{28'habcdef1, 28'h5a5a5a7, 28'h1};
    $display("T|%0d %h %h %h, %h %h %h", W, t[0], t[1], {t[0], t[1]}, v[0], v[1], {v[0], v[1]});
    $display("T|%0d %h %h, %0d %0d", W, {>>{t[0]}}, {>>{v[0]}}, $bits(t[0]), $bits(v[0]));
    t[0] = 28'h1234567;
    v[0] = 28'h1234567;
    $display("T|%0d %h %h, %h %h", W, t[0], {>>{t[0]}}, v[0], {>>{v[0]}});
  endfunction
endclass

module top;
  rows #(12, logic [11:0]) a;
  rows #(5, logic [4:0]) b;
  rows c;
  initial begin
    a = new; b = new; c = new;
    a.go(); b.go(); c.go(); a.go();
  end
endmodule
