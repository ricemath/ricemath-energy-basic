with Ricemath_Energy_Basic.F64_Balance;
with Ricemath_Energy_Basic.Notes;

package body Uncertain_Example is

   package B renames Ricemath_Energy_Basic.F64_Balance;
   use B;

   function Plain_Text return String is
      --  Unqualified plain literals resolve to the plain overload.
      R : constant Result := Balance_Point (21.0, 600.0, 200.0);
   begin
      return Long_Float'Image (R.Value);
   end Plain_Text;

   function Measured_Text return String is
      R : constant U.Measured_Result :=
        Balance_Point
          ((Value => 21.0, Std_Dev => 0.0021),
           (Value => 600.0, Std_Dev => 0.06),
           (Value => 200.0, Std_Dev => 0.02));
   begin
      return
        Long_Float'Image (R.Value) & " +/- " & Long_Float'Image (R.Std_Dev) &
        " " & Ricemath_Energy_Basic.Notes.Image (R.Note);
   end Measured_Text;

end Uncertain_Example;
