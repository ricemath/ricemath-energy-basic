--  The two-node thermal model, air and mass (port of the scalar functions
--  of src/rc2.rs). two_node_simulate and the slice functions are left for a
--  continuation row.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Rc2 with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package K is new Generic_Kinds (Real);

   type Pair is array (1 .. 2) of Real;

   --  Two values, or an error. Values are zero when Error.Kind is not Ok.
   type Pair_Result is record
      Values : Pair := [0.0, 0.0];
      Error  : Ricemath_Energy_Basic.Error;
   end record;

   --  Formula: t_out + (A q) / det with det = g_ao g_am + g_ao g_mo +
   --  g_am g_mo. Units: c in J/K, g in W/K, t_out in degrees Celsius, q in
   --  W. Values (1) is air, Values (2) is mass.
   --  Errors: Invalid_Input "c_air", "c_mass" (not finite and greater than
   --  0), "g_air_out", "g_air_mass", "g_mass_out" (not finite and at least
   --  0), "t_out", "q_air", "q_mass" (not finite), in this order; No_Value
   --  when det is not above 0 or a result is not finite.
   function Steady
     (Net : K.Two_Node; T_Out, Q_Air, Q_Mass : Real) return Pair_Result;

   --  Formula: long = -fast c_air c_mass / det; short = -1 / fast, where
   --  fast is the faster eigenvalue of the rate matrix. Units: s.
   --  Values (1) is long, Values (2) is short.
   --  Errors: as Steady for the network; No_Value when det is not above 0
   --  or a result is not finite.
   function Time_Constants (Net : K.Two_Node) return Pair_Result;

   --  Formula: the exact step of the two-node model over dt with constant
   --  inputs, from the steady temperatures and two exponentials. Units: dt
   --  in s, State (1) air and State (2) mass in degrees Celsius.
   --  Errors: as Steady for the network, then "dt" (not finite and at least
   --  0), "state" (not finite, air then mass), "t_out", "q_air", "q_mass";
   --  No_Value when det is not above 0 or a result is not finite.
   function Step
     (Net                       : K.Two_Node;
      Dt                        : Real;
      State                     : Pair;
      T_Out, Q_Air, Q_Mass      : Real) return Pair_Result;

end Ricemath_Energy_Basic.Generic_Rc2;
