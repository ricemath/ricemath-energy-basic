--  Tests of the balance functions: fixture replay and ports of tests/balance.rs.
package Balance_Tests with SPARK_Mode => Off is  --  Test code uses floats.
   --  Given the fixture rows, every row passes in f64 and f32.
   procedure Replay;
   --  Given inverse inputs, the round trip and the zero identities hold.
   procedure Properties;
   --  Given Float inputs, results agree with Long_Float within the bound.
   procedure Float_Agrees_With_Long_Float;
   --  Given invalid inputs, the first invalid name is reported; overflow is No_Value.
   procedure Invalid_Inputs;
end Balance_Tests;
