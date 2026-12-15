with Ricemath_Energy_Basic.Generic_Power_Law;
--  Power-law functions for Long_Float.

package Ricemath_Energy_Basic.F64_Power_Law
  with SPARK_Mode => Off
is
   --  Instantiated functions use rounded floating-point arithmetic.
   package Power_Law is new Generic_Power_Law (Long_Float);
end Ricemath_Energy_Basic.F64_Power_Law;
