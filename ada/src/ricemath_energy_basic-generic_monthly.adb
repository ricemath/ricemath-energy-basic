package body Ricemath_Energy_Basic.Generic_Monthly
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);

   Why_Finite   : aliased constant String := "must be finite";
   Why_Positive : aliased constant String :=
     "must be finite and greater than 0";
   Why_Empty    : aliased constant String := "must not be empty";
   Overflow     : aliased constant String := "overflow";
   N_T_Mean     : aliased constant String := "t_mean";
   N_Sigma      : aliased constant String := "sigma";
   N_Base       : aliased constant String := "base";
   N_Days       : aliased constant String := "days";
   N_K          : aliased constant String := "k";
   N_Months     : aliased constant String := "months";

   --  Constants that Rust builds from f64 values.
   A_64       : constant Long_Float := 1.698;
   Two_64     : constant Long_Float := 2.0;
   Divisor_64 : constant Long_Float := 3.396;

   function Bad (Name : Text; Positive : Boolean) return Result
   is (Value => 0.0,
       Error =>
         (Kind   => Invalid_Input,
          Name   => Name,
          Reason =>
            (if Positive then Why_Positive'Access else Why_Finite'Access)));

   function Fine (V : Real; Positive : Boolean) return Boolean
   is (H.Is_Finite (V) and then (not Positive or else V > 0.0));

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (Value => V, Error => (Kind => Ok))
       else
         (Value => 0.0,
          Error => (Kind => No_Value, No_Value_Reason => Overflow'Access)));

   function Erbs
     (T_Mean, Sigma, Base, Days : Real; Heating : Boolean) return Result;
   function Hitchin
     (T_Mean, Base, K, Days : Real; Heating : Boolean) return Result;

   --  Stable Erbs value; Heating selects the sign of h.
   function Erbs
     (T_Mean, Sigma, Base, Days : Real; Heating : Boolean) return Result
   is
      Rn, Hh, X, Br : Real;
   begin
      if not Fine (T_Mean, False) then
         return Bad (N_T_Mean'Access, False);
      elsif not Fine (Sigma, True) then
         return Bad (N_Sigma'Access, True);
      elsif not Fine (Base, False) then
         return Bad (N_Base'Access, False);
      elsif not Fine (Days, True) then
         return Bad (N_Days'Access, True);
      end if;
      Rn := H.Sqrt (Days);
      Hh :=
        (if Heating
         then (Base - T_Mean) / (Sigma * Rn)
         else (T_Mean - Base) / (Sigma * Rn));
      X :=
        H.Ln_1p (H.Exp ((-(Real (Two_64) * Real (A_64))) * abs Hh))
        / Real (Divisor_64);
      Br := (if Hh > 0.0 then Hh + X else X);
      return Finish (Sigma * Days * Rn * Br);
   end Erbs;

   --  Hitchin stable form with input checks in signature order.
   function Hitchin
     (T_Mean, Base, K, Days : Real; Heating : Boolean) return Result
   is
      X  : Real;
      Dd : Real;
   begin
      if not Fine (T_Mean, False) then
         return Bad (N_T_Mean'Access, False);
      elsif not Fine (Base, False) then
         return Bad (N_Base'Access, False);
      elsif not Fine (K, True) then
         return Bad (N_K'Access, True);
      elsif not Fine (Days, True) then
         return Bad (N_Days'Access, True);
      end if;
      X := (if Heating then Base - T_Mean else T_Mean - Base);
      if X > 0.0 then
         Dd := Days * X / (-(H.Exp_M1 (-K * X)));
      elsif X < 0.0 then
         Dd := Days * abs X * H.Exp (K * X) / (-(H.Exp_M1 (K * X)));
      else
         Dd := Days / K;
      end if;
      return Finish (Dd);
   end Hitchin;

   function Hdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result
   is (Erbs (T_Mean, Sigma, Base, Days, True));

   function Cdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result
   is (Erbs (T_Mean, Sigma, Base, Days, False));

   function Hdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result
   is (Hitchin (T_Mean, Base, K, Days, True));

   function Cdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result
   is (Hitchin (T_Mean, Base, K, Days, False));

   function Degree_Days_Hitchin_Months
     (Months : Month_Array; Base, K : Real; Kind : Degree_Day_Kind)
      return Result
   is
      Total : Real := 0.0;
      R, S  : Result;
   begin
      if Months'Length = 0 then
         return
           (Value => 0.0,
            Error =>
              (Kind   => Invalid_Input,
               Name   => N_Months'Access,
               Reason => Why_Empty'Access));
      end if;
      for M of Months loop
         R := Hitchin (M.T_Mean, Base, K, M.Days, Kind = Heating);
         if R.Error.Kind /= Ok then
            return R;
         end if;
         S := Finish (Total + R.Value);
         if S.Error.Kind /= Ok then
            return S;
         end if;
         Total := S.Value;
      end loop;
      return (Value => Total, Error => (Kind => Ok));
   end Degree_Days_Hitchin_Months;
end Ricemath_Energy_Basic.Generic_Monthly;
