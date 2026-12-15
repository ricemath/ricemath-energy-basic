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
               Fit : constant F.Vector_Result := (if Current = 10 then
                 F.Degree_Day_Regression (Arr (L (1)), Arr (L (2)), A (1), Kind) else
                 F.Variable_Base_Fit (Arr (L (1)), Arr (L (2)), Kind, A (1), A (2), Natural (Real'(A (3)))));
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
         end loop;
         Assert (Count = (if Stem = "triangle" then 232 elsif Real'Size = 32 then 66 else 74), "extra row count");
      end Extra;
      procedure Replay is
      begin for I in 1 .. 5 loop
         Current := I;
         Assert (R.Replay (T, Names (I), Evaluate'Access) = (if I = 5 then 27 else 78), "main fixture count");
      end loop;
      Extra ("triangle"); Extra ("variable_base");
      end Replay;
   end Checks;
   package Narrow is new Checks (Float, F32_Daily_Fit.Daily, F32_Daily_Fit.Fit);
   package Wide is new Checks (Long_Float, F64_Daily_Fit.Daily, F64_Daily_Fit.Fit);
   procedure Replay is
   begin Narrow.Replay; Wide.Replay;
   end Replay;
end Daily_Fit_Tests;
