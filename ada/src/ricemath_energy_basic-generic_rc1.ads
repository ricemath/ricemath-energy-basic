--  The one-node thermal model 1R1C (port of the scalar functions of
--  src/rc1.rs). The slice functions rc1_simulate and rc1_heat_for_setpoints
--  are left for a continuation row.

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Rc1 with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  A value, or an error. Value is zero when Error.Kind is not Ok.
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   --  Formula: r * c. Units: r in K/W, c in J/K, the result in s.
   --  Errors: Invalid_Input "r" or "c" (not finite and greater than 0);
   --  No_Value when the product is not finite.
   function Time_Constant (R, C : Real) return Result;

   --  Formula: t_out + r * q. Units: r in K/W, t_out in degrees Celsius,
   --  q in W, the result in degrees Celsius.
   --  Errors: Invalid_Input "r" (not finite and greater than 0), "t_out" or
   --  "q" (not finite), in argument order; No_Value when not finite.
   function Steady (R, T_Out, Q : Real) return Result;

   --  Formula: t0 + (t_ss - t0) * (-exp_m1 (-dt / (r c))) with
   --  t_ss = t_out + r q. Units: dt in s, others as in Steady.
   --  Errors: Invalid_Input "r", "c" (not finite and greater than 0), "dt"
   --  (not finite and at least 0), "t0", "t_out", "q" (not finite), in
   --  argument order; No_Value when the result is not finite.
   function Step (R, C, Dt, T0, T_Out, Q : Real) return Result;

   --  Formula: q = (t_ss - t_out) / r with
   --  t_ss = t0 + (t_set - t0) / (-exp_m1 (-dt / (r c))). Units: q in W.
   --  Errors: as Step, but "dt" must be greater than 0 and "t_set" replaces
   --  "q"; No_Value when the result is not finite.
   function Heat_For_Setpoint
     (R, C, Dt, T0, T_Out, T_Set : Real) return Result;

   --  Measured calls: the same names, one measured number for each input in
   --  plain-call order, and an optional row-major correlation matrix. The
   --  value is the bit-for-bit plain result.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   function Time_Constant
     (R, C : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

   function Steady
     (R, T_Out, Q : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

   function Step
     (R, C, Dt, T0, T_Out, Q : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

   function Heat_For_Setpoint
     (R, C, Dt, T0, T_Out, T_Set : U.Measured;
      Corr                       : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

end Ricemath_Energy_Basic.Generic_Rc1;
