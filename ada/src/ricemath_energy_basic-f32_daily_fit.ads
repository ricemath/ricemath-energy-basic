with Ricemath_Energy_Basic.Generic_Daily;
with Ricemath_Energy_Basic.Generic_Fit;
--  Daily and fit functions for Float.

package Ricemath_Energy_Basic.F32_Daily_Fit
  with SPARK_Mode => Off
is
   --  Instantiated functions use rounded floating-point arithmetic.
   package Daily is new Generic_Daily (Float);
   package Fit is new Generic_Fit (Float);
end Ricemath_Energy_Basic.F32_Daily_Fit;
