with Ricemath_Energy_Basic.F32_Power_Law;
with Ricemath_Energy_Basic.F64_Power_Law;
with Ricemath_Energy_Basic.Generic_Power_Law;
with AUnit.Assertions;
with Fixture_Support;
package body Power_Law_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions; use Ricemath_Energy_Basic;
   generic
      type Real is digits <>;
      with package P is new Generic_Power_Law (Real);
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package R is new Fixture_Support.Reals (Real);
      package H is new Generic_Float_Helpers (Real);
      Current : Natural := 1;
      T : constant Fixture_Support.Table := Fixture_Support.Read ("tests/fixtures/values" &
         (if Real'Size = 32 then "_f32" else "") & ".tsv");
      function Evaluate (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector) return R.Result is
         pragma Unreferenced (Variant, L);
      begin
         case Current is
            when 1 => declare V : constant P.Result := P.Stack_Pressure (A (1), A (2), A (3), A (4), A (5));
               begin return (V.Value, V.Error); end;
            when 2 => declare V : constant P.Result := P.Wind_Pressure (A (1), A (2), A (3));
               begin return (V.Value, V.Error); end;
            when 3 => declare V : constant P.Result := P.Power_Law_Flow (A (1), A (2), A (3));
               begin return (V.Value, V.Error); end;
            when 4 => declare V : constant P.Result := P.Leakage_Area (A (1), A (2), A (3), A (4), A (5));
               begin return (V.Value, V.Error); end;
            when others => declare V : constant P.Result := P.Superpose_Flows (A (1), A (2), A (3), A (4));
               begin return (V.Value, V.Error); end;
         end case;
      end Evaluate;
      procedure Replay is
         Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
           ("stack_pressure;wind_pressure;power_law_flow;leakage_area;superpose_flows", ';');
      begin
         for K in 1 .. 5 loop
            Current := K;
            Assert (R.Replay (T, Names (K), Evaluate'Access) > 0, Names (K));
         end loop;
      end Replay;
      function Bad (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then E.Name.all = Name);
      function Near (V, X : Real) return Boolean
      is (abs (V - X) <= 64.0 * H.Epsilon * (1.0 + abs X));
      procedure Properties is
         Nan : Real := H.Max;
      begin
         Nan := Nan * Nan;
         Assert (abs (P.Stack_Pressure (1.2, 9.81, 2.5, 293.15, 273.15).Value - 2.008) < 1.0E-3, "stack");
         Assert (P.Wind_Pressure (1.2, 0.5, 4.0).Value = 4.8 or else
                 Near (P.Wind_Pressure (1.2, 0.5, 4.0).Value, 4.8), "wind");
         Assert (P.Wind_Speed_Power_Law (4.0, 10.0, 10.0, 0.2).Value = 4.0, "power-law speed");
         Assert (P.Wind_Speed_Log_Law (3.0, 10.0, 10.0, 0.1).Value = 3.0, "log-law speed");
         Assert (Near (P.Wind_Speed_Site (5.0, 10.0, 0.2, 2.0, 10.0, 0.2, 2.0).Value, 5.0), "site speed");
         Assert (P.Wind_Pressure_At_Height (1.0, 0.5, 4.0, 10.0, 10.0, 0.2).Value = 4.0, "pressure at height");
         Assert (P.Power_Law_Flow (2.0, 0.5, 0.0).Value = 0.0, "zero dp");
         Assert (P.Power_Law_Flow (2.0, 0.5, -4.0).Value = -P.Power_Law_Flow (2.0, 0.5, 4.0).Value
                 and then Near (P.Power_Law_Flow (2.0, 0.5, 4.0).Value, 4.0), "odd flow");
         Assert (Near (P.Superpose_Flows (3.0, 0.0, 0.5, 1.0).Value, 3.0), "superpose without wind");
         Assert (Bad (P.Stack_Pressure (Nan, 0.0, 1.0, 1.0, 1.0).Error, "rho_out"), "rho_out first");
         Assert (Bad (P.Stack_Pressure (1.0, 1.0, 1.0, 1.0, 0.0).Error, "t_out"), "t_out last");
         Assert (Bad (P.Wind_Pressure (1.0, 1.0, -1.0).Error, "speed"), "speed");
         Assert (Bad (P.Wind_Speed_Log_Law (1.0, 10.0, 10.0, 10.0).Error, "z0"), "z0 below");
         Assert (P.Wind_Speed_Log_Law (1.0, 10.0, 10.0, 10.0).Error.Reason.all = "must be below z and z_ref",
                 "z0 reason");
         Assert (Bad (P.Power_Law_Flow (1.0, 1.5, Nan).Error, "n"), "n range");
         Assert (P.Power_Law_Flow (1.0, 1.5, 1.0).Error.Reason.all = "must be greater than 0 and at most 1",
                 "n reason");
         Assert (Bad (P.Power_Law_Flow (-1.0, 0.0, Nan).Error, "c"), "c first");
         Assert (Bad (P.Leakage_Area (1.0, 0.5, 0.0, 1.0, 1.0).Error, "dp_ref"), "dp_ref");
         Assert (Bad (P.Superpose_Flows (1.0, 1.0, 0.5, Nan).Error, "b"), "b");
         Assert (P.Superpose_Flows (1.0, 1.0, 1.0, -3.0).Error.Kind = No_Value, "negative sum");
         Assert (P.Power_Law_Flow (H.Max, 1.0, H.Max).Error.Kind = No_Value, "overflow");
      end Properties;
   end Checks;
   package Narrow is new Checks (Float, F32_Power_Law.Power_Law);
   package Wide is new Checks (Long_Float, F64_Power_Law.Power_Law);
   procedure Replay is
   begin Narrow.Replay; Wide.Replay;
   end Replay;
   procedure Properties is
   begin Narrow.Properties; Wide.Properties;
   end Properties;
end Power_Law_Tests;
