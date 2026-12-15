with Ricemath_Energy_Basic.Generic_Daily;
with Ricemath_Energy_Basic.Generic_Fit;
--  Daily and fit functions for Long_Float.

package Ricemath_Energy_Basic.F64_Daily_Fit
  with SPARK_Mode => Off
is
   --  Instantiated functions use rounded floating-point arithmetic.
   package Daily is new Generic_Daily (Long_Float);
   package Fit is new Generic_Fit (Long_Float);
end Ricemath_Energy_Basic.F64_Daily_Fit;
