--  The shared structs of the crate, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Kinds
  with SPARK_Mode => Off  --  Float arithmetic follows in later parts.
is

   --  A thermal network of two nodes (air and mass).
   type Two_Node is record
      C_Air      : Real;
      C_Mass     : Real;
      G_Air_Out  : Real;
      G_Air_Mass : Real;
      G_Mass_Out : Real;
   end record;

   --  The result of a power-law fit q = c dp^n.
   type Power_Law_Fit is record
      C         : Real;
      N         : Real;
      R_Squared : Real;
   end record;

end Ricemath_Energy_Basic.Generic_Kinds;
