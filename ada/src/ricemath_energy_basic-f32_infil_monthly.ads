with Ricemath_Energy_Basic.Generic_Infiltration;
with Ricemath_Energy_Basic.Generic_Monthly;
--  Infiltration and monthly functions for Float.

package Ricemath_Energy_Basic.F32_Infil_Monthly
  with SPARK_Mode => Off
is
   --  Instantiated functions use rounded floating-point arithmetic.
   package Infiltration is new Generic_Infiltration (Float);
   package Monthly is new Generic_Monthly (Float);
end Ricemath_Energy_Basic.F32_Infil_Monthly;
