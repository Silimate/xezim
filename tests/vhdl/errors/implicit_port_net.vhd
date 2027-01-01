library ieee;
use ieee.std_logic_1164.all;
entity implicit_port_net is
  port (Data_In : in std_logic_vector(3 downto 0); Data_Out : out std_logic_vector(3 downto 0));
end entity;
architecture a of implicit_port_net is
begin
  Data_Out <= not Data_In;
end architecture;
