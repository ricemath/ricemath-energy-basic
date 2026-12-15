with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Energy_Basic.F32_Rc;
with Ricemath_Energy_Basic.F64_Rc;
with Ricemath_Energy_Basic.Generic_Rc1;
with Ricemath_Energy_Basic.Generic_Rc2;

package body Rc_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions;
   use Ricemath_Energy_Basic;

   generic
      type Real is digits <>;
      with package A is new Generic_Rc1 (Real);
      with package B is new Generic_Rc2 (Real);
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;

   package body Checks is
      package R is new Fixture_Support.Reals (Real);
      package H is new Generic_Float_Helpers (Real);
      Current : Natural := 1;
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/values" & (if Real'Size = 32 then "_f32" else "") & ".tsv");

      function Net (V : R.Numbers.Vector) return B.K.Two_Node
      is (V (1), V (2), V (3), V (4), V (5));

      function One (V : A.Result) return R.Result is (V.Value, V.Error);

      function Two (V : B.Pair_Result; Variant : String) return R.Result
      is (V.Values (if Variant = "air" or else Variant = "long" then 1 else 2), V.Error);

      function Evaluate
        (Variant : String; X : R.Numbers.Vector; L : R.Lists.Vector) return R.Result
      is
         pragma Unreferenced (L);
      begin
         case Current is
            when 1 => return One (A.Time_Constant (X (1), X (2)));
            when 2 => return One (A.Steady (X (1), X (2), X (3)));
            when 3 => return One (A.Step (X (1), X (2), X (3), X (4), X (5), X (6)));
            when 4 => return One (A.Heat_For_Setpoint (X (1), X (2), X (3), X (4), X (5), X (6)));
            when 5 => return Two (B.Steady (Net (X), X (6), X (7), X (8)), Variant);
            when 6 => return Two (B.Time_Constants (Net (X)), Variant);
            when others =>
               return Two (B.Step (Net (X), X (6), [X (7), X (8)], X (9), X (10), X (11)), Variant);
         end case;
      end Evaluate;

      procedure Replay is
         Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
           ("rc1_time_constant;rc1_steady;rc1_step;rc1_heat_for_setpoint;"
            & "two_node_steady;two_node_time_constants;two_node_step", ';');
      begin
         for K in 1 .. 7 loop
            Current := K;
            Assert (R.Replay (T, Names (K), Evaluate'Access) > 0, Names (K));
         end loop;
      end Replay;

      function Bad (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then E.Name.all = Name);

      procedure Properties is
         Ss : constant A.Result := A.Steady (0.01, 0.0, 100.0);
         Z  : constant Real := 0.0;
         N  : constant B.K.Two_Node := (1.0, 1.0, 0.0, 1.0, 0.0);
      begin
         --  step_limits: dt = 0 keeps t0; a long step reaches the steady value.
         Assert (A.Step (0.01, 1.0E5, Z, 12.5, Z, 100.0).Value = 12.5, "dt zero");
         Assert (abs (A.Step (0.01, 1.0E5, 1.0E9, 12.5, Z, 100.0).Value - Ss.Value) < 1.0E-5,
                 "long step");
         --  A small step moves by about (t_ss - t0) dt / tau, without cancellation.
         Assert (abs (A.Step (1.0, 1.0, 1.0E-6, Z, 1.0, Z).Value - 1.0E-6) < 1.0E-9,
                 "small step");
         --  errors
         Assert (Bad (A.Time_Constant (Z, 1.0).Error, "r"), "r");
         Assert (Bad (A.Step (1.0, 1.0, -1.0, Z, Z, Z).Error, "dt"), "dt");
         Assert (Bad (A.Heat_For_Setpoint (1.0, 1.0, Z, Z, Z, 1.0).Error, "dt"), "dt positive");
         Assert (A.Time_Constant (H.Max, H.Max).Error.Kind = No_Value, "overflow");
         Assert (B.Steady (N, 0.0, 0.0, 0.0).Error.Kind = No_Value, "no path");
         Assert (Bad (B.Time_Constants ((Z, 1.0, 0.0, 0.0, 0.0)).Error, "c_air"), "c_air");
         Assert (Bad (B.Step (N, 1.0, [H.Max * 2.0, Z], Z, Z, Z).Error, "state"), "state");
      end Properties;
   end Checks;

   package F32 is new Checks (Float, Ricemath_Energy_Basic.F32_Rc.One, Ricemath_Energy_Basic.F32_Rc.Two);
   package F64 is new Checks (Long_Float, Ricemath_Energy_Basic.F64_Rc.One, Ricemath_Energy_Basic.F64_Rc.Two);

   procedure Replay is
   begin
      F32.Replay;
      F64.Replay;
   end Replay;

   procedure Properties is
   begin
      F32.Properties;
      F64.Properties;
   end Properties;
end Rc_Tests;
