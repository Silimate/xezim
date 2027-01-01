library ieee;
use ieee.std_logic_1164.all;

entity path_case_hub is
  port (Bus_Enable : in std_logic; Bus_Data : in std_logic_vector(3 downto 0); Bus_Toggle : out std_logic; Reg : out std_logic);
end entity;

architecture rtl of path_case_hub is
  type Status_Type is record
    Is_Full : std_logic;
    Level : std_logic_vector(3 downto 0);
  end record;
  signal Dev_Status : Status_Type;
  signal \Mixed\ : std_logic;
  component path_case_sv is
    port (en : in std_logic);
  end component;
begin
  Dev_Status.Is_Full <= Bus_Enable;
  Dev_Status.Level <= not Bus_Data;
  \Mixed\ <= not Bus_Enable;
  Bus_Toggle <= not Bus_Enable;
  Reg <= Bus_Data(0);
  U_SV : path_case_sv port map (en => Bus_Enable);
end architecture;
