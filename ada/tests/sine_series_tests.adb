with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Energy_Basic.Generic_Daily;
with Ricemath_Energy_Basic.Generic_Series;
with Ricemath_Energy_Basic.Generic_Sine;

package body Sine_Series_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions;
   use Ricemath_Energy_Basic;

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;

   package body Checks is
      package S is new Generic_Sine (Real);
      package Q is new Generic_Series (Real);
      package D is new Generic_Daily (Real);
      package R is new Fixture_Support.Reals (Real);
      package H is new Generic_Float_Helpers (Real);
      use type Q.Real_Array;
      Current : Natural := 1;
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/values" & (if Real'Size = 32 then "_f32" else "") & ".tsv");

      function One (V : S.Result) return R.Result is (V.Value, V.Error);
      function Two (V : Q.Result) return R.Result is (V.Value, V.Error);

      function To_Array (V : R.Numbers.Vector) return Q.Real_Array is
         Out_Array : Q.Real_Array (1 .. Natural (V.Length));
      begin
         for I in Out_Array'Range loop
            Out_Array (I) := V (I);
         end loop;
         return Out_Array;
      end To_Array;

      function To_Days (V : R.Numbers.Vector) return Q.Day_Array is
         Days : Q.Day_Array (1 .. Natural (V.Length) / 2);
      begin
         for I in Days'Range loop
            Days (I) := [V (2 * I - 1), V (2 * I)];
         end loop;
         return Days;
      end To_Days;

      function Kind_Of (Variant : String) return Degree_Day_Kind
      is (if Variant (Variant'First) = 'h' then Heating else Cooling);

      function Method_Of (Variant : String) return Daily_Method
      is (if Variant'Length > 7 and then Variant (Variant'Last - 3 .. Variant'Last) = "mean"
          then Mean
          elsif Variant (Variant'Last - 3 .. Variant'Last) = "sine"
          then Single_Sine
          else Met_Office);

      function Evaluate
        (Variant : String; X : R.Numbers.Vector; L : R.Lists.Vector) return R.Result is
      begin
         case Current is
            when 1 => return One (S.Hdd_Single_Sine (X (1), X (2), X (3)));
            when 2 => return One (S.Cdd_Single_Sine (X (1), X (2), X (3)));
            when 3 => return One (S.Hdd_Double_Sine (X (1), X (2), X (3), X (4)));
            when 4 => return One (S.Cdd_Double_Sine (X (1), X (2), X (3), X (4)));
            when 5 => return Two (Q.Hdd_Hourly (To_Array (L (1)), X (1)));
            when 6 => return Two (Q.Cdd_Hourly (To_Array (L (1)), X (1)));
            when others =>
               return Two (Q.Degree_Day_Sum
                 (To_Days (L (1)), X (1), Kind_Of (Variant), Method_Of (Variant)));
         end case;
      end Evaluate;

      procedure Replay is
         Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
           ("hdd_single_sine;cdd_single_sine;hdd_double_sine;cdd_double_sine;"
            & "hdd_hourly;cdd_hourly;degree_day_sum", ';');
      begin
         for K in 1 .. 7 loop
            Current := K;
            Assert (R.Replay (T, Names (K), Evaluate'Access) > 0, Names (K));
         end loop;
      end Replay;

      function Bad (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then E.Name.all = Name);

      function Near (A, B, Bound : Real) return Boolean is (abs (A - B) <= Bound);

      procedure Properties is
         Z     : constant Real := 0.0;
         Empty : constant Q.Real_Array (1 .. 0) := [];
         No_Day : constant Q.Day_Array (1 .. 0) := [];
         Hours : Q.Real_Array (1 .. 3) := [Z, Z, Z];
         Nan   : Real := H.Max;
         Edge  : Q.Real_Array (1 .. 3) := [Z, Z, 1.0];
      begin
         Nan := Nan * Nan;
         Nan := Nan - Nan;
         --  heating_minus_cooling_is_base_minus_mean
         for Base of Q.Real_Array'(-5.0, 8.0, 10.0, 15.5, 25.0) loop
            Assert (Near (S.Hdd_Single_Sine (4.0, 16.0, Base).Value
                          - S.Cdd_Single_Sine (4.0, 16.0, Base).Value,
                          Base - 10.0, 1.0E-4), "hdd - cdd");
         end loop;
         --  Outside the range the sine method equals the mean method.
         Assert (S.Hdd_Single_Sine (4.0, 16.0, 18.0).Value = 8.0, "hdd outside");
         Assert (S.Cdd_Single_Sine (20.0, 30.0, 18.0).Value = 7.0, "cdd outside");
         Assert (S.Hdd_Single_Sine (4.0, 16.0, 4.0).Value = 0.0, "hdd at min");
         Assert (S.Hdd_Double_Sine (4.0, 16.0, 8.0, 18.0).Value = 7.0, "hdd double");
         Assert (S.Cdd_Double_Sine (20.0, 30.0, 22.0, 18.0).Value = 7.5, "cdd double");
         --  A repeated minimum gives the single value, within a few ulp.
         Assert (Near (S.Hdd_Double_Sine (4.0, 16.0, 4.0, 10.0).Value,
                       S.Hdd_Single_Sine (4.0, 16.0, 10.0).Value, 1.0E-5),
                 "repeated minimum");
         --  Cutoff examples of the Rust docs.
         Assert (S.Cdd_Single_Sine_Horizontal (10.0, 20.0, 0.0, 5.0).Value = 5.0, "horizontal");
         Assert (S.Cdd_Single_Sine_Vertical (10.0, 20.0, 0.0, 5.0).Value = 0.0, "vertical");
         Assert (S.Cdd_Double_Sine_Horizontal (10.0, 20.0, 12.0, 0.0, 5.0).Value = 5.0,
                 "double horizontal");
         Assert (S.Cdd_Double_Sine_Vertical (10.0, 20.0, 12.0, 0.0, 5.0).Value = 0.0,
                 "double vertical");
         --  invalid_inputs_report_first_argument_in_order
         Assert (Bad (S.Hdd_Single_Sine (Nan, 1.0, Nan).Error, "t_min"), "t_min");
         Assert (Bad (S.Hdd_Single_Sine (5.0, 1.0, Nan).Error, "t_max"), "t_max");
         Assert (Bad (S.Cdd_Single_Sine (1.0, 5.0, Nan).Error, "base"), "base");
         Assert (Bad (S.Hdd_Double_Sine (1.0, 5.0, 6.0, Nan).Error, "t_min_next"), "next");
         Assert (Bad (S.Cdd_Double_Sine (1.0, 5.0, Nan, 0.0).Error, "t_min_next"), "next nan");
         Assert (Bad (S.Cdd_Single_Sine_Horizontal (1.0, 5.0, 2.0, 2.0).Error, "upper"), "upper");
         Assert (Bad (S.Cdd_Double_Sine_Vertical (1.0, 5.0, 2.0, 2.0, Nan).Error, "upper"),
                 "upper nan");
         --  series: one day equals the daily function.
         Assert (Q.Degree_Day_Sum ([[4.0, 16.0]], 10.0, Heating, Mean).Value
                 = D.Hdd_Mean (4.0, 16.0, 10.0).Value, "one day mean");
         Assert (Q.Degree_Day_Sum ([[4.0, 16.0]], 10.0, Cooling, Single_Sine).Value
                 = S.Cdd_Single_Sine (4.0, 16.0, 10.0).Value, "one day sine");
         Assert (Q.Degree_Day_Sum ([[4.0, 16.0]], 10.0, Heating, Met_Office).Value
                 = D.Hdd_Met_Office (4.0, 16.0, 10.0).Value, "one day met");
         --  Equal hours give the difference to the base.
         Assert (Near (Q.Hdd_Hourly ([1 .. 24 => 4.0], 10.0).Value, 6.0, 1.0E-4), "equal hours");
         Assert (Near (Q.Cdd_Hourly ([1 .. 24 => 14.0], 10.0).Value, 4.0, 1.0E-4), "equal hot");
         --  empty slices and reversed days
         Assert (Bad (Q.Hdd_Hourly (Empty, Nan).Error, "temps"), "empty temps");
         Assert (Bad (Q.Cdd_Hourly (Empty, Nan).Error, "temps"), "empty temps cdd");
         Assert (Bad (Q.Hdd_Hourly ([1.0, Nan], 1.0).Error, "temps"), "nan temps");
         Assert (Bad (Q.Hdd_Hourly ([1.0], Nan).Error, "base"), "nan base");
         Assert (Bad (Q.Degree_Day_Sum (No_Day, Nan, Heating, Mean).Error, "days"), "empty days");
         Assert (Bad (Q.Degree_Day_Sum ([[5.0, 1.0]], 1.0, Cooling, Single_Sine).Error, "t_max"),
                 "reversed day");
         Assert (Q.Hdd_Hourly ([1 .. 2 => H.Max], -H.Max).Error.Kind = Ok, "no overflow");
         --  bins: counts, first and last bin open, errors
         Assert (Q.Temperature_Bins ([-9.0, 0.5, 1.5, 1.6, 99.0], 0.0, 1.0, Hours).Kind = Ok, "bins");
         Assert (Hours = Q.Real_Array'(2.0, 2.0, 1.0), "bin counts");
         Assert (Bad (Q.Temperature_Bins ([1.0], 0.0, Z, Hours), "width"), "width");
         Assert (Bad (Q.Temperature_Bins (Empty, 0.0, 1.0, Hours), "temps"), "bins empty");
         Assert (Bad (Q.Temperature_Bins ([1.0], 0.0, 1.0, Edge (1 .. 0)), "hours"), "hours empty");
         Assert (Q.Temperature_Bins ([1.0], H.Max, H.Max, Hours).Kind = No_Value, "bin overflow");
         Assert (Q.Degree_Days_From_Bins ([5.0, 15.0], [24.0, 48.0], 10.0, Heating).Value = 5.0,
                 "from bins heating");
         Assert (Q.Degree_Days_From_Bins ([5.0, 15.0], [24.0, 48.0], 10.0, Cooling).Value = 10.0,
                 "from bins cooling");
         Assert (Bad (Q.Degree_Days_From_Bins ([5.0, 15.0], [24.0], 10.0, Heating).Error, "hours"),
                 "length mismatch");
         Assert (Bad (Q.Degree_Days_From_Bins ([5.0], [-1.0], 10.0, Heating).Error, "hours"),
                 "negative hours");
         Assert (Q.Bin_Energy ([5.0, 15.0], [10.0, 10.0], 2.0, 10.0, 0.5).Value = 200.0,
                 "bin energy");
         Assert (Bad (Q.Bin_Energy ([5.0], [1.0], -1.0, 10.0, 1.0).Error, "ua"), "ua");
         Assert (Bad (Q.Bin_Energy ([5.0], [1.0], 1.0, Nan, 1.0).Error, "balance"), "balance");
         Assert (Bad (Q.Bin_Energy ([5.0], [1.0], 1.0, 10.0, Z).Error, "efficiency"), "eff");
      end Properties;
   end Checks;

   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);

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
end Sine_Series_Tests;
