--  The ISO 13790 5R1C model (port of src/iso13790.rs).
--  No standard text was read. Coefficients are caller inputs.

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Iso13790 with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  Conductances are W/K and C_M is J/K.
   type Building is record
      H_Ve : Real;
      H_Is : Real;
      H_W  : Real;
      H_Ms : Real;
      H_Em : Real;
      C_M  : Real;
   end record;

   --  Temperatures and heat flows (W), constant over the step.
   type Input is record
      T_Sup       : Real;
      T_Ext       : Real;
      Phi_Air     : Real;
      Phi_Surface : Real;
      Phi_Mass    : Real;
   end record;

   --  Temperatures that one step gives.
   type State is record
      Mass_End  : Real;
      Mass_Mean : Real;
      Surface   : Real;
      Air       : Real;
   end record;

   type State_Result is record
      Value : State := (others => 0.0);
      Error : Ricemath_Energy_Basic.Error;
   end record;

   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   type Triple is array (1 .. 3) of Real;

   type Triple_Result is record
      Values : Triple := [others => 0.0];
      Error  : Ricemath_Energy_Basic.Error;
   end record;

   --  Crank-Nicolson step. Mass is the start mass temperature, Dt >= 0 s.
   --  Errors: Invalid_Input names the first bad field; No_Value on overflow.
   function Step_Cn
     (B : Building; Dt, Mass : Real; Item : Input) return State_Result;

   --  Exact solution of the mass-node equation. Inputs as Step_Cn.
   function Step_Exact
     (B : Building; Dt, Mass : Real; Item : Input) return State_Result;

   --  Extra air-node heat (W) that gives Set_Air in one Crank-Nicolson step.
   function Demand_Cn
     (B : Building; Dt, Mass : Real; Item : Input; Set_Air : Real)
      return Result;

   --  Split of gains (W) into air, surface and mass. Values (1) is air.
   function Gain_Split
     (Phi_Int, Phi_Sol, Air_Fraction, A_M, A_T, H_W, H_Surface : Real)
      return Triple_Result;

   --  Measured call: one measured number for each input in plain-call order
   --  and an optional row-major correlation matrix. One result for each of
   --  the three outputs (air, surface, mass), each with its full gradient.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   type Measured_Triple is array (1 .. 3) of U.Measured_Result (7);

   function Gain_Split
     (Phi_Int, Phi_Sol, Air_Fraction, A_M, A_T, H_W, H_Surface : U.Measured;
      Corr                                                     :
        U.Real_Array := U.No_Corr) return Measured_Triple;

end Ricemath_Energy_Basic.Generic_Iso13790;
