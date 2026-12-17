--  RC networks of more than two nodes (port of src/rc_network.rs).
--  No standard text was read. N is 1 to Max_Nodes.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Rc_Network with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   Max_Nodes : constant Positive := 8;

   type Vector is array (1 .. Max_Nodes) of Real;

   type Matrix is array (1 .. Max_Nodes, 1 .. Max_Nodes) of Real;

   --  Capacitance is J/K. G_Out and G are W/K. G is symmetric, zero diagonal.
   --  Only the first Count entries are read.
   type Network is record
      Count       : Natural := 0;
      Capacitance : Vector := [others => 0.0];
      G_Out       : Vector := [others => 0.0];
      G           : Matrix := [others => [others => 0.0]];
   end record;

   type Vector_Result is record
      Count  : Natural := 0;
      Values : Vector := [others => 0.0];
      Error  : Ricemath_Energy_Basic.Error;
   end record;

   --  Steady node temperatures. No_Value: a node has no path outside.
   function Steady
     (Net : Network; T_Out : Real; Heat : Vector) return Vector_Result;

   --  Time constants in s, the longest first.
   function Time_Constants (Net : Network) return Vector_Result;

   --  Exact step over Dt >= 0 s. A node may have no path to the outside.
   function Step_Exact
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Vector_Result;

   --  Crank-Nicolson step. Inputs as Step_Exact.
   function Step_Cn
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Vector_Result;

end Ricemath_Energy_Basic.Generic_Rc_Network;
