// §8.13, §8.25: a class gives its base a vector type sized by its own
// parameter, so the base has another width in each specialization of the class.
package sizes;
    localparam int EXTRA = 3;
endpackage
import sizes::EXTRA;

class store #(int W = 8, type T = logic [3:0]);
    static int made;
    static T last;
    T value;
    T items[$];
    logic [$bits(T)-1:0] mirror;

    function new();
        made++;
    endfunction

    function T sum(T a, T b);
        return a + b;
    endfunction

    function string show();
        T copy;
        value = 16'h1ff;
        value = value + 1;
        items.push_back(16'h7ff);
        mirror = 16'hffff;
        copy = 16'h3ff;
        return $sformatf("%0d %0d %h %h %h %h %h", W, $bits(T), value, items[0],
            mirror, copy, sum(16'h1ff, 1));
    endfunction
endclass

class named #(int M = 7) extends store #(.T(logic [M-1:0]));
endclass
class placed #(int M = 7) extends store #(8, logic [M-1:0]);
endclass
class both #(int M = 7) extends store #(.W(M), .T(logic [M-1:0]));
endclass
class above #(int M = 7) extends named #(M + 1);
endclass
// §26.3: a constant of a package next to the parameter.
class padded #(int M = 7) extends store #(.T(logic [M+EXTRA-1:0]));
endclass
// A class without parameters below one that has them.
class fixed extends named #(6);
    localparam int KIND = 1;
endclass
// §6.20.2: `M` of `narrow #(8)` is -8, and 16 - M is 24.
class narrow #(bit signed [3:0] M = 5) extends store #(.T(logic [16-M-1:0]));
endclass

// An object that is made in a class with parameters of its own.
class owner #(int M = 5, type U = byte);
    named #(M + 4) part = new;
endclass

module top;
    named n7;
    named #(9) n9;
    placed p7;
    placed #(9) p9;
    both b7;
    both #(9) b9;
    above a7;
    above #(9) a9;
    padded e7;
    padded #(9) e9;
    fixed f;
    owner o;
    narrow #(8) w;

    initial begin
        int M = 2;
        n7 = new;
        n9 = new;
        p7 = new;
        p9 = new;
        b7 = new;
        b9 = new;
        a7 = new;
        a9 = new;
        e7 = new;
        e9 = new;
        f = new;
        o = new;
        w = new;
        repeat (2) begin
            $display("T|n %s, %s", n7.show(), n9.show());
            $display("T|p %s, %s", p7.show(), p9.show());
            $display("T|b %s, %s", b7.show(), b9.show());
            $display("T|a %s, %s", a7.show(), a9.show());
            $display("T|e %s, %s", e7.show(), e9.show());
            $display("T|f %s", f.show());
            $display("T|o %s", o.part.show());
        end

        // The bases of the same width are one specialization.
        $display("T|made %0d %0d, %0d %0d, %0d %0d", n7.made, p7.made, n9.made, p9.made, b7.made,
            b9.made);
        $display("T|made %0d %0d, %0d", named#(7)::made, placed#(7)::made, named#(9)::made);
        $display("T|made %0d %0d %0d %0d", a7.made, a9.made, e9.made, f.made);
        n7.last = 16'h1ff;
        n9.last = 16'h3ff;
        $display("T|last %h %h", p7.last, p9.last);

        w.value = 16'hffff;
        w.items.push_back(16'hffff);
        w.last = 16'hffff;
        $display("T|w %h %h %h", 24'(w.value), 24'(w.items[0]), 24'(w.last));
        $finish;
    end
endmodule
