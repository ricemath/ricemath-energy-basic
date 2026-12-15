with Ricemath_Energy_Basic.Generic_Power_Law;
--  Power-law functions for Float.

package Ricemath_Energy_Basic.F32_Power_Law
  with SPARK_Mode => Off
is
   --  Instantiated functions use rounded floating-point arithmetic.
   package Power_Law is new Generic_Power_Law (Float);
end Ricemath_Energy_Basic.F32_Power_Law;
