--  Tests of the sine and series functions: fixture replay and ports of the Rust tests.
package Sine_Series_Tests with SPARK_Mode => Off is  --  Test code uses floats.
   --  Given the fixture rows, every row passes in f64 and f32.
   procedure Replay;
   --  Given the properties and error cases of the Rust tests, the same results hold.
   procedure Properties;
end Sine_Series_Tests;
