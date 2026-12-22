with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Energy_Basic.F32_Power_Law;
with Ricemath_Energy_Basic.F64_Power_Law;
with Ricemath_Energy_Basic.Generic_Power_Law;
package body Neutral_Level_Tests with SPARK_Mode => Off is
   --  Tests compare rounded floating-point values.
   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   generic
      type Real is digits <>;
      with package P is new Generic_Power_Law (Real);
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;
   package body Checks is
      package R is new Fixture_Support.Reals (Real);
      package D is new Fixture_Support.Reals (Long_Float);
      package H is new Generic_Float_Helpers (Real);
      function Bad (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then E.Name.all = Name);
      procedure Replay is
         File : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File,
           "tests/data/neutral_level" & (if Real'Size = 32 then "_f32" else "") & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     F : constant Fixture_Support.Strings.Vector :=
                       Fixture_Support.Split (Line, ASCII.HT);
                     A : constant R.Numbers.Vector := R.Args (F (2));
                     N : constant Natural := (Natural (A.Length) - 4) / 3;
                     Leaks : P.Leak_Array (1 .. N);
                     Out_Flows : P.Real_Array (1 .. N) := [others => 0.0];
                  begin
                     Count := Count + 1;
                     for I in Leaks'Range loop
                        Leaks (I) := (A (3 * I + 2), A (3 * I + 3), A (3 * I + 4));
                     end loop;
                     declare
                        Level : constant P.Result := P.Neutral_Level (Leaks, A (1), A (2), A (3), A (4));
                        Total : constant P.Result := P.Stack_Flows (Leaks, A (1), A (2), A (3), A (4), Out_Flows);
                        Status : constant String := F (3);
                     begin
                        if Status = "ok" then
                           Assert (Level.Error.Kind = Ok and Total.Error.Kind = Ok, Line);
                           declare
                              O : constant D.Numbers.Vector := D.Args (F (4));
                              K : constant D.Numbers.Vector := D.Args (F (5));
                              S : constant D.Numbers.Vector := D.Args (F (6));
                              X : constant D.Numbers.Vector := D.Args (F (7));
                              Sum, Bound : Long_Float := 0.0;
                           begin
                              for I in 1 .. N + 2 loop
                                 declare
                                    Y : constant Long_Float :=
                                      (if I = 1 then Long_Float (Level.Value)
                                       elsif I = 2 then Long_Float (Total.Value)
                                       else Long_Float (Out_Flows (I - 2)));
                                    B : constant Long_Float := K (I) * Long_Float (H.Epsilon) * S (I);
                                 begin
                                    Assert (abs (Y - O (I)) <= B, "Ada component" & I'Image & ": " & Line);
                                    Assert (abs (X (I) - O (I)) <= B, "route X: " & Line);
                                    if I > 2 then
                                       Sum := Sum + Y;
                                       Bound := Bound + B;
                                    end if;
                                 end;
                              end loop;
                              Assert (abs Sum <= Bound, "volume balance: " & Line);
                           end;
                        elsif Status = "NoValue" then
                           Assert (Level.Error.Kind = No_Value and Total.Error.Kind = No_Value, Line);
                        else
                           Assert (Bad (Level.Error, Status (Status'First + 13 .. Status'Last)) and then
                                   Bad (Total.Error, Status (Status'First + 13 .. Status'Last)), Line);
                        end if;
                     end;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = 17, "all neutral-level fixture rows");
      end Replay;
      procedure Properties is
         Leaks : constant P.Leak_Array (3 .. 4) := [(0.0, 1.0, 1.0), (4.0, 1.0, 1.0)];
         Flows : P.Real_Array (5 .. 7) := [others => 99.0];
         Short : P.Real_Array (1 .. 1) := [others => 99.0];
         Level : constant P.Result := P.Neutral_Level (Leaks, 1.0, 1.0, 2.0, 1.0);
         Total : constant P.Result := P.Stack_Flows (Leaks, 1.0, 1.0, 2.0, 1.0, Flows);
         Reverse_Flows : P.Real_Array (1 .. 2) := [others => 0.0];
         Reverse_Total : constant P.Result :=
           P.Stack_Flows (Leaks, 1.0, 1.0, 1.0, 2.0, Reverse_Flows);
         Overflow : constant P.Leak_Array :=
           [(0.0, H.Max, 1.0), (4.0, H.Max, 1.0)];
         Zero : constant P.Leak_Array := [(0.0, 0.0, 0.5), (4.0, 0.0, 0.5)];
      begin
         Assert (Level.Error.Kind = Ok and then abs (Level.Value - 2.0) <= 32.0 * H.Epsilon, "page level = 2");
         Assert (Total.Error.Kind = Ok and then abs (Total.Value - 1.0) <= 32.0 * H.Epsilon and then
                 abs (Flows (5) + 1.0) <= 32.0 * H.Epsilon and then
                 abs (Flows (6) - 1.0) <= 32.0 * H.Epsilon, "page inflow = 1, flows = -1, 1");
         Assert (Flows (7) = 99.0, "tail untouched");
         Assert (Reverse_Total.Error.Kind = Ok and then
                 Reverse_Flows (1) > 0.0 and then Reverse_Flows (2) < 0.0,
                 "reversed temperatures reverse flow direction");
         Assert (P.Neutral_Level (Overflow, 1.0, H.Max, 2.0, 1.0).Error.Kind = No_Value,
                 "flow overflow is No_Value");
         Assert (P.Stack_Flows (Leaks, 1.0, 1.0, 2.0, 2.0, Flows).Error.Kind = No_Value,
                 "equal temperatures have no unique level");
         Assert (abs (Flows (5) + 1.0) <= 32.0 * H.Epsilon and Flows (7) = 99.0,
                 "failed solve leaves output untouched");
         Assert (Bad (P.Stack_Flows (Leaks, 1.0, 1.0, 2.0, 1.0, Short).Error, "out"), "short buffer");
         Assert (Short (1) = 99.0, "invalid buffer untouched");
         Assert (Bad (P.Neutral_Level (Leaks, 0.0, 1.0, 2.0, 1.0).Error, "rho_out"), "invalid level");
         Assert (Bad (P.Stack_Flows (Leaks, 0.0, 1.0, 2.0, 1.0, Short).Error, "rho_out"), "inputs before buffer");
         Assert (P.Neutral_Level (Zero, 1.0, 1.0, 2.0, 1.0).Error.Kind = No_Value, "no active leak");
      end Properties;
   end Checks;
   package Narrow is new Checks (Float, F32_Power_Law.Power_Law);
   package Wide is new Checks (Long_Float, F64_Power_Law.Power_Law);
   procedure Replay is
   begin
      Narrow.Replay;
      Wide.Replay;
   end Replay;
   procedure Properties is
   begin
      Narrow.Properties;
      Wide.Properties;
   end Properties;
end Neutral_Level_Tests;
