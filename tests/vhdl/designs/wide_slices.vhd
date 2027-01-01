-- §8.5, §9.5: assignments to wide slices of static vectors in functions. Each
-- result is compared with the same assignment written element by element.
library ieee;
use ieee.std_logic_1164.all;

entity wide_slices is
end entity;

architecture test of wide_slices is
  subtype word is std_ulogic_vector(99 downto 0);
  subtype upward is std_ulogic_vector(0 to 99);

  function slices(v : word) return word is
    variable r : word := (others => '0');
  begin
    r(92 downto 1) := v(91 downto 0);
    r(99 downto 93) := v(6 downto 0);
    return r;
  end function;

  function elements(v : word) return word is
    variable r : word := (others => '0');
  begin
    for i in 0 to 91 loop
      r(i + 1) := v(i);
    end loop;
    for i in 0 to 6 loop
      r(i + 93) := v(i);
    end loop;
    return r;
  end function;

  function upward_slice(v : word) return upward is
    variable r : upward := (others => 'L');
  begin
    r(3 to 90) := v(95 downto 8);
    return r;
  end function;

  function upward_elements(v : word) return upward is
    variable r : upward := (others => 'L');
  begin
    for i in 0 to 87 loop
      r(i + 3) := v(95 - i);
    end loop;
    return r;
  end function;
begin
  process
    variable v : word;
    variable errors : natural := 0;
  begin
    for k in 0 to 17 loop
      for i in word'range loop
        v(i) := std_ulogic'val((i * i + i * k + k) mod 9);
      end loop;
      if slices(v) /= elements(v) then
        errors := errors + 1;
      end if;
      if upward_slice(v) /= upward_elements(v) then
        errors := errors + 1;
      end if;
      wait for 1 ns;
    end loop;
    report integer'image(errors) & " " & to_string(slices(v)) & " " & to_string(upward_slice(v));
    wait;
  end process;
end architecture;
