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
   procedure Check_Replay;
   procedure Check_Replay is
      package R is new Fixture_Support.Reals (Real);
      Current : Natural := 1;
      Names : constant Fixture_Support.Strings.Vector := Fixture_Support.Split
        ("hdd_mean;cdd_mean;hdd_met_office;cdd_met_office;power_law_fit", ';');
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
         V := (case Current is
           when 1 => D.Hdd_Mean (A (1), A (2), A (3)),
           when 2 => D.Cdd_Mean (A (1), A (2), A (3)),
           when 3 => D.Hdd_Met_Office (A (1), A (2), A (3)),
           when others => D.Cdd_Met_Office (A (1), A (2), A (3)));
         return (V.Value, V.Error);
      end Evaluate;
      --  Supplementary fixtures have no header and use vector-valued oracles.
      procedure Extra (Stem : String) is
         use Fixture_Support;
         File : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" & Stem &
           (if Real'Size = 32 then "_f32" else "") & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               P : constant Strings.Vector := Split (Line, Ada.Characters.Latin_1.HT);
               function Nums (S : String) return R.Numbers.Vector is
                 (R.Args (Ada.Strings.Fixed.Translate (S,
                   Ada.Strings.Maps.To_Mapping (",", ";"))));
               Got : F.Vector_Result;
               V : D.Result;
               Status : Natural;
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  Count := Count + 1;
                  if Stem = "triangle" then
                     declare
                        A : constant R.Numbers.Vector := Nums (P (2));
                     begin
                        if P (1) = "hdd_single_triangle" then
                           V := D.Hdd_Single_Triangle (A (1), A (2), A (3));
                        elsif P (1) = "cdd_single_triangle" then
                           V := D.Cdd_Single_Triangle (A (1), A (2), A (3));
                        elsif P (1) = "hdd_double_triangle" then
                           V := D.Hdd_Double_Triangle (A (1), A (2), A (3), A (4));
                        else
                           V := D.Cdd_Double_Triangle (A (1), A (2), A (3), A (4));
                        end if;
                        Got := (Value => [V.Value, 0.0, 0.0, 0.0], Error => V.Error);
                     end;
                     Status := 3;
                  else
                     declare
                        A : constant R.Numbers.Vector := Nums (P (3));
                        X : constant F.Real_Array := Arr (Nums (P (4)));
                        Y : constant F.Real_Array := Arr (Nums (P (5)));
                        K : constant Degree_Day_Kind :=
                          (if P (2) = "heating" then Heating else Cooling);
                     begin
                        Got := (if P (1) = "degree_day_regression" then
                          F.Degree_Day_Regression (X, Y, A (1), K) else
                          F.Variable_Base_Fit (X, Y, K, A (1), A (2), Natural (Real'(A (3)))));
                     end;
                     Status := 6;
                  end if;
                  if P (Status) = "ok" then
                     declare
                        O : constant R.Numbers.Vector := Nums (P (Status + 1));
                        K : constant Long_Float := Number (P (Status + 2));
                     begin
                        Assert (Got.Error.Kind = Ok, Line);
                        for I in 1 .. Natural (O.Length) loop
                           declare
                              Y : constant Long_Float := Long_Float (Got.Value (I));
                              Oracle : constant Long_Float := Number
                                (Split (P (Status + 1), ',') (I));
                              Scale : constant Long_Float := Number (Split (P (Status + 3), ',') (I));
                              Bound : constant Long_Float := K * Long_Float (Real'Model_Epsilon) * Scale;
                           begin
                              Assert (abs (Y - Oracle) <= Bound, Line & " value" & I'Image);
                              Assert (abs (Y - Number (Split (P (Status + 4), ',') (I))) <= Bound +
                                (if Stem = "triangle" then 1.0E-7 else 1.0E-6) * Scale,
                                Line & " route X");
                           end;
                        end loop;
                     end;
                  elsif P (Status) = "NoValue" then
                     Assert (Got.Error.Kind = No_Value, Line);
                  else
                     Assert (Got.Error.Kind = Invalid_Input and then
                       Got.Error.Name.all = P (Status), Line);
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = (if Stem = "triangle" then 232 else 74), Stem & " extra row count" & Count'Image);
      end Extra;
   begin
      for I in 1 .. 5 loop
         Current := I;
         Assert (R.Replay (T, Names (I), Evaluate'Access) =
           (if I = 5 then 27 else 78), "main fixture count");
      end loop;
      Extra ("triangle");
      Extra ("variable_base");
   end Check_Replay;
   procedure Replay is
      procedure Narrow is new Check_Replay
        (Float, F32_Daily_Fit.Daily, F32_Daily_Fit.Fit);
      procedure Wide is new Check_Replay
        (Long_Float, F64_Daily_Fit.Daily, F64_Daily_Fit.Fit);
   begin
      Narrow;
      Wide;
   end Replay;
   procedure Properties is
   begin
      null;
   end Properties;
end Daily_Fit_Tests;
