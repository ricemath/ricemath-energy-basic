--  Tests of the rc1 and rc2 functions: fixture replay and ports of the Rust tests.
package Rc_Tests with SPARK_Mode => Off is  --  Test code uses floats.
   --  Given the fixture rows, every row passes in f64 and f32.
   procedure Replay;
   --  Given the limits and error cases of the Rust tests, the same results hold.
   procedure Properties;
end Rc_Tests;
