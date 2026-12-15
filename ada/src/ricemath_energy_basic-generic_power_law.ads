--  Pressure differences, wind profiles and the power-law flow of a leaky
--  envelope. The error rules are those of src/power_law.rs.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Power_Law with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  rho_out*g*height*((t_in-t_out)/t_in); Pa for kg/m3, m/s2, m, K.
   --  Invalid_Input: rho_out, g, height, t_in, t_out. No_Value: overflow.
   function Stack_Pressure
     (Rho_Out, G, Height, T_In, T_Out : Real) return Result;
   --  0.5*rho*cp*speed^2; Pa for kg/m3 and m/s.
   --  Invalid_Input: rho, cp, speed. No_Value: overflow.
   function Wind_Pressure (Rho, Cp, Speed : Real) return Result;
   --  speed_ref*(z/z_ref)^alpha; units of speed_ref.
   --  Invalid_Input: speed_ref, z_ref, z, alpha. No_Value: overflow.
   function Wind_Speed_Power_Law
     (Speed_Ref, Z_Ref, Z, Alpha : Real) return Result;
   --  speed_ref*ln(z/z0)/ln(z_ref/z0); units of speed_ref.
   --  Invalid_Input: speed_ref, z_ref, z, z0, then z0 below z and z_ref.
   --  No_Value: overflow.
   function Wind_Speed_Log_Law
     (Speed_Ref, Z_Ref, Z, Z0 : Real) return Result;
   --  speed_met*(delta_met/z_met)^alpha_met*(z/delta)^alpha.
   --  Invalid_Input: speed_met, z_met, alpha_met, delta_met, z, alpha,
   --  delta. No_Value: overflow.
   function Wind_Speed_Site
     (Speed_Met, Z_Met, Alpha_Met, Delta_Met, Z, Alpha, Delta_Site : Real)
      return Result;
   --  0.5*rho*cp*speed^2 with the power-law speed at z; Pa for SI.
   --  Invalid_Input: rho, cp, speed_ref, z_ref, z, alpha. No_Value: overflow.
   function Wind_Pressure_At_Height
     (Rho, Cp, Speed_Ref, Z_Ref, Z, Alpha : Real) return Result;
   --  sign(dp)*c*|dp|^n; units of c times pressure^n.
   --  Invalid_Input: c, n (0 < n <= 1), dp. No_Value: overflow.
   function Power_Law_Flow (C, N, Dp : Real) return Result;
   --  c*dp_ref^n*sqrt(rho/(2*dp_ref))/cd; m2 for SI.
   --  Invalid_Input: c, n, dp_ref, rho, cd. No_Value: overflow.
   function Leakage_Area (C, N, Dp_Ref, Rho, Cd : Real) return Result;
   --  (qs^(1/n)+qw^(1/n)+b*(qs*qw)^(1/(2n)))^n; units of the flows.
   --  Invalid_Input: q_stack, q_wind, n, b. No_Value: negative sum, overflow.
   function Superpose_Flows (Q_Stack, Q_Wind, N, B : Real) return Result;
end Ricemath_Energy_Basic.Generic_Power_Law;
