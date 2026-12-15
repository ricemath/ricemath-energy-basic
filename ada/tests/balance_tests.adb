with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Energy_Basic;
with Ricemath_Energy_Basic.Float_Balance;
with Ricemath_Energy_Basic.Generic_Balance;
with Ricemath_Energy_Basic.Long_Float_Balance;

package body Balance_Tests with SPARK_Mode => Off is  --  Test code uses floats.

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;

   type Fn is (Balance_Point, Degree_Day_Energy, Ua_From_Energy);

   Names : constant array (Fn) of access constant String :=
     [new String'("balance_point"), new String'("degree_day_energy"),
      new String'("ua_from_energy")];
   Rows  : constant array (Fn) of Natural := [46, 37, 29];

   generic
      type Real is digits <>;
      with package B is new Ricemath_Energy_Basic.Generic_Balance (Real);
   procedure Run_Replay;

   procedure Run_Replay is
      package R is new Fixture_Support.Reals (Real);
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/" &
         (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
      Current : Fn := Balance_Point;
      function Evaluate
        (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector)
         return R.Result
      is
         pragma Unreferenced (Variant, L);
         Got : constant B.Result :=
           (case Current is
              when Balance_Point => B.Balance_Point (A (1), A (2), A (3)),
              when Degree_Day_Energy => B.Degree_Day_Energy (A (1), A (2), A (3)),
              when Ua_From_Energy => B.Ua_From_Energy (A (1), A (2), A (3)));
      begin
         return (Value => Got.Value, Error => Got.Error);
      end Evaluate;
   begin
      for F in Fn loop
         Current := F;
         Assert (R.Replay (T, Names (F).all, Evaluate'Access) = Rows (F),
                 "row count of " & Names (F).all);
      end loop;
   end Run_Replay;

   procedure Replay is
      procedure Run_Float is new Run_Replay (Float, Float_Balance);
      procedure Run_Long is new Run_Replay (Long_Float, Long_Float_Balance);
   begin
      Run_Float;
      Run_Long;
   end Replay;

   generic
      type Real is digits <>;
      with package B is new Ricemath_Energy_Basic.Generic_Balance (Real);
   procedure Run_Properties;

   procedure Run_Properties is
      type Triple is array (1 .. 3) of Long_Float;
      Cases : constant array (1 .. 4) of Triple :=
        [[0.0, 1.0, 1.0], [125.0, 1800.0, 0.85], [0.125, 0.75, 1.25],
         [10000.0, 0.001, 0.3]];
      Temps : constant array (1 .. 4) of Long_Float :=
        [-40.0, 0.0, 21.5, 100.0];
      Eps   : constant Real := Real'Model_Epsilon;
   begin
      for C of Cases loop
         declare
            Ua  : constant Real := Real (C (1));
            Dd  : constant Real := Real (C (2));
            Eff : constant Real := Real (C (3));
            E   : constant B.Result := B.Degree_Day_Energy (Ua, Dd, Eff);
            Back : constant B.Result := B.Ua_From_Energy (E.Value, Dd, Eff);
         begin
            Assert (E.Error.Kind = Ok and Back.Error.Kind = Ok, "inverse ok");
            Assert (abs (Back.Value - Ua) <= 4.0 * Eps * Ua, "inverse");
            Assert (B.Degree_Day_Energy (Ua, 0.0, Eff).Value = 0.0,
                    "zero days");
         end;
      end loop;
      for T of Temps loop
         declare
            V : constant Real := Real (T);
            G : constant B.Result := B.Balance_Point (V, 0.0, 125.0);
         begin
            Assert (G.Error.Kind = Ok and then G.Value = V, "zero gains");
         end;
      end loop;
   end Run_Properties;

   procedure Properties is
      procedure Run_Float is new Run_Properties (Float, Float_Balance);
      procedure Run_Long is new Run_Properties (Long_Float, Long_Float_Balance);
   begin
      Run_Float;
      Run_Long;
   end Properties;

   procedure Float_Agrees_With_Long_Float is
      type Triple is array (1 .. 3) of Float;
      Cases : constant array (1 .. 4) of Triple :=
        [[21.5, 3.25, 0.85], [0.125, 0.75, 1.25], [10000.0, 0.001, 0.3],
         [0.0, 1.0, 1.0]];
      procedure Close (Got : Float; Want : Long_Float) is
      begin
         Assert (abs (Long_Float (Got) - Want)
                 <= 8.0 * Long_Float (Float'Model_Epsilon) * abs Want,
                 "float agrees with long float");
      end Close;
   begin
      for C of Cases loop
         declare
            A : constant Float := C (1);
            B : constant Float := C (2);
            D : constant Float := C (3);
            AA : constant Long_Float := Long_Float (A);
            BB : constant Long_Float := Long_Float (B);
            DD : constant Long_Float := Long_Float (D);
         begin
            Close (Float_Balance.Balance_Point (A, B, D).Value,
                   Long_Float_Balance.Balance_Point (AA, BB, DD).Value);
            Close (Float_Balance.Degree_Day_Energy (A, B, D).Value,
                   Long_Float_Balance.Degree_Day_Energy (AA, BB, DD).Value);
            Close (Float_Balance.Ua_From_Energy (A, B, D).Value,
                   Long_Float_Balance.Ua_From_Energy (AA, BB, DD).Value);
         end;
      end loop;
   end Float_Agrees_With_Long_Float;

   generic
      type Real is digits <>;
      with package B is new Ricemath_Energy_Basic.Generic_Balance (Real);
   procedure Run_Invalid;

   procedure Run_Invalid is
      package R is new Fixture_Support.Reals (Real);
      Nan   : constant Real := R.Args ("nan") (1);
      Big   : constant Real := Real'Last;
      One   : constant Real := 1.0;
      Zero  : constant Real := 0.0;
      procedure Named (E : Error; Want : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name.all = Want,
                 "want invalid input " & Want & ", got " & Message (E));
      end Named;
      procedure Overflow (E : Error) is
      begin
         Assert (E.Kind = No_Value, "expected No_Value: " & Message (E));
      end Overflow;
   begin
      Named (B.Degree_Day_Energy (One, One, Zero).Error, "efficiency");
      Named (B.Ua_From_Energy (One, One, Zero).Error, "efficiency");
      Named (B.Balance_Point (One, Zero, Zero).Error, "ua");
      Named (B.Balance_Point (Nan, Nan, Zero).Error, "t_set");
      Named (B.Balance_Point (One, Nan, Zero).Error, "gains");
      Named (B.Degree_Day_Energy (-One, -One, Zero).Error, "ua");
      Named (B.Degree_Day_Energy (One, -One, Zero).Error, "degree_days");
      Named (B.Ua_From_Energy (-One, Zero, Zero).Error, "energy");
      Named (B.Ua_From_Energy (One, Zero, Zero).Error, "degree_days");
      Assert (Message (B.Balance_Point (One, Zero, Zero).Error) =
              "invalid input ua: must be finite and greater than 0",
              "error text");
      Overflow (B.Balance_Point (Big, -Big, 0.5).Error);
      Overflow (B.Degree_Day_Energy (Big, One, One).Error);
      Overflow (B.Ua_From_Energy (Big, One, 2.0).Error);
   end Run_Invalid;

   procedure Invalid_Inputs is
      procedure Run_Float is new Run_Invalid (Float, Float_Balance);
      procedure Run_Long is new Run_Invalid (Long_Float, Long_Float_Balance);
   begin
      Run_Float;
      Run_Long;
   end Invalid_Inputs;

end Balance_Tests;
