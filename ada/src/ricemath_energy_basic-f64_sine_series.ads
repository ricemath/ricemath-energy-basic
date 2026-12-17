with Ricemath_Energy_Basic.Generic_Series;
with Ricemath_Energy_Basic.Generic_Sine;
--  The sine and series functions for Long_Float.

package Ricemath_Energy_Basic.F64_Sine_Series is
   package Sine is new Generic_Sine (Long_Float);
   package Series is new Generic_Series (Long_Float);
end Ricemath_Energy_Basic.F64_Sine_Series;
