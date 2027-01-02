class key_o; endclass
class res #(type T = int); T v; endclass
class pool #(type KEY = int, T = key_o);
  T p[KEY];
  function bit exists(KEY key); return p.exists(key); endfunction
  function void add(KEY key, T item); KEY k; k = key; p[k] = item; endfunction
  function T get(KEY key); return p[key]; endfunction
endclass
class cfg #(type T = int);
  static local pool #(string, res #(T)) m[key_o];
  typedef pool #(string, T) alias_t;
  static pool #(string, T) one, q[$], a[2];
  static alias_t two;
  pool #(string, T) mine;
  static function void set(key_o c, string nm, T v);
    res #(T) r;
    if (!m.exists(c)) m[c] = new;
    if (!m[c].exists(nm)) begin r = new; m[c].add(nm, r); end
    else r = m[c].get(nm);
    r.v = v;
  endfunction
  static function T get(key_o c, string nm); return m[c].get(nm).v; endfunction
  static function void build(); one = new; q.push_back(null); q[0] = new; a[1] = new; two = new; endfunction
  function pool #(string, T) make(); make = new; endfunction
  static function pool #(string, T) smake(); smake = new; endfunction
  function void fill(); build(); mine = new; mine.add("a_name", 1); mine.add("b_name", 2); endfunction
endclass
class plain;
  static pool #(string, int) one;
  static function void build(); one = new; endfunction
endclass

module top;
  key_o c = new;
  cfg #(shortint) o = new;
  pool #(string, shortint) made;
  `define TWO(name, x) x.add("a_name", 3); x.add("b_name", 4); \
    $display("T|%s %0d %0d %0d", name, x.get("a_name"), x.get("b_name"), x.exists("name"));
  initial begin
    cfg #(int)::set(c, "a_name", 5); cfg #(int)::set(c, "b_name", 9);
    cfg #(byte)::set(c, "a_name", 6); cfg #(byte)::set(c, "b_name", 7);
    $display("T|int %0d %0d", cfg #(int)::get(c, "a_name"), cfg #(int)::get(c, "b_name"));
    $display("T|byte %0d %0d", cfg #(byte)::get(c, "a_name"), cfg #(byte)::get(c, "b_name"));
    o.fill(); plain::build();
    $display("T|mine %0d %0d", o.mine.get("a_name"), o.mine.get("b_name"));
    `TWO("one", cfg #(shortint)::one) `TWO("queue", cfg #(shortint)::q[0]) `TWO("array", cfg #(shortint)::a[1])
    `TWO("alias", cfg #(shortint)::two) `TWO("plain", plain::one)
    made = o.make(); `TWO("make", made) made = cfg #(shortint)::smake(); `TWO("smake", made)
    $finish;
  end
endmodule
