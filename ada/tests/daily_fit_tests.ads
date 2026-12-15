package Daily_Fit_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   --  Given the module fixtures, when Ada replays both types, then all rows pass.
   procedure Replay;
   --  Given valid and edge inputs, when evaluated, then the Rust properties hold.
   procedure Properties;
end Daily_Fit_Tests;
