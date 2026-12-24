with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Energy_Basic.F64_Balance;
with Ricemath_Energy_Basic.F32_Balance;
with Ricemath_Energy_Basic.Notes;
with Uncertain_Example;

package body Uncertain_Tests with SPARK_Mode => Off is  --  Test code uses floats.

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   use type Ricemath_Energy_Basic.Notes.Note_Kind;

   package B renames F64_Balance;

   type Triple is array (1 .. 3) of Long_Float;

   --  The three numbers of a comma list.
   function Parse (Text : String) return Triple is
      Out_V : Triple;
      First : Positive := Text'First;
      Comma : Natural;
   begin
      for I in 1 .. 3 loop
         Comma := Ada.Strings.Fixed.Index (Text (First .. Text'Last), ",");
         if Comma = 0 then
            Comma := Text'Last + 1;
         end if;
         Out_V (I) := Long_Float'Value (Text (First .. Comma - 1));
         First := Comma + 1;
      end loop;
      return Out_V;
   end Parse;

   --  The tab-separated fields of a line.
   function Fields (Line : String) return Ada.Strings.Fixed.Search_Result_Vector
   is separate;

   function Close (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0e-12 + 1.0e-9 * abs Want);

   function Measure (V, S : Triple) return B.U.Measured_Result is
   begin
      return
        B.Balance_Point
          ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)));
   end Measure;

end Uncertain_Tests;
