-- The VHDL side of mixed_name_scopes.sv.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity name_scopes is
  port (Data_In : in std_logic_vector(7 downto 0);
        Data_Out : out std_logic_vector(7 downto 0));
end entity;

architecture a of name_scopes is
  signal Count : std_logic_vector(7 downto 0);
begin
  Count <= std_logic_vector(unsigned(Data_In) + 1);
  Data_Out <= not Data_In;
end architecture;
