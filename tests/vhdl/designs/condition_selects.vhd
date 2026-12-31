-- Conditions that read a bit or a slice of an array element, of a record
-- member's element or of a function's result (IEEE 1076 §10.2, §10.3, §10.8,
-- §10.9, §10.10), each evaluated when it is reached and not before (§9.2.2).
library ieee;
use ieee.std_logic_1164.all;

entity condition_selects is
end entity;

architecture test of condition_selects is
  type mem_t is array (0 to 3) of std_ulogic_vector(1 downto 0);
  type rec_t is record
    valid : std_ulogic;
    f     : mem_t;
  end record;
  signal m : mem_t := (0 => "10", 1 => "01", 2 => "10", 3 => "00");
  signal n : mem_t := (others => "00");
  signal r : rec_t := ('1', (0 => "01", 1 => "10", 2 => "11", 3 => "00"));
  signal w, x : std_ulogic;

  function same (v : mem_t) return mem_t is
  begin
    return v;
  end function;
begin
  w <= '1' when m(0)(1) = '1' else '0';
  with r.f(2)(1 downto 0) select x <= '1' when "11", '0' when others;

  process
    variable i : integer;
    variable v : mem_t;

    variable reads : integer := 0;

    impure function counted(k : integer) return integer is
    begin
      reads := reads + 1;
      return k;
    end function;

    impure function first(k : integer) return integer is
    begin
      if k < 4 and m(k)(1) = '1' then
        return 1;
      elsif k < 4 and m(k)(0) = '1' then
        return 2;
      elsif k >= 4 then
        return 3;
      end if;
      return 0;
    end function;
  begin
    wait for 1 ns;
    report "when " & std_ulogic'image(w) & " select " & std_ulogic'image(x);

    if m(0)(1) = '1' then report "element bit"; else report "element bit missed"; end if;
    if m(1)(1 downto 0) = "01" then report "element slice"; else report "element slice missed"; end if;
    if r.f(1)(1) = '1' then report "member element"; else report "member element missed"; end if;
    if same(m)(2)(1) = '1' then report "function result"; else report "function result missed"; end if;
    if m(3)(1) = '1' then report "first arm"; elsif m(1)(0) = '1' then report "second arm"; else report "no arm"; end if;

    case m(1)(0) is
      when '1'    => report "case bit";
      when others => report "case bit missed";
    end case;
    case r.f(0)(1 downto 0) is
      when "01"   => report "case slice";
      when others => report "case slice missed";
    end case;

    -- An index outside the array is an error only if it is evaluated.
    for k in 0 to 5 loop
      report "first " & integer'image(k) & " " & integer'image(first(k));
    end loop;
    i := 7;
    if i > 3 or m(i)(1) = '1' then report "or"; end if;
    if i > 3 nor m(i)(1) = '1' then report "nor"; end if;
    if i < 4 nand m(i)(1) = '1' then report "nand"; end if;
    if i > 3 then report "if"; elsif m(i)(1) = '1' then report "elsif"; end if;
    assert i > 3 report "not evaluated " & std_ulogic'image(m(i)(1)) severity note;
    i := 2;
    assert i > 3 report "message " & std_ulogic'image(m(i)(1)) severity note;

    -- Every turn reads the element again.
    i := 0;
    while i < 4 and m(i)(0) = '0' loop
      i := i + 1;
    end loop;
    report "while signal " & integer'image(i);
    i := 0;
    v := (0 => "11", 1 => "01", 2 => "10", 3 => "11");
    while v(i)(0) = '1' loop
      v(i) := "00";
      i := i + 1;
    end loop;
    report "while variable " & integer'image(i);
    for k in 0 to 3 loop
      next when m(k)(1) = '1';
      report "turn " & integer'image(k);
      exit when m(k)(0) = '1';
    end loop;

    n(2)(0) <= '1' after 2 ns, '0' after 3 ns;
    n(2)(1) <= '1' after 5 ns;
    wait until n(2)(1) = '1' for 20 ns;
    report "until " & time'image(now);
    wait until n(2)(1) = '0' for 3 ns;
    report "timeout " & time'image(now);
    -- A timeout ends the wait without evaluating the condition.
    wait until n(counted(1))(0) = '1' for 1 ns;
    report "timeout reads " & integer'image(reads);
    n(1)(0) <= '1' after 1 ns;
    wait until n(counted(1))(0) = '1' for 5 ns;
    report "event reads " & integer'image(reads) & " " & time'image(now);
    wait;
  end process;
end architecture;
