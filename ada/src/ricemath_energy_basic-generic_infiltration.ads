--  Infiltration flows and air change rates. Inputs and results use one
--  consistent unit system; the error rules are those of src/infiltration.rs.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Infiltration with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   type Real_Array is array (Integer range <>) of Real;
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  ela*sqrt(c_stack*|dt| + c_wind*wind^2); flow units follow ela.
   --  Invalid_Input: ela, dt, wind, c_stack, c_wind in order. No_Value:
   --  the result is not finite.
   function Sherman_Grimsrud_Flow
     (Ela, Dt, Wind, C_Stack, C_Wind : Real) return Result;
   --  sqrt(qs^2 + qw^2), qs = c*c_stack*|dt|^n,
   --  qw = c*c_wind*(shelter*wind)^(2n).
   --  Invalid_Input: c, n (0 < n <= 1), dt, wind, c_stack, c_wind, shelter.
   --  No_Value: not finite.
   function Enhanced_Flow
     (C, N, Dt, Wind, C_Stack, C_Wind, Shelter : Real) return Result;
   --  3600*flow/volume; 1/h for flow in m3/s and volume in m3.
   --  Invalid_Input: flow, volume. No_Value: not finite.
   function Air_Changes_Per_Hour (Flow, Volume : Real) return Result;
   --  ln_1p((c0-c1)/(c1-c_out))/dt; 1/time unit of dt. Invalid_Input: c0,
   --  c1, c_out, dt, then c0 and c1 must exceed c_out. No_Value: not finite.
   function Ach_From_Decay (C0, C1, C_Out, Dt : Real) return Result;
   --  Minus the slope of ln(conc-c_out) against time (centred sums).
   --  Invalid_Input: times (2 points), conc (same length), finite times,
   --  conc, c_out, conc > c_out, times not all equal. No_Value: not finite.
   function Ach_From_Decay_Series
     (Times, Conc : Real_Array; C_Out : Real) return Result;
   --  rate/((conc-c_out)*volume). Invalid_Input: rate, conc, c_out, volume,
   --  then conc must exceed c_out. No_Value: not finite.
   function Ach_From_Constant_Injection
     (Rate, Conc, C_Out, Volume : Real) return Result;
end Ricemath_Energy_Basic.Generic_Infiltration;
