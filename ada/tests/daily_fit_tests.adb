with Ricemath_Energy_Basic.F32_Daily_Fit;
with Ricemath_Energy_Basic.F64_Daily_Fit;
with AUnit.Assertions;
with Fixture_Support;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Text_IO;
with Ricemath_Energy_Basic.Generic_Daily;
with Ricemath_Energy_Basic.Generic_Fit;
package body Daily_Fit_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   generic
      type Real is digits <>;
      with package D is new Generic_Daily (Real);
      with package F is new Generic_Fit (Real);
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package R is new Fixture_Support.Reals (Real);
      Current : Natural := 1;
      Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
        ("hdd_mean;cdd_mean;hdd_met_office;cdd_met_office;power_law_fit;hdd_single_triangle;cdd_single_triangle;hdd_double_triangle;cdd_double_triangle;degree_day_regression;variable_base_fit", ';');
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/values" &
         (if Real'Size = 32 then "_f32" else "") & ".tsv");
      function Arr (V : R.Numbers.Vector) return F.Real_Array is
         A : F.Real_Array (1 .. Natural (V.Length));
      begin
         for I in A'Range loop A (I) := V (I); end loop;
         return A;
      end Arr;
      function Evaluate
        (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector)
         return R.Result
      is
         V : D.Result;
      begin
         if Current = 5 then
            declare
               Fit : constant F.Fit_Result := F.Power_Law_Fit
                 (Arr (L (1)), Arr (L (2)));
            begin
               return ((if Variant = "c" then Fit.Value.C
                        elsif Variant = "n" then Fit.Value.N
                        else Fit.Value.R_Squared), Fit.Error);
            end;
         end if;
         if Current >= 10 then
            declare
               Kind : constant Degree_Day_Kind := (if Variant (Variant'First) = 'h' then Heating else Cooling);
               Fit : constant F.Vector_Result := (if Current = 10 then
                 F.Degree_Day_Regression (Arr (L (1)), Arr (L (2)), A (1), Kind) else
                 F.Variable_Base_Fit (Arr (L (1)), Arr (L (2)), Kind, A (1), A (2), Natural (Real'(A (3)))));
            begin
               return (Fit.Value (Integer'Value (Variant (Variant'Last .. Variant'Last))), Fit.Error);
            end;
         end if;
         V := (case Current is
           when 1 => D.Hdd_Mean (A (1), A (2), A (3)),
           when 2 => D.Cdd_Mean (A (1), A (2), A (3)),
           when 3 => D.Hdd_Met_Office (A (1), A (2), A (3)),
           when 4 => D.Cdd_Met_Office (A (1), A (2), A (3)),
           when 6 => D.Hdd_Single_Triangle (A (1), A (2), A (3)),
           when 7 => D.Cdd_Single_Triangle (A (1), A (2), A (3)),
           when 8 => D.Hdd_Double_Triangle (A (1), A (2), A (3), A (4)),
           when others => D.Cdd_Double_Triangle (A (1), A (2), A (3), A (4)));
         return (V.Value, V.Error);
      end Evaluate;
      --  Adapt headerless vector rows to the shared scalar replay in memory.
      procedure Extra (Stem : String) is
         use Fixture_Support;
         File : Ada.Text_IO.File_Type;
         Rows : Table := (Columns => T.Columns, Rows => <>);
         Count : Natural := 0;
         function Semis (S : String) return String is
           (Ada.Strings.Fixed.Translate (S, Ada.Strings.Maps.To_Mapping (",", ";")));
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" & Stem &
           (if Real'Size = 32 then "_f32" else "") & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               P : constant Strings.Vector := Split (Line, Ada.Characters.Latin_1.HT);
               Status : constant Positive := (if Stem = "triangle" then 3 else 6);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  Count := Count + 1;
                  for I in 1 .. (if P (Status) /= "ok" or Stem = "triangle" then 1
                    elsif P (1) = "degree_day_regression" then 3 else 4) loop
                     declare
                        Item : Row;
                        function Component (Offset : Positive) return String is
                          (if P (Status) = "ok" then Split (P (Status + Offset), ',') (I) else "-");
                     begin
                        for C of T.Columns loop
                           Item.Fields.Append
                             (if C = "function" then P (1)
                              elsif C = "variant" then (if Stem = "triangle" then "-" else P (2) & I'Image)
                              elsif C = "args" then Semis (P (if Stem = "triangle" then 2 else 3))
                              elsif C = "list" then (if Stem = "triangle" then "-" else
                                (if P (4) = "" then "()" else Semis (P (4))) & "|" &
                                (if P (5) = "" then "()" else Semis (P (5))))
                              elsif C = "error" then (if P (Status) = "ok" then "-"
                                elsif P (Status) = "NoValue" then "NoValue" else "InvalidInput:" & String'(P (Status)))
                              elsif C = "o" then Component (1)
                              elsif C = "k" then String'(P (Status + 2))
                              elsif C = "scale" then Component (3) else Component (4));
                        end loop;
                        Item.Line := Count;
                        Rows.Rows.Append (Item);
                     end;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         for Name of Split ((if Stem = "triangle" then
           "hdd_single_triangle;cdd_single_triangle;hdd_double_triangle;cdd_double_triangle"
           else "degree_day_regression;variable_base_fit"), ';') loop
            Current := Names.Find_Index (Name);
            Assert (R.Replay (Rows, Name, Evaluate'Access) > 0, Name);
         end loop;
         Assert (Count = (if Stem = "triangle" then 232 elsif Real'Size = 32 then 66 else 74), "extra row count");
      end Extra;
      procedure Replay is
      begin
      for I in 1 .. 5 loop
         Current := I;
         Assert (R.Replay (T, Names (I), Evaluate'Access) =
           (if I = 5 then 27 else 78), "main fixture count");
      end loop;
      Extra ("triangle");
      Extra ("variable_base");
      end Replay;
      procedure Joins is
         Edges : constant array (1 .. 3) of Real := [4.0, 13.0, 22.0];
         Step : constant Real := 8.0 * Real'Model_Epsilon * 22.0;
      begin
         for Base of Edges loop
            Assert (abs (D.Hdd_Met_Office (4.0, 22.0, Base - Step).Value -
              D.Hdd_Met_Office (4.0, 22.0, Base + Step).Value) <= 4.0 * Step, "heating join");
            Assert (abs (D.Cdd_Met_Office (4.0, 22.0, Base - Step).Value -
              D.Cdd_Met_Office (4.0, 22.0, Base + Step).Value) <= 4.0 * Step, "cooling join");
         end loop;
      end Joins;
      procedure Properties is
         package H is new Generic_Float_Helpers (Real);
         Eps : constant Real := H.Epsilon;
         type Triple is array (1 .. 3) of Real;
         Days : constant array (1 .. 5) of Triple :=
           [[-12.0, -1.0, -3.0], [2.0, 21.0, 1.0], [12.0, 19.0, 11.0],
            [15.0, 29.0, 14.0], [10.0, 10.0, 10.0]];
         Bases : constant array (1 .. 5) of Real := [0.0, 15.5, 18.0, 23.0, 40.0];
         X : F.Real_Array (7 .. 11) := [10.0, 20.0, 30.0, 40.0, 50.0];
         Y, Doubled, Reversed : F.Real_Array (-3 .. 1);
         Fit, Scaled, Back : F.Fit_Result;
         T, Energy : F.Real_Array (1 .. 41);
         Line, Search : F.Vector_Result;
         Nan : constant Real := R.Args ("nan") (1);
      begin
         Joins;
         for Day of Days loop
            for Base of Bases loop
               declare
                  Lo : constant Real := Day (1); Hi : constant Real := Day (2);
                  Next : constant Real := Day (3);
                  Mean : constant Real := 0.5 * Lo + 0.5 * Hi;
                  Bound : constant Real := 16.0 * Eps * (abs Lo + abs Hi + abs Base + abs Next);
               begin
                  Assert (abs (D.Hdd_Mean (Lo, Hi, Base).Value -
                    D.Cdd_Mean (Lo, Hi, Base).Value - (Base - Mean)) <= Bound, "mean identity");
                  Assert (abs (D.Hdd_Met_Office (Lo, Hi, Base).Value -
                    D.Cdd_Met_Office (Lo, Hi, Base).Value - (Base - Mean)) <= Bound, "Met identity");
                  Assert (D.Hdd_Met_Office (Lo, Hi, Base).Value >=
                    D.Hdd_Mean (Lo, Hi, Base).Value, "Met exceeds mean");
                  Assert (abs (D.Hdd_Single_Triangle (Lo, Hi, Base).Value -
                    D.Cdd_Single_Triangle (Lo, Hi, Base).Value - (Base - Mean)) <= Bound, "triangle identity");
                  Assert (abs (D.Hdd_Double_Triangle (Lo, Hi, Next, Base).Value -
                    D.Cdd_Double_Triangle (Lo, Hi, Next, Base).Value -
                    (Base - (0.5 * Mean + 0.5 * (0.5 * Next + 0.5 * Hi)))) <= Bound, "double identity");
               end;
            end loop;
         end loop;
         for I in X'Range loop
            Y (I - 10) := Real (Long_Float'(0.3)) * H.Powf (X (I), Real (Long_Float'(0.6)));
            Doubled (I - 10) := 2.0 * Y (I - 10);
         end loop;
         Fit := F.Power_Law_Fit (X, Y); Scaled := F.Power_Law_Fit (X, Doubled);
         Assert (Fit.Error.Kind = Ok and Scaled.Error.Kind = Ok, "fit succeeds");
         Assert (abs (Fit.Value.C - 0.3) <= 64.0 * Eps and
           abs (Fit.Value.N - 0.6) <= 64.0 * Eps and
           abs (Fit.Value.R_Squared - 1.0) <= 64.0 * Eps, "exact power law");
         Assert (abs (Scaled.Value.C - 2.0 * Fit.Value.C) <= 64.0 * Eps and
           abs (Scaled.Value.N - Fit.Value.N) <= 64.0 * Eps, "flow scaling");
         for I in Reversed'Range loop Reversed (I) := Y (-2 - I); end loop;
         X := [50.0, 40.0, 30.0, 20.0, 10.0]; Back := F.Power_Law_Fit (X, Reversed);
         Assert (abs (Back.Value.C - Fit.Value.C) <= 64.0 * Eps and
           abs (Back.Value.N - Fit.Value.N) <= 64.0 * Eps and
           abs (Back.Value.R_Squared - Fit.Value.R_Squared) <= 64.0 * Eps, "reverse order");
         for Kind in Degree_Day_Kind loop
            for I in T'Range loop
               T (I) := Real (I - 6);
               Energy (I) := 3.0 + 2.0 * Real'Max (0.0,
                 (if Kind = Heating then 15.0 - T (I) else T (I) - 15.0));
            end loop;
            Line := F.Degree_Day_Regression (T, Energy, 15.0, Kind);
            Search := F.Variable_Base_Fit (T, Energy, Kind, 5.0, 25.0, 40);
            Assert (Line.Error.Kind = Ok and Search.Error.Kind = Ok, "regression succeeds");
            Assert (abs (Line.Value (1) - 3.0) <= 0.0001 and
              abs (Line.Value (2) - 2.0) <= 0.0001 and abs (Line.Value (3) - 1.0) <= 0.0001, "line recovery");
            Assert (abs (Search.Value (1) - 15.0) <= 0.5 and
              abs (Search.Value (3) - 2.0) <= 0.1 and abs (Search.Value (4) - 1.0) <= 0.001, "base recovery");
         end loop;
         Assert (D.Hdd_Mean (Nan, Nan, Nan).Error.Name.all = "t_min", "first input");
         Assert (D.Cdd_Mean (1.0, Nan, Nan).Error.Name.all = "t_max", "maximum first");
         Assert (D.Hdd_Met_Office (3.0, 2.0, Nan).Error.Name.all = "t_max", "order first");
         Assert (D.Hdd_Double_Triangle (0.0, 2.0, 3.0, Nan).Error.Name.all = "t_min_next", "next first");
      end Properties;
   end Checks;
   package Narrow is new Checks (Float, F32_Daily_Fit.Daily, F32_Daily_Fit.Fit);
   package Wide is new Checks (Long_Float, F64_Daily_Fit.Daily, F64_Daily_Fit.Fit);
   procedure Replay is
   begin
      Narrow.Replay;
      Wide.Replay;
   end Replay;
   procedure Properties is
      package D32 renames F32_Daily_Fit.Daily;
      package D64 renames F64_Daily_Fit.Daily;
      A : constant F32_Daily_Fit.Fit.Fit_Result :=
        F32_Daily_Fit.Fit.Power_Law_Fit ([4.0, 16.0, 64.0], [4.0, 8.0, 16.0]);
      B : constant F64_Daily_Fit.Fit.Fit_Result :=
        F64_Daily_Fit.Fit.Power_Law_Fit ([4.0, 16.0, 64.0], [4.0, 8.0, 16.0]);
   begin
      Assert (abs (Long_Float (D32.Hdd_Met_Office (-3.5, 9.25, 15.5).Value) -
        D64.Hdd_Met_Office (-3.5, 9.25, 15.5).Value) <= 0.0001, "daily precision agreement");
      Assert (A.Error.Kind = Ok and then B.Error.Kind = Ok and then
        abs (Long_Float (A.Value.C) - B.Value.C) <= 0.0001 * abs B.Value.C and then
        abs (Long_Float (A.Value.N) - B.Value.N) <= 0.0001 * abs B.Value.N and then
        abs (Long_Float (A.Value.R_Squared) - B.Value.R_Squared) <= 0.0001, "fit precision agreement");
      Narrow.Properties;
      Wide.Properties;
   end Properties;
end Daily_Fit_Tests;
