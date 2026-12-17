with Ricemath_Energy_Basic.Generic_Rc1;
with Ricemath_Energy_Basic.Generic_Rc2;
--  The rc1 and rc2 functions for Long_Float.

package Ricemath_Energy_Basic.F64_Rc is
   package One is new Generic_Rc1 (Long_Float);
   package Two is new Generic_Rc2 (Long_Float);
end Ricemath_Energy_Basic.F64_Rc;
