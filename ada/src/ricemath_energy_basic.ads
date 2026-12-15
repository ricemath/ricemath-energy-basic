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

   --  Elementary functions use the Ada runtime. Arithmetic stays in Real.
   generic
      type Real is digits <>;
   package Generic_Float_Helpers is
      Zero : constant Real := 0.0;
      One : constant Real := 1.0;
      Two : constant Real := 2.0;
      Half : constant Real := 0.5;
      Epsilon : constant Real := Real'Model_Epsilon;
      Max : constant Real := Real'Last;
      Min_Positive : constant Real := Real'Model_Small;
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      Pi_64 : constant Long_Float := 3.141592653589793;
      Pi : constant Real := Real (Pi_64);
      function From_F64 (V : Long_Float) return Real is (Real (V));
      function To_F64 (V : Real) return Long_Float is (Long_Float (V));
      function Is_Nan (V : Real) return Boolean is (V /= V);
      function Is_Finite (V : Real) return Boolean is
        (V >= Real'First and then V <= Real'Last);
      function Sqrt (V : Real) return Real;
      function Cbrt (V : Real) return Real;
      function Powf (V, P : Real) return Real;
      function Exp (V : Real) return Real;
      function Exp_M1 (V : Real) return Real;
      function Ln (V : Real) return Real;
      function Ln_1p (V : Real) return Real;
      function Sin (V : Real) return Real;
      function Cos (V : Real) return Real;
      function Asin (V : Real) return Real;
   end Generic_Float_Helpers;

   package Float_Helpers is new Generic_Float_Helpers (Float);
   package Long_Float_Helpers is new Generic_Float_Helpers (Long_Float);

   --  The shared structs of the crate, generic over the float type.
   generic
      type Real is digits <>;
   package Generic_Kinds is

      --  A thermal network of two nodes (air and mass).
      type Two_Node is record
         C_Air      : Real;
         C_Mass     : Real;
         G_Air_Out  : Real;
         G_Air_Mass : Real;
         G_Mass_Out : Real;
      end record;

      --  The result of a power-law fit q = c dp^n.
      type Power_Law_Fit is record
         C         : Real;
         N         : Real;
         R_Squared : Real;
      end record;

   end Generic_Kinds;

   package Float_Kinds is new Generic_Kinds (Float);
   package Long_Float_Kinds is new Generic_Kinds (Long_Float);

end Ricemath_Energy_Basic;
