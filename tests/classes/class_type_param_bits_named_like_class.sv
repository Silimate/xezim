// A variable with the name of its class, in each scope that can declare one.
class item #(type T = logic [2:0]);
  int id;
  function new(int i = 0); id = i; endfunction
  function int cut(T x); return x; endfunction
endclass
class cfg #(int W = 2);
  item #(logic [W-1:0]) one;
  item #(logic [W-1:0]) two [2];
  item #(logic [W-1:0]) list [$];
  static item #(logic [W-1:0]) shared [2];
endclass
class unit_cfg #(int W = 2);
  item #(logic [W-1:0]) two [2];
endclass
unit_cfg #(7) unit_cfg;
class env;
  cfg #(7) cfg;
  function new(); cfg = new; endfunction
  function void make(); cfg.one = new(1); cfg.two[1] = new(2); endfunction
  function void make_unit(); unit_cfg.two[1] = new(3); endfunction
endclass
class derived_env extends env;
  function void make(); cfg.one = new(4); cfg.two[1] = new(5); endfunction
endclass
module sub;
  cfg #(9) cfg;
  initial begin
    #1 cfg = new; cfg.two[1] = new(6);
    $display("T|submodule %0d cut %0d", cfg.two[1].id, cfg.two[1].cut(1000));
  end
endmodule
module top;
  env e;
  derived_env d;
  cfg #(7) cfg;
  sub u_sub ();
  task from_task(); cfg.two[0] = new(7); endtask
  initial begin
    e = new; e.make();
    $display("T|property %0d cut %0d", e.cfg.one.id, e.cfg.one.cut(1000));
    $display("T|property %0d cut %0d", e.cfg.two[1].id, e.cfg.two[1].cut(1000));
    d = new; d.make();
    $display("T|inherited %0d cut %0d", d.cfg.one.id, d.cfg.one.cut(1000));
    $display("T|inherited %0d cut %0d", d.cfg.two[1].id, d.cfg.two[1].cut(1000));
    unit_cfg = new; e.make_unit();
    $display("T|unit, class %0d cut %0d", unit_cfg.two[1].id, unit_cfg.two[1].cut(1000));
    unit_cfg.two[1] = new(8);
    $display("T|unit, module %0d cut %0d", unit_cfg.two[1].id, unit_cfg.two[1].cut(1000));
    cfg.shared[0] = new(9);
    $display("T|null handle %0d cut %0d", cfg.shared[0].id, cfg.shared[0].cut(1000));
    cfg = new; from_task();
    $display("T|task %0d cut %0d", cfg.two[0].id, cfg.two[0].cut(1000));
    cfg.two[1] = new(10); cfg.list.push_back(null); cfg.list[0] = new(11);
    $display("T|module %0d cut %0d", cfg.two[1].id, cfg.two[1].cut(1000));
    $display("T|queue %0d cut %0d", cfg.list[0].id, cfg.list[0].cut(1000));
    cfg#(8)::shared[1] = new(12);
    $display("T|class %0d cut %0d", cfg#(8)::shared[1].id, cfg#(8)::shared[1].cut(1000));
    begin
      automatic cfg #(6) cfg = new;
      cfg.two[1] = new(13);
      $display("T|block %0d cut %0d", cfg.two[1].id, cfg.two[1].cut(1000));
    end
  end
endmodule
