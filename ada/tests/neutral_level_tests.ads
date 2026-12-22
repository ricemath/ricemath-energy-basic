package Neutral_Level_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   --  Given both TSV files, when both functions run, then Rust bounds hold.
   procedure Replay;
   --  Given edge inputs and page examples, when called, then results match.
   procedure Properties;
end Neutral_Level_Tests;
