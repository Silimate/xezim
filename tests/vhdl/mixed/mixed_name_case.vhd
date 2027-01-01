-- The VHDL side of mixed_name_case.sv: basic identifiers, whose case does
-- not matter, and an extended identifier, whose case does.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity Name_Case is
  generic (Width : positive := 4; OFFSET : natural := 0);
  port (Bus_Live, En : in std_logic;
        \Mixed\ : in std_logic;
        Ready : out std_logic;
        SUM : out std_logic_vector(WIDTH - 1 downto 0));
end entity;

architecture a of name_case is
begin
  READY <= not bus_live and en and \Mixed\;
  sum <= std_logic_vector(to_unsigned(Offset + 1, width));
end architecture;
