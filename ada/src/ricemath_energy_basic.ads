--  Basic building energy functions. Part 1: the version, the error values
--  and the shared kinds. An error is a value, not an exception.

package Ricemath_Energy_Basic
  with SPARK_Mode => Off  --  Error texts use unconstrained strings.
is

   Version : constant String := "0.1.1";

   type Text is not null access constant String;

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   --  The result of a check. Only Invalid_Input has a name.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;
         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   --  The text of the Rust Display of the error.
   function Message (E : Error) return String;

   type Batch_Status is (Batch_Ok, Length_Mismatch);

   --  A slice has the wrong length.
   type Batch_Error (Kind : Batch_Status := Batch_Ok) is record
      case Kind is
         when Batch_Ok =>
            null;
         when Length_Mismatch =>
            Slice_Name : Text;
            Expected   : Natural;
            Got        : Natural;
      end case;
   end record;

   function Message (E : Batch_Error) return String;

   type Degree_Day_Kind is (Heating, Cooling);

   type Daily_Method is (Mean, Met_Office, Single_Sine);

end Ricemath_Energy_Basic;
