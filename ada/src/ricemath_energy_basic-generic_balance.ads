--  Balance-point temperature and degree-day energy (port of src/balance.rs).

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Balance with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  A value, or an error. Value is zero when Error.Kind is not Ok.
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   --  Formula: t_set - gains / ua. Units: t_set and the result in one
   --  temperature unit, gains in W, ua in W/K.
   --  Errors: Invalid_Input "t_set" or "gains" (not finite), "ua" (not
   --  finite and greater than 0), in argument order; No_Value when the
   --  result is not finite.
   function Balance_Point (T_Set, Gains, Ua : Real) return Result;

   --  Formula: 24 * ua * degree_days / efficiency. Units: ua in W/K,
   --  degree_days in kelvin days, the result in Wh.
   --  Errors: Invalid_Input "ua" or "degree_days" (not finite and at least
   --  0), "efficiency" (not finite and greater than 0), in argument order;
   --  No_Value when the result is not finite.
   function Degree_Day_Energy
     (Ua, Degree_Days, Efficiency : Real) return Result;

   --  Formula: energy * efficiency / (24 * degree_days). Units: energy in
   --  Wh, degree_days in kelvin days, the result in W/K.
   --  Errors: Invalid_Input "energy" (not finite and at least 0),
   --  "degree_days" or "efficiency" (not finite and greater than 0), in
   --  argument order; No_Value when the result is not finite.
   function Ua_From_Energy
     (Energy, Degree_Days, Efficiency : Real) return Result;

   --  Measured calls: the same names, one measured number for each input in
   --  plain-call order, and an optional row-major correlation matrix. The
   --  value is the bit-for-bit plain result. The plain calls do not change.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   function Balance_Point
     (T_Set, Gains, Ua : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

   function Degree_Day_Energy
     (Ua, Degree_Days, Efficiency : U.Measured;
      Corr                        : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

   function Ua_From_Energy
     (Energy, Degree_Days, Efficiency : U.Measured;
      Corr                            : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

end Ricemath_Energy_Basic.Generic_Balance;
