with Ada.Characters.Latin_1;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with System;
with Ada.Exceptions;

package body Fixture_Support is
   use Ada.Strings.Unbounded;
   use Ada.Characters.Latin_1;
   use type Ada.Containers.Count_Type;

   function Split (Text : String; Separator : Character) return Strings.Vector is
      Parts : Strings.Vector;
      Start : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Parts.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Parts.Append (Text (Start .. Text'Last));
      return Parts;
   end Split;

   procedure Add_Line (T : in out Table; Text : String; Line : Positive) is
      Last : constant Natural :=
        (if Text'Length > 0 and then Text (Text'Last) = CR
         then Text'Last - 1 else Text'Last);
      S : constant String := Text (Text'First .. Last);
      Parts : Strings.Vector;
   begin
      if S'Length > 0 and then S (S'First) = '#' then
         return;
      end if;
      Parts := Split (S, HT);
      if T.Columns.Is_Empty and then S'Length > 0 then
         T.Columns := Parts;
      elsif T.Columns.Is_Empty or else Parts.Length /= T.Columns.Length then
         raise Fixture_Error with "fixture line" & Line'Image & ": bad fields";
      else
         T.Rows.Append (Row'(Parts, Line));
      end if;
   end Add_Line;

   function Parse (Text : String) return Table is
      T : Table;
      Start : Positive := Text'First;
      Line : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = LF then
            Add_Line (T, Text (Start .. I - 1), Line);
            Start := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Add_Line (T, Text (Start .. Text'Last), Line);
      end if;
      if T.Columns.Is_Empty then
         raise Fixture_Error with "fixture line" & Line'Image & ": no header";
      end if;
      return T;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      T : Table;
      Line : Positive := 1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Add_Line (T, Ada.Text_IO.Get_Line (File), Line);
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      if T.Columns.Is_Empty then
         raise Fixture_Error with Path & ": no header at line 1";
      end if;
      return T;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Field (T : Table; R : Row; Name : String) return String is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return R.Fields (I);
         end if;
      end loop;
      raise Fixture_Error with "no column " & Name;
   end Field;

   function Number (Text : String) return Long_Float is
      function Decode is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
   begin
      if Text = "nan" then
         return Decode (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" then
         return Decode (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" then
         return Decode (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Number;

   package body Reals is
      package Helpers is new Ricemath_Energy_Basic.Generic_Float_Helpers (Real);
      use Ricemath_Energy_Basic;

      function Convert (Text : String) return Real is
         use type Interfaces.Unsigned_64;
         use type System.Bit_Order;
         V : constant Long_Float := Number (Text);
         type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8
           with Pack;
         function Decode is new Ada.Unchecked_Conversion (Bytes, Real);
         Data : Bytes;
         Bits : Interfaces.Unsigned_64;
         Shift : Natural;
      begin
         if Long_Float_Helpers.Is_Finite (V) then
            return Real (V);
         end if;
         if Real'Size = 32 then
            Bits := (if Text = "nan" then 16#7FC0_0000#
                     elsif Text = "inf" then 16#7F80_0000# else 16#FF80_0000#);
         else
            Bits := (if Text = "nan" then 16#7FF8_0000_0000_0000#
                     elsif Text = "inf" then 16#7FF0_0000_0000_0000#
                     else 16#FFF0_0000_0000_0000#);
         end if;
         for I in Data'Range loop
            Shift := (if System.Default_Bit_Order = System.Low_Order_First
                      then (I - 1) * 8 else (Data'Last - I) * 8);
            Data (I) := Interfaces.Unsigned_8
              (Interfaces.Shift_Right (Bits, Shift) and 16#FF#);
         end loop;
         return Decode (Data);
      end Convert;

      function Args (Text : String) return Numbers.Vector is
         Values : Numbers.Vector;
      begin
         if Text /= "-" then
            for Part of Split (Text, ';') loop
               Values.Append (Convert (Part));
            end loop;
         end if;
         return Values;
      end Args;

      function Slices (Text : String) return Lists.Vector is
         Values : Lists.Vector;
      begin
         if Text /= "-" then
            for Part of Split (Text, '|') loop
               Values.Append (Args ((if Part = "()" then "-" else Part)));
            end loop;
         end if;
         return Values;
      end Slices;

      procedure Check_Row
        (T : Table; R : Row; Got : Result; Stats : in out Report;
         Passed : out Boolean)
      is
         Want : constant String := Field (T, R, "error");
         Y : Long_Float;
         O, Unit, Bound, Units : Long_Float;
      begin
         if Want /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            Passed := (Want = "NoValue" and then Got.Error.Kind = No_Value)
              or else (Got.Error.Kind = Invalid_Input and then
                Want = "InvalidInput:" & Got.Error.Name.all);
            return;
         end if;
         Passed := Got.Error.Kind = Ok;
         if not Passed or else not Helpers.Is_Finite (Got.Value) then
            Passed := False;
            return;
         end if;
         Y := Long_Float (Got.Value);
         O := Number (Field (T, R, "o"));
         Unit := Long_Float (Helpers.Epsilon) * Number (Field (T, R, "scale"));
         Bound := Number (Field (T, R, "k")) * Unit;
         if Unit > 0.0 then
            Units := abs (Y - O) / Unit;
            if Long_Float_Helpers.Is_Finite (Units) then
               Stats.Worst := Long_Float'Max (Stats.Worst, Units);
            end if;
         end if;
         Passed := not Helpers.Is_Nan (Got.Value) and then abs (Y - O) <= Bound;
         if Field (T, R, "x") /= "-" then
            Stats.X_Rows := Stats.X_Rows + 1;
            declare
               X : constant Long_Float := Number (Field (T, R, "x"));
            begin
               Passed := Passed and then abs (Y - X) <= Bound + abs (X - O);
            end;
         end if;
      end Check_Row;

      function Replay
        (T : Table; Name : String;
         Evaluate : not null access function
           (Variant : String; A : Numbers.Vector; L : Lists.Vector) return Result)
         return Report
      is
         Stats : Report;
         Failures : Unbounded_String;
         Passed : Boolean;
      begin
         for R of T.Rows loop
            if Field (T, R, "function") = Name then
               Stats.Rows := Stats.Rows + 1;
               begin
                  Check_Row (T, R, Evaluate
                    (Field (T, R, "variant"), Args (Field (T, R, "args")),
                     Slices (Field (T, R, "list"))), Stats, Passed);
               exception
                  when E : Fixture_Error | Constraint_Error =>
                     raise Fixture_Error with "fixture line" & R.Line'Image
                       & ": " & Ada.Exceptions.Exception_Message (E);
               end;
               if not Passed then
                  Append (Failures, " line" & R.Line'Image);
               end if;
            end if;
         end loop;
         if Stats.Rows = 0 then
            raise Fixture_Error with "no rows of " & Name;
         elsif Length (Failures) > 0 then
            raise Fixture_Error with "failed rows:" & To_String (Failures);
         end if;
         return Stats;
      end Replay;
   end Reals;
end Fixture_Support;
