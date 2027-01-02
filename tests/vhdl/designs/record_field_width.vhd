library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity record_field_width is end entity;
architecture sim of record_field_width is
  type rec_t is record
    wide  : unsigned(51 downto 0);
    shift : signed(12 downto 0);
  end record;
  constant UNIT_BIT : natural := 56;
  signal r, rin : rec_t;
  signal go : std_ulogic := '1';
begin
  process(all)
    variable v : rec_t;
    variable n : std_ulogic_vector(6 downto 0);
  begin
    v := r;
    if go = '1' then
      n := "0101011";
      v.wide := r.wide + x"8888888888888";
      v.shift := resize(signed('0' & n) - (63 - UNIT_BIT), 13);
      report to_hstring(v.wide) & " " & to_string(v.shift);
    end if;
    rin <= v;
  end process;
  process begin
    r.wide <= x"123456789abcd";
    wait for 1 ns;
    wait;
  end process;
end architecture;
