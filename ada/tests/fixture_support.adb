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

   function Parse (Text : String) return Table is
      T : Table;
      Line : Positive := 1;
      Lines : Strings.Vector := Split (Text, LF);
   begin
      if Text'Length > 0 and then Text (Text'Last) = LF then
         Lines.Delete_Last;
      end if;
      for Raw of Lines loop
         declare
            S : constant String := Raw (Raw'First ..
              (if Raw'Length > 0 and then Raw (Raw'Last) = CR
               then Raw'Last - 1 else Raw'Last));
            Parts : constant Strings.Vector := Split (S, HT);
         begin
            if S'Length > 0 and then S (S'First) = '#' then
               null;
            elsif T.Columns.Is_Empty and then S'Length > 0 then
               T.Columns := Parts;
            elsif T.Columns.Is_Empty or else Parts.Length /= T.Columns.Length then
               raise Fixture_Error with "fixture line" & Line'Image & ": bad fields";
            else
               T.Rows.Append (Row'(Parts, Line));
            end if;
         end;
         Line := Line + 1;
      end loop;
      if T.Columns.Is_Empty then
         raise Fixture_Error with "fixture line" & Line'Image & ": no header";
      end if;
      return T;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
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

   generic
      type Real is digits <>;
   function Scalar (Text : String) return Real;

   function Scalar (Text : String) return Real is
      use type Interfaces.Unsigned_64;
      use type System.Bit_Order;
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8 with Pack;
      function Decode is new Ada.Unchecked_Conversion (Bytes, Real);
      Data : Bytes;
      Bits : Interfaces.Unsigned_64;
   begin
      if Text /= "nan" and Text /= "inf" and Text /= "-inf" then
         return Real (Long_Float'Value (Text));
      end if;
      --  Decode IEEE special values without a checked numeric conversion.
      Bits := (if Real'Size = 32 then
                 (if Text = "nan" then 16#7FC0_0000#
                  elsif Text = "inf" then 16#7F80_0000# else 16#FF80_0000#)
               else (if Text = "nan" then 16#7FF8_0000_0000_0000#
                  elsif Text = "inf" then 16#7FF0_0000_0000_0000#
                  else 16#FFF0_0000_0000_0000#));
      for I in Data'Range loop
         Data (I) := Interfaces.Unsigned_8 (Interfaces.Shift_Right (Bits,
           (if System.Default_Bit_Order = System.Low_Order_First
            then (I - 1) * 8 else (Data'Last - I) * 8)) and 16#FF#);
      end loop;
      return Decode (Data);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Scalar;

   function Read_Number is new Scalar (Long_Float);
   function Number (Text : String) return Long_Float renames Read_Number;

   package body Reals is
      package Helpers is new Ricemath_Energy_Basic.Generic_Float_Helpers (Real);
      use Ricemath_Energy_Basic;
      function Convert is new Scalar (Real);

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
