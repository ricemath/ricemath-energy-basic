package body Ricemath_Energy_Basic
  with SPARK_Mode => Off  --  Text building uses unconstrained strings.
is

   function Image (N : Natural) return String;

   function Image (N : Natural) return String is
      Raw : constant String := Natural'Image (N);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;

         when No_Value      =>
            return "no value: " & E.No_Value_Reason.all;
      end case;
   end Message;

   function Message (E : Batch_Error) return String is
   begin
      case E.Kind is
         when Batch_Ok        =>
            return "";

         when Length_Mismatch =>
            return
              "slice "
              & E.Slice_Name.all
              & " has length "
              & Image (E.Got)
              & ", expected "
              & Image (E.Expected);
      end case;
   end Message;

end Ricemath_Energy_Basic;
