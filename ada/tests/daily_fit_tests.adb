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
   use AUnit.Assertions; use Ricemath_Energy_Basic;
   generic
      type Real is digits <>; with package D is new Generic_Daily (Real); with package F is new Generic_Fit (Real);
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package R is new Fixture_Support.Reals (Real);
      Current : Natural := 1;
      Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
        ("hdd_mean;cdd_mean;hdd_met_office;cdd_met_office;power_law_fit;hdd_single_triangle;cdd_single_triangle;hdd_double_triangle;cdd_double_triangle;degree_day_regression;variable_base_fit", ';');
      T : constant Fixture_Support.Table := Fixture_Support.Read ("tests/fixtures/values" &
         (if Real'Size = 32 then "_f32" else "") & ".tsv");
      function Arr (V : R.Numbers.Vector) return F.Real_Array is
         A : F.Real_Array (1 .. Natural (V.Length));
      begin for I in A'Range loop A (I) := V (I); end loop; return A;
      end Arr;
      type Method is access function (Lo, Hi, Base : Real) return D.Result;
      Methods : constant array (1 .. 7) of Method := [D.Hdd_Mean'Access, D.Cdd_Mean'Access, D.Hdd_Met_Office'Access,
         D.Cdd_Met_Office'Access, null, D.Hdd_Single_Triangle'Access, D.Cdd_Single_Triangle'Access];
      function Evaluate (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector) return R.Result is
         V : D.Result;
      begin if Current = 5 then
            declare Fit : constant F.Fit_Result := F.Power_Law_Fit (Arr (L (1)), Arr (L (2)));
            begin return ((if Variant = "c" then Fit.Value.C elsif Variant = "n" then Fit.Value.N
                        else Fit.Value.R_Squared), Fit.Error); end;
         end if;
         if Current >= 10 then
            declare Kind : constant Degree_Day_Kind := (if Variant (Variant'First) = 'h' then Heating else Cooling);
               Fit : constant F.Vector_Result :=
                 (if Current = 10 then F.Degree_Day_Regression (Arr (L (1)), Arr (L (2)), A (1), Kind)
                  else F.Variable_Base_Fit (Arr (L (1)), Arr (L (2)), Kind, A (1), A (2), Natural (Real'(A (3)))));
            begin return (Fit.Value (Integer'Value (Variant (Variant'Last .. Variant'Last))), Fit.Error); end;
         end if;
         V := (if Current = 8 then D.Hdd_Double_Triangle (A (1), A (2), A (3), A (4))
               elsif Current = 9 then D.Cdd_Double_Triangle (A (1), A (2), A (3), A (4))
               else Methods (Current) (A (1), A (2), A (3))); return (V.Value, V.Error);
      end Evaluate;
      --  Normalize vector fixtures in memory for the shared scalar replay.
      procedure Extra (Stem : String) is
         use Fixture_Support;
         File : Ada.Text_IO.File_Type;
         Rows : Table := (Columns => T.Columns, Rows => <>);
         Count : Natural := 0;
         Status : constant Positive := (if Stem = "triangle" then 3 else 6);
         function Semis (S : String) return String is
           (Ada.Strings.Fixed.Translate (S, Ada.Strings.Maps.To_Mapping (",", ";")));
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" & Stem &
           (if Real'Size = 32 then "_f32" else "") & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               P : constant Strings.Vector := Split (Line, Ada.Characters.Latin_1.HT);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  Count := Count + 1;
                  for I in 1 .. (if P (Status) /= "ok" or Stem = "triangle" then 1
                    elsif P (1) = "degree_day_regression" then 3 else 4) loop
                     declare
                        Item : Row := (Fields => <>, Line => Count);
                        procedure Add (S : String) is
                        begin Item.Fields.Append (S); end Add;
                        function Component (Offset : Positive) return String is
                          (if P (Status) = "ok" then Split (P (Status + Offset), ',') (I) else "-");
                        function List (J : Positive) return String is
                          (if P (J) = "" then "()" else Semis (P (J)));
                     begin
                        Add (P (1)); Add ((if Stem = "triangle" then "-" else P (2) & I'Image));
                        Add (Semis (P (if Stem = "triangle" then 2 else 3)));
                        Add ((if Stem = "triangle" then "-" else List (4) & "|" & List (5)));
                        Add ((if P (Status) = "ok" then "-" elsif P (Status) = "NoValue" then "NoValue"
                              else "InvalidInput:" & String'(P (Status))));
                        Add (Component (1)); Add (Component (3)); Add (P (Status + 2)); Add (Component (4));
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
         Assert (Count = (if Stem = "triangle" then 232 elsif Real'Size = 32 then 66 else 74), "extra row count");
         end loop;
      end Extra;
      procedure Replay is
      begin for I in 1 .. 5 loop
         Current := I;
         Assert (R.Replay (T, Names (I), Evaluate'Access) = (if I = 5 then 27 else 78), "main fixture count");
      end loop;
      Extra ("triangle"); Extra ("variable_base");
      end Replay;
      procedure Properties is
         package H is new Generic_Float_Helpers (Real);
         type Values is array (Positive range <>) of Real;
         Lo : constant Values := [-12.0, 2.0, 12.0, 15.0, 17.0];
         Hi : constant Values := [-1.0, 21.0, 19.0, 29.0, 40.0];
         Dp : F.Real_Array (1 .. 5) := [10.0, 20.0, 30.0, 40.0, 50.0];
         Q, Twice, Rev : F.Real_Array (Dp'Range);
         Fit, Scaled, Back : F.Fit_Result;
         Tol : constant Real := (if Real'Size = 32 then 1.0E-4 else 1.0E-12);
      begin
         for I in Lo'Range loop
            for B of Values'[0.0, 15.5, 18.0, 23.0] loop
               for J in 0 .. 1 loop
                  declare
                     Heat : constant D.Result := (if J = 0 then D.Hdd_Mean (Lo (I), Hi (I), B)
                       else D.Hdd_Met_Office (Lo (I), Hi (I), B));
                     Cool : constant D.Result := (if J = 0 then D.Cdd_Mean (Lo (I), Hi (I), B)
                       else D.Cdd_Met_Office (Lo (I), Hi (I), B));
                  begin
                     Assert (abs (Heat.Value - Cool.Value - (B - (0.5 * Lo (I) + 0.5 * Hi (I))))
                       <= 4.0 * H.Epsilon * (abs Lo (I) + abs Hi (I) + abs B), "daily identity");
                  end;
               end loop;
            end loop;
         end loop;
         for B of Values'[0.0, 5.0, 25.0, 30.0] loop
            Assert (D.Hdd_Met_Office (5.0, 25.0, B).Value = D.Hdd_Mean (5.0, 25.0, B).Value
              and D.Cdd_Met_Office (5.0, 25.0, B).Value = D.Cdd_Mean (5.0, 25.0, B).Value, "outside base");
         end loop;
         for B of Values'[8.0, 15.0, 22.0] loop
            Assert (D.Hdd_Met_Office (5.0, 25.0, B).Value >= D.Hdd_Mean (5.0, 25.0, B).Value, "inside base");
         end loop;
         for B of Values'[4.0, 13.0, 22.0] loop
            for J in 3 .. 4 loop
               declare
                  Delta_B : constant Real := (if Real'Size = 32 then 1.0E-4 else 1.0E-9);
               begin
                  Assert (abs (Methods (J) (4.0, 22.0, B - Delta_B).Value -
                    Methods (J) (4.0, 22.0, B + Delta_B).Value) <= 4.0 * Delta_B, "Met Office joins");
               end;
            end loop;
         end loop;
         for Kind in Degree_Day_Kind loop
            declare
               T, E : F.Real_Array (1 .. 41);
               V, Found : F.Vector_Result;
            begin
               for I in T'Range loop
                  T (I) := Real (I - 6);
                  E (I) := 3.0 + 2.0 * Real'Max (0.0,
                    (if Kind = Heating then 15.0 - T (I) else T (I) - 15.0));
               end loop;
               V := F.Degree_Day_Regression (T, E, 15.0, Kind);
               Found := F.Variable_Base_Fit (T, E, Kind, 5.0, 25.0, 40);
               Assert (V.Error.Kind = Ok and Found.Error.Kind = Ok, "regression success");
               Assert (abs (V.Value (1) - 3.0) <= Tol and abs (V.Value (2) - 2.0) <= Tol and
                 abs (V.Value (3) - 1.0) <= Tol, "regression law");
               Assert (abs (Found.Value (1) - 15.0) <= 0.5 and
                 abs (Found.Value (3) - 2.0) <= 0.1 and abs (Found.Value (4) - 1.0) <= 0.001, "base search");
            end;
         end loop;
         for I in Dp'Range loop
            Q (I) := Real (Long_Float'(0.3)) * H.Powf (Dp (I), Real (Long_Float'(0.6)));
            Twice (I) := 2.0 * Q (I);
         end loop;
         Fit := F.Power_Law_Fit (Dp, Q); Scaled := F.Power_Law_Fit (Dp, Twice);
         for I in Dp'Range loop Rev (I) := Q (6 - I); end loop;
         Dp := [50.0, 40.0, 30.0, 20.0, 10.0]; Back := F.Power_Law_Fit (Dp, Rev);
         Assert (Fit.Error.Kind = Ok and Scaled.Error.Kind = Ok and Back.Error.Kind = Ok, "fit success");
         Assert (abs (Fit.Value.C - Real (Long_Float'(0.3))) <= Tol and
           abs (Fit.Value.N - Real (Long_Float'(0.6))) <= Tol and abs (Fit.Value.R_Squared - 1.0) <= Tol, "exact law");
         Assert (abs (Scaled.Value.C - 2.0 * Fit.Value.C) <= Tol and
           abs (Scaled.Value.N - Fit.Value.N) <= Tol and abs (Back.Value.C - Fit.Value.C) <= Tol and
           abs (Back.Value.N - Fit.Value.N) <= Tol and abs (Back.Value.R_Squared - Fit.Value.R_Squared) <= Tol, "fit invariance");
      end Properties;
   end Checks;
   package Narrow is new Checks (Float, F32_Daily_Fit.Daily, F32_Daily_Fit.Fit);
   package Wide is new Checks (Long_Float, F64_Daily_Fit.Daily, F64_Daily_Fit.Fit);
   procedure Replay is
   begin Narrow.Replay; Wide.Replay;
   end Replay;
   procedure Properties is
      package N renames F32_Daily_Fit;
      package W renames F64_Daily_Fit;
      P : constant W.Fit.Real_Array := [10.0, 20.0, 30.0, 40.0, 50.0];
      Q : W.Fit.Real_Array (P'Range);
      P32, Q32 : N.Fit.Real_Array (P'Range);
      package H is new Generic_Float_Helpers (Long_Float);
   begin
      Narrow.Properties; Wide.Properties;
      for I in P'Range loop
         Q (I) := 0.3 * H.Powf (P (I), 0.6); P32 (I) := Float (P (I)); Q32 (I) := Float (Q (I));
      end loop;
      declare
         A : constant N.Fit.Fit_Result := N.Fit.Power_Law_Fit (P32, Q32);
         B : constant W.Fit.Fit_Result := W.Fit.Power_Law_Fit (P, Q);
      begin
         Assert (abs (Long_Float (A.Value.C) - B.Value.C) <= 1.0E-4 * abs B.Value.C and
           abs (Long_Float (A.Value.N) - B.Value.N) <= 1.0E-4 * abs B.Value.N and
           abs (Long_Float (A.Value.R_Squared) - B.Value.R_Squared) <= 1.0E-4 * abs B.Value.R_Squared,
           "fit Float agrees with Long_Float");
      end;
      for I in 1 .. 3 loop
         declare
            Lo : constant Long_Float := (if I = 1 then -3.5 elsif I = 2 then 10.0 else 14.0);
            Hi : constant Long_Float := (if I = 1 then 9.25 elsif I = 2 then 18.0 else 30.0);
            Base : constant Long_Float := (if I = 3 then 18.0 else 15.5);
         begin
            Assert (abs (Long_Float (N.Daily.Hdd_Met_Office (Float (Lo), Float (Hi), Float (Base)).Value) -
              W.Daily.Hdd_Met_Office (Lo, Hi, Base).Value) <= 8.0 * 2.0**(-23) * (abs Lo + abs Hi + abs Base),
              "daily Float agrees with Long_Float");
         end;
      end loop;
   end Properties;
end Daily_Fit_Tests;
