--  Notes of an uncertain result and the exception for an unavailable value.

package Ricemath_Energy_Basic.Notes
  with SPARK_Mode => Off  --  Notes hold a name text.
is

   type Note_Kind is (None, Near_Limit, Unavailable);

   type Name_Access is access constant String;

   --  Kind None means nothing to report. Input is the one-based position of
   --  the input that a note names, or 0 when no input is named.
   type Note is record
      Kind   : Note_Kind := None;
      Input  : Natural := 0;
      Name   : Name_Access := null;
      Reason : Name_Access := null;
   end record;

   --  Raised when a value or deviation of an unavailable output is read.
   Unavailable_Value : exception;

   --  The text of a note: empty for None.
   function Image (N : Note) return String;

end Ricemath_Energy_Basic.Notes;
