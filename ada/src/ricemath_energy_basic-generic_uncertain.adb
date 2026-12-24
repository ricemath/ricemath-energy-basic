package body Ricemath_Energy_Basic.Generic_Uncertain
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);
   use Ricemath_Energy_Basic.Notes;

   Name_Std_Dev : aliased constant String := "std_dev";
   Name_Corr    : aliased constant String := "corr";
   Why_Std_Dev  : aliased constant String := "must be finite and at least 0";
   Why_Corr     : aliased constant String :=
     "must be empty or have one row and one column for each input";
   Why_Var      : aliased constant String :=
     "output uncertainty is not finite";

   function Checked_Value (R : Measured_Result) return Real is
   begin
      if R.Note.Kind = Unavailable then
         raise Unavailable_Value;
      end if;
      return R.Value;
   end Checked_Value;

   function Checked_Std_Dev (R : Measured_Result) return Real is
   begin
      if R.Note.Kind = Unavailable then
         raise Unavailable_Value;
      end if;
      return R.Std_Dev;
   end Checked_Std_Dev;

   function Propagate
     (Nominal          : Real;
      Nominal_Error    : Error;
      Values, Std_Devs : Real_Array;
      Grad             : Real_Array;
      Corr             : Real_Array;
      Limits           : Limit_Array;
      Names            : Name_Array) return Measured_Result
   is
      N      : constant Natural := Values'Length;
      Result : Measured_Result (N);
      Var    : Real := 0.0;
      Term   : Real;
   begin
      if Nominal_Error.Kind /= Ok then
         Result.Error := Nominal_Error;
         return Result;
      end if;
      for I in 1 .. N loop
         if not (H.Is_Finite (Std_Devs (I)) and then Std_Devs (I) >= 0.0) then
            Result.Error :=
              (Kind   => Invalid_Input,
               Name   => Name_Std_Dev'Access,
               Reason => Why_Std_Dev'Access);
            return Result;
         end if;
      end loop;
      if Corr'Length /= 0 and then Corr'Length /= N * N then
         Result.Error :=
           (Kind   => Invalid_Input,
            Name   => Name_Corr'Access,
            Reason => Why_Corr'Access);
         return Result;
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            Term := Grad (I) * Std_Devs (I) * (Grad (J) * Std_Devs (J));
            if Corr'Length = 0 then
               if I /= J then
                  Term := 0.0;
               end if;
            elsif Term /= 0.0 then
               Term := Term * Corr (Corr'First + (I - 1) * N + (J - 1));
            end if;
            Var := Var + Term;
         end loop;
      end loop;
      if not H.Is_Finite (Var) then
         Result.Error := (Kind => No_Value, No_Value_Reason => Why_Var'Access);
         return Result;
      end if;
      Result.Value := Nominal;
      Result.Std_Dev := (if Var > 0.0 then H.Sqrt (Var) else 0.0);
      Result.Gradient := Grad;
      Result.Error := (Kind => Ok);
      for I in 1 .. N loop
         if Std_Devs (I) > 0.0 then
            declare
               Low : constant Real := Values (I) - 2.0 * Std_Devs (I);
               Hit : constant Boolean :=
                 (case Limits (I) is
                    when Unbounded     => False,
                    when Above_Zero    => Low <= 0.0,
                    when At_Least_Zero => Low < 0.0);
            begin
               if Hit then
                  Result.Note :=
                    (Kind   => Near_Limit,
                     Input  => I,
                     Name   => Names (I),
                     Reason => null);
                  exit;
               end if;
            end;
         end if;
      end loop;
      return Result;
   end Propagate;

end Ricemath_Energy_Basic.Generic_Uncertain;
