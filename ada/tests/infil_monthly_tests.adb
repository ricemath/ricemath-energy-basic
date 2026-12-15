with Ricemath_Energy_Basic.F32_Infil_Monthly;
with Ricemath_Energy_Basic.F64_Infil_Monthly;
with Ricemath_Energy_Basic.Generic_Infiltration;
with Ricemath_Energy_Basic.Generic_Monthly;
with AUnit.Assertions;
with Fixture_Support;
package body Infil_Monthly_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions; use Ricemath_Energy_Basic;
   generic
      type Real is digits <>;
      with package I is new Generic_Infiltration (Real);
      with package M is new Generic_Monthly (Real);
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
            when 1 => declare V : constant I.Result := I.Sherman_Grimsrud_Flow (A (1), A (2), A (3), A (4), A (5));
               begin return (V.Value, V.Error); end;
            when 2 => declare V : constant I.Result := I.Enhanced_Flow (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
               begin return (V.Value, V.Error); end;
            when 3 => declare V : constant I.Result := I.Air_Changes_Per_Hour (A (1), A (2));
               begin return (V.Value, V.Error); end;
            when 4 => declare V : constant M.Result := M.Hdd_Monthly_Erbs (A (1), A (2), A (3), A (4));
               begin return (V.Value, V.Error); end;
            when others => declare V : constant M.Result := M.Cdd_Monthly_Erbs (A (1), A (2), A (3), A (4));
               begin return (V.Value, V.Error); end;
         end case;
      end Evaluate;
      procedure Replay is
         Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
           ("sherman_grimsrud_flow;enhanced_flow;air_changes_per_hour;hdd_monthly_erbs;cdd_monthly_erbs", ';');
      begin
         for K in 1 .. 5 loop
            Current := K;
            Assert (R.Replay (T, Names (K), Evaluate'Access) > 0, Names (K));
         end loop;
      end Replay;
      function Bad (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then E.Name.all = Name);
      procedure Properties is
         Tol : constant Real := 8.0 * H.Epsilon;
         Nan : constant Real := Real'Last * 2.0;
         Gap : constant Real := 30.0;
      begin
         for Dt of [0.0, 0.125, 3.5, 17.0, 144.0] loop
            declare
               Q : constant I.Result := I.Sherman_Grimsrud_Flow (1.25, Real (Dt), 2.5, 0.375, 0.625);
               N : constant I.Result := I.Sherman_Grimsrud_Flow (1.25, -Real (Dt), 2.5, 0.375, 0.625);
               E : constant I.Result := I.Enhanced_Flow (1.25, 0.5, -Real (Dt), 2.5, 0.375, 0.0, 1.0);
            begin
               Assert (Q.Error.Kind = Ok and then Q.Value = N.Value, "sign symmetry");
               Assert (abs (E.Value - 1.25 * 0.375 * H.Sqrt (Real (Dt))) <= 4.0 * H.Epsilon * (1.0 + E.Value),
                       "enhanced stack limit");
            end;
         end loop;
         for V of [0.125, 1.0, 375.0, 10000.0] loop
            Assert (abs (I.Air_Changes_Per_Hour (Real (V) / 3600.0, Real (V)).Value - 1.0) <= Tol, "ach identity");
         end loop;
         Assert (Bad (I.Enhanced_Flow (1.0, 1.5, Nan, 0.0, 1.0, 1.0, 1.0).Error, "n"), "n range");
         Assert (Bad (I.Enhanced_Flow (-1.0, 0.0, Nan, 0.0, 1.0, 1.0, 1.0).Error, "c"), "c first");
         Assert (Bad (I.Sherman_Grimsrud_Flow (1.0, Nan, -1.0, 0.0, 0.0).Error, "dt"), "dt first");
         Assert (Bad (I.Air_Changes_Per_Hour (1.0, 0.0).Error, "volume"), "volume");
         Assert (Bad (I.Ach_From_Decay (1.0, 2.0, 3.0, 0.0).Error, "dt"), "decay dt");
         Assert (Bad (I.Ach_From_Decay (3.0, 4.0, 3.0, 1.0).Error, "c0"), "decay c0");
         Assert (Bad (I.Ach_From_Constant_Injection (1.0, 1.0, 2.0, 1.0).Error, "conc"), "injection conc");
         Assert (abs (I.Ach_From_Decay (6.0, 4.0, 2.0, 2.0).Value - H.Ln_1p (1.0) / 2.0) <= Tol, "decay value");
         declare
            Times : constant I.Real_Array := [0.0, 1.0, 2.0];
            Conc  : constant I.Real_Array := [H.Exp (0.0) + 1.0, H.Exp (-0.5) + 1.0, H.Exp (-1.0) + 1.0];
         begin
            Assert (abs (I.Ach_From_Decay_Series (Times, Conc, 1.0).Value - 0.5) <= 64.0 * H.Epsilon, "series slope");
            Assert (Bad (I.Ach_From_Decay_Series (Times (0 .. 0), Conc (0 .. 0), 1.0).Error, "times"), "series points");
            Assert (Bad (I.Ach_From_Decay_Series (Times, Conc (0 .. 1), 1.0).Error, "conc"), "series length");
            Assert (Bad (I.Ach_From_Decay_Series ([1.0, 1.0], Conc (0 .. 1), 1.0).Error, "times"), "series equal");
         end;
         declare
            Heat : constant M.Result := M.Hdd_Monthly_Erbs (12.0, 3.0, 18.0, 30.0);
            Cool : constant M.Result := M.Cdd_Monthly_Erbs (12.0, 3.0, 18.0, 30.0);
            Big  : constant M.Result := M.Hdd_Monthly_Erbs (-12.0, 1.0, 18.0, 30.0);
         begin
            Assert (abs (Heat.Value - Cool.Value - 30.0 * 6.0) <= 64.0 * H.Epsilon * Heat.Value, "heating minus cooling");
            Assert (abs (Big.Value - 900.0) <= 1.0E-6 * 900.0, "large gap");
            Assert (Gap = 30.0, "gap");
         end;
         Assert (Bad (M.Hdd_Monthly_Erbs (0.0, 0.0, 18.0, 30.0).Error, "sigma"), "sigma zero");
         Assert (Bad (M.Hdd_Monthly_Erbs (Nan, 0.0, 18.0, 30.0).Error, "t_mean"), "t_mean first");
         Assert (Bad (M.Cdd_Monthly_Erbs (1.0, 1.0, 18.0, 0.0).Error, "days"), "days last");
         Assert (M.Hdd_Monthly_Hitchin (18.0, 18.0, 0.5, 30.0).Value = 60.0, "hitchin zero limit");
         Assert (M.Cdd_Monthly_Hitchin (18.0, 18.0, 0.5, 30.0).Value = 60.0, "hitchin cooling zero");
         Assert (Bad (M.Hdd_Monthly_Hitchin (1.0, 1.0, 0.0, 30.0).Error, "k"), "hitchin k");
         Assert (Bad (M.Degree_Days_Hitchin_Months ([1 .. 0 => (0.0, 1.0)], 1.0, 1.0, Heating).Error, "months"),
                 "empty months");
         Assert (M.Degree_Days_Hitchin_Months ([(18.0, 30.0)], 18.0, 0.5, Heating).Value = 60.0, "one month");
         Assert (Bad (M.Degree_Days_Hitchin_Months ([(18.0, 30.0), (1.0, 0.0)], 18.0, 0.5, Cooling).Error, "days"),
                 "second month bad");
      end Properties;
   end Checks;
   package Narrow is new Checks (Float, F32_Infil_Monthly.Infiltration, F32_Infil_Monthly.Monthly);
   package Wide is new Checks (Long_Float, F64_Infil_Monthly.Infiltration, F64_Infil_Monthly.Monthly);
   procedure Replay is
   begin Narrow.Replay; Wide.Replay;
   end Replay;
   procedure Properties is
   begin Narrow.Properties; Wide.Properties;
   end Properties;
end Infil_Monthly_Tests;
