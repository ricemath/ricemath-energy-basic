with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Energy_Basic.Whole_Task;

package body Heating_Tests with SPARK_Mode => Off is
   --  Tests compare rounded arithmetic with generated data.
   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   package W is new Whole_Task (Long_Float);
   package S is new Whole_Task (Float);

   procedure Replay is
      Mean : constant W.Months :=
        [0.5, 1.5, 5.0, 9.0, 14.0, 17.0, 19.0, 18.5, 14.5, 9.5, 4.5, 1.5];
      Boiler : constant W.Year_Result :=
        W.Heating_Energy_Year (Mean, [others => 3.0], False,
                               20.0, 500.0, 200.0, 0.9);
      Pump : constant W.Year_Result :=
        W.Heating_Energy_Year ([others => 5.0], [others => 2.0], True,
                               20.0, 0.0, 150.0, 3.0);
      Pair : constant W.Energy_Result :=
        W.Heating_Energy_From_Degree_Days (2000.0, 200.0, 0.8);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
      Inf : Long_Float := Long_Float'Last;
      Bad_Means : W.Months := Mean;

      function Field (Line : String; N : Positive) return String is
         use Ada.Strings.Fixed;
         First : Positive := Line'First;
         Last : Natural;
      begin
         for I in 1 .. N - 1 loop
            First := Index (Line, "" & Ada.Characters.Latin_1.HT, First) + 1;
         end loop;
         Last := Index (Line, "" & Ada.Characters.Latin_1.HT, First);
         return Line (First .. (if Last = 0 then Line'Last else Last - 1));
      end Field;

      function Value (Y : W.Year_Result; Name : String) return Long_Float is
      begin
         if Name = "base_temperature" then
            return Y.Value.Base_Temperature;
         elsif Name = "degree_days_year" then
            return Y.Value.Degree_Days_Year;
         elsif Name = "energy_kwh_year" then
            return Y.Value.Energy_Kwh_Year;
         elsif Name = "heat_kwh_year" then
            return Y.Value.Heat_Kwh_Year;
         elsif Name = "mean_power_w" then
            return Y.Value.Mean_Power_W;
         elsif Name'Length > 18 and then Name (Name'First .. Name'First + 17) = "energy_kwh_months_" then
            return Y.Value.Energy_Kwh_Months (Integer'Value (Name (Name'First + 18 .. Name'Last)));
         else
            return Y.Value.Degree_Days (Integer'Value (Name (Name'First + 12 .. Name'Last)));
         end if;
      end Value;
   begin
      Assert (Boiler.Error.Kind = Ok and Pump.Error.Kind = Ok
              and Pair.Error.Kind = Ok, "valid heating examples");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/whole_task.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Field (Line, 1) /= "heating_energy_from_degree_days_u"
            then
               declare
                  Name : constant String := Field (Line, 3);
                  Want : constant Long_Float := Long_Float'Value (Field (Line, 4));
                  Got : constant Long_Float :=
                    (if Field (Line, 1) = "heating_energy_year" then
                       Value ((if Field (Line, 2) = "house_boiler" then Boiler else Pump), Name)
                     elsif Name = "heat_kwh" then Pair.Heat_Kwh else Pair.Energy_Kwh);
               begin
                  Assert (abs (Got - Want) <= 1.0E7 * Long_Float'Model_Epsilon
                          * abs Want, Name);
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 60, "all generated heating fields replayed");
      Inf := Inf * Inf;
      Bad_Means (12) := Inf;
      declare
         Bad : constant W.Year_Result := W.Heating_Energy_Year
           (Bad_Means, [others => 0.0], False, 20.0, -1.0, 0.0, 0.0);
         Single : constant S.Year_Result := S.Heating_Energy_Year
           ([others => 5.0], [others => 2.0], True, 20.0, 0.0, 150.0, 3.0);
      begin
         Assert (Bad.Error.Kind = Invalid_Input
                 and then Bad.Error.Name.all = "mean_temperatures"
                 and then Bad.Error.Reason.all = "month 12 must be finite",
                 "array validation precedes scalar validation");
         Assert (Bad.Value.Energy_Kwh_Year = 0.0, "zero output on error");
         Assert (Single.Error.Kind = Ok and then
                 abs (Long_Float (Single.Value.Energy_Kwh_Year)
                 - Pump.Value.Energy_Kwh_Year) <= 64.0 * Long_Float (Float'Model_Epsilon)
                 * Pump.Value.Energy_Kwh_Year, "Float generic instance");
      end;
      Assert (W.Heating_Energy_From_Degree_Days (Inf, -1.0, 0.0)
              .Error.Name.all = "ua", "ua checked first");
      Assert (W.Heating_Energy_From_Degree_Days (Long_Float'Last, 2.0, 1.0)
              .Error.Kind = No_Value, "heat overflow");
      Assert (W.Heating_Energy_Year (Mean, [others => 0.0], False,
              20.0, 0.0, 200.0, 1.0).Error.Name.all = "daily_sigmas", "sigma");
      Assert (W.Heating_Energy_Year (Mean, [others => 3.0], False,
              20.0, -1.0, 200.0, 1.0).Error.Name.all = "gains", "negative gains");
      Assert (W.Heating_Energy_Year (Mean, [others => 3.0], False,
              20.0, 0.0, 0.0, 1.0).Error.Name.all = "ua", "zero ua");
      Assert (W.Heating_Energy_From_Degree_Days (-1.0, 200.0, 0.0)
              .Error.Name.all = "degree_days_year", "degree days before efficiency");
      Assert (W.Heating_Energy_From_Degree_Days (0.0, 0.0, 1.0)
              .Energy_Kwh = 0.0, "zero heat loss");
      Assert (W.Heating_Energy_From_Degree_Days (1.0, 1.0, 0.0)
              .Error.Name.all = "efficiency", "efficiency");
   end Replay;
end Heating_Tests;
