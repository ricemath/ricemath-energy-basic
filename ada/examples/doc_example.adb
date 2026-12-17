with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Energy_Basic;
with Ricemath_Energy_Basic.F64_Balance;
with Ricemath_Energy_Basic.F64_Daily_Fit;
with Ricemath_Energy_Basic.F64_Infil_Monthly;

package body Doc_Example with SPARK_Mode => Off is
   use Ricemath_Energy_Basic;

   package Fio is new Ada.Text_IO.Float_IO (Long_Float);

   function Show (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Fio.Put (Buffer, V, Aft => 3, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Show;

   function Report return String is
      Balance : constant F64_Balance.Result :=
        F64_Balance.Balance_Point (T_Set => 21.0, Gains => 500.0, Ua => 250.0);
      Heating : constant F64_Daily_Fit.Daily.Result :=
        F64_Daily_Fit.Daily.Hdd_Mean (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
      Energy  : constant F64_Balance.Result :=
        F64_Balance.Degree_Day_Energy
          (Ua => 250.0, Degree_Days => Heating.Value, Efficiency => 0.9);
      Bad     : constant F64_Infil_Monthly.Infiltration.Result :=
        F64_Infil_Monthly.Infiltration.Air_Changes_Per_Hour (Flow => 0.05, Volume => 0.0);
   begin
      return
        "Balance point (degC): " & Show (Balance.Value) & LF
        & "Heating degree days: " & Show (Heating.Value) & LF
        & "Energy (Wh): " & Show (Energy.Value) & LF
        & "Error: " & Message (Bad.Error) & LF;
   end Report;
end Doc_Example;
