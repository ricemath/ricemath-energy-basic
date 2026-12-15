package Infil_Monthly_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   --  Given the module fixtures, when Ada replays both types, then all rows pass.
   procedure Replay;
   --  Given valid and edge inputs, when evaluated, then the Rust tests hold.
   procedure Properties;
end Infil_Monthly_Tests;
