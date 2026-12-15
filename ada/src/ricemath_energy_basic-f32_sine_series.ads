with Ricemath_Energy_Basic.Generic_Series;
with Ricemath_Energy_Basic.Generic_Sine;
--  The sine and series functions for Float.

package Ricemath_Energy_Basic.F32_Sine_Series is
   package Sine is new Generic_Sine (Float);
   package Series is new Generic_Series (Float);
end Ricemath_Energy_Basic.F32_Sine_Series;
