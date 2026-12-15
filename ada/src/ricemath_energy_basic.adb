with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Energy_Basic
  with SPARK_Mode => Off  --  Text building uses unconstrained strings.
is

   --  Elementary functions and rounded arithmetic are outside SPARK.
   package body Generic_Float_Helpers is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Sqrt (V : Real) return Real is (Math.Sqrt (V));
      function Powf (V, P : Real) return Real is (Math."**" (V, P));
      function Exp (V : Real) return Real is (Math.Exp (V));
      function Ln (V : Real) return Real is (Math.Log (V));
      function Sin (V : Real) return Real is (Math.Sin (V));
      function Cos (V : Real) return Real is (Math.Cos (V));
      function Asin (V : Real) return Real is (Math.Arcsin (V));

      function Cbrt (V : Real) return Real is
         Third_64 : constant Long_Float := 1.0 / 3.0;
      begin
         if V = 0.0 then
            return V;
         end if;
         return Real'Copy_Sign (Math."**" (abs V, Real (Third_64)), V);
      end Cbrt;

      function Exp_M1 (V : Real) return Real is
         Term : Real := V;
         Sum : Real := V;
      begin
         if abs V > 0.5 then
            return Math.Exp (V) - 1.0;
         end if;
         for N in 2 .. 64 loop
            Term := Term * (V / Real (N));
            exit when Sum + Term = Sum;
            Sum := Sum + Term;
         end loop;
         return Sum;
      end Exp_M1;

      function Ln_1p (V : Real) return Real is
         U : constant Real := 1.0 + V;
      begin
         if U = 1.0 then
            return V;
         elsif abs V < 0.5 then
            return Math.Log (U) * (V / (U - 1.0));
         end if;
         return Math.Log (U);
      end Ln_1p;
   end Generic_Float_Helpers;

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
