// Rows of static collections of a class with parameters: each specialization has its own.
class item #(type T = byte, int N = 1);
  int id;
  function new(int i = 0); id = i; endfunction
  function int cut(int v); T x; x = v; return int'(x); endfunction
endclass
class R #(int W = 8);
  static item #(logic [W-1:0], W) objects [][];
  static int numbers [][];
  static item queues [$][$];
  static int pushed [$][$];
  static function void of_class();
    item #(logic [W-1:0], W) h = new(5);
    objects = new[2]; objects[1] = new[5]; objects[1][4] = h; objects[1][3] = new(9);
    $display("T|static %0d: %0d %0d %0d, %0d %0d", W, objects.size(), objects[1].size(),
             objects[1][4] == h, objects[1][3].id, objects[1][3].cut(300));
    numbers = new[2]; numbers[1] = new[5]; numbers[1][4] = W;
    $display("T|static %0d: %0d %0d", W, numbers[1].size(), numbers[1][4]);
  endfunction
  function void of_object();
    item #(logic [W-1:0], W) h = new(6); item i = new(7);
    objects = new[2]; objects[1] = new[5]; objects[1][4] = h; objects[1][3] = new(W + 1);
    this.objects[1][2] = new(W + 2);
    $display("T|object %0d: %0d %0d %0d, %0d %0d, %0d", W, objects.size(), objects[1].size(),
             objects[1][4] == h, objects[1][3].id, objects[1][3].cut(300), objects[1][2].id);
    $display("T|object %0d: %0d %0d", W, R #(W)::objects[1][3].id, this.objects[1][3].id);
    numbers = new[2]; numbers[1] = new[5]; numbers[1][4] = W + 3;
    $display("T|object %0d: %0d %0d", W, numbers[1].size(), numbers[1][4]);
    queues.push_back('{i}); queues[0].push_back(i); queues[0][0] = new(W);
    $display("T|object %0d: %0d %0d %0d", W, queues[0].size(), queues[0][0].id, queues[0][1].id);
    pushed.push_back('{1}); pushed[0].push_back(3); pushed[0][0] = W;
    $display("T|object %0d: %0d %0d %0d", W, pushed[0].size(), pushed[0][0], pushed[0][1]);
  endfunction
  function int number(); return numbers[1][4]; endfunction
endclass
module top;
  R d = new; R #(5) r = new;
  initial begin
    d.of_object(); r.of_object();
    $display("T|apart %0d %0d", d.number(), r.number());
    R #()::of_class(); R #(5)::of_class();
    $display("T|apart %0d %0d", d.number(), r.number());
  end
endmodule
