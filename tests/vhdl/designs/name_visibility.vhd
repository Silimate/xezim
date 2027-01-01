-- The visibility rules of IEEE 1076-2008 §12.3 and §12.4: which subprogram,
-- enumeration literal or predefined operator a name denotes (§12.5).
library ieee;
use ieee.std_logic_1164.all;

-- Used by the top entity only: its "&" of two NIBBLEs is no candidate in CORE.
package tables is
  subtype nibble is std_ulogic_vector(3 downto 0);
  type nibbles is array (natural range <>) of nibble;
end package;

package names is
  type unit_t is (none, ra, ra_or_zero);
  function pick(l, r : integer) return integer;
  function pick(l : boolean) return integer;
  function maximum(l, r : integer) return integer;
  function ra_or_zero(a, b : integer) return integer;
  function ra return integer;
end package;
package body names is
  function pick(l, r : integer) return integer is begin return 1; end;
  function pick(l : boolean) return integer is begin return 2; end;
  function maximum(l, r : integer) return integer is begin return 3; end;
  function ra_or_zero(a, b : integer) return integer is begin return a + b; end;
  function ra return integer is begin return 4; end;
end package body;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.names.all;
entity core is
  port (v : in std_ulogic_vector(3 downto 0));
end entity;
architecture a of core is
  -- Homographs of two functions of the package, with other parameter names.
  function pick(a, b : integer) return integer is begin return 10 * a + b; end;
  function maximum(a, b : integer) return integer is
  begin
    if a > b then return a; else return b; end if;
  end;
begin
  process
    -- Hides the architecture's.
    function maximum(x, y : integer) return integer is begin return x + y; end;
    variable u : unit_t := ra_or_zero;
  begin
    wait for 1 ns;
    report "homograph " & integer'image(pick(3, 4)) & " other profile " & integer'image(pick(true));
    report "inner homograph " & integer'image(maximum(3, 4));
    case u is
      when ra_or_zero => report "literal " & unit_t'image(u);
      when others => report "wrong literal " & unit_t'image(u);
    end case;
    report "function " & integer'image(ra_or_zero(2, 3)) & " " & integer'image(ra);
    u := ra;
    report "literal " & unit_t'image(u);
    -- The operand of a conversion and a case expression have no type from
    -- their context.
    report "conversion " & integer'image(to_integer(unsigned(v(3 downto 2) & v(1 downto 0))));
    case v(1 downto 0) & "01" is
      when "1001" => report "case expression";
      when others => report "wrong choice";
    end case;
    wait;
  end process;
  process
  begin
    wait for 2 ns;
    report "outer homograph " & integer'image(maximum(3, 4));
    wait;
  end process;
end architecture;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.tables.all;
entity name_visibility is end entity;
architecture a of name_visibility is
  signal v : nibble := "0110";
  signal t : nibbles(0 to 1);
begin
  t <= (v, not v);
  u : entity work.core port map (v => v);
  process
  begin
    wait for 3 ns;
    report "elements " & to_string(t(0)) & " " & to_string(t(1));
    -- Here the "&" of two NIBBLEs is visible, and the array of eight bits is
    -- the only type that is closely related to UNSIGNED.
    report "closely related " & integer'image(to_integer(unsigned(v & v)));
    wait;
  end process;
end architecture;
