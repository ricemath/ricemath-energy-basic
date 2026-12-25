with Ricemath_Energy_Basic.Notes;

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
   --  Measured calls: port of src/monthly/uncertainty.rs.
   package Nt renames Ricemath_Energy_Basic.Notes;
   use type Nt.Note_Kind;

   subtype Vec is U.Real_Array (1 .. 4);

   --  Deviation of a linear form with gradient G.
   function Dev (G, Sd : Vec; Corr : U.Real_Array) return Real;

   function Dev (G, Sd : Vec; Corr : U.Real_Array) return Real is
      Var : Real := 0.0;
      T   : Real;
   begin
      for I in 1 .. 4 loop
         for J in 1 .. 4 loop
            T := G (I) * Sd (I) * (G (J) * Sd (J));
            if Corr'Length = 0 then
               if I /= J then
                  T := 0.0;
               end if;
            elsif T /= 0.0 then
               T := T * Corr (Corr'First + (I - 1) * 4 + (J - 1));
            end if;
            Var := Var + T;
         end loop;
      end loop;
      return (if Var > 0.0 then H.Sqrt (Var) else 0.0);
   end Dev;

   --  Both sides of the seam have the gradient G. Decider is the gradient of
   --  the quantity that picks the side; Seam_Value is that quantity.
   function Run
     (Plain      : Result;
      V, Sd      : Vec;
      Corr       : U.Real_Array;
      G, Decider : Vec;
      Seam_Value : Real;
      Limits     : U.Limit_Array;
      Names      : U.Name_Array) return U.Measured_Result;

   function Run
     (Plain      : Result;
      V, Sd      : Vec;
      Corr       : U.Real_Array;
      G, Decider : Vec;
      Seam_Value : Real;
      Limits     : U.Limit_Array;
      Names      : U.Name_Array) return U.Measured_Result
   is
      Res    : U.Measured_Result (4) :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           V,
           Sd,
           (if Plain.Error.Kind = Ok then G else [1 .. 4 => 0.0]),
           Corr,
           Limits,
           Names);
      Spread : Real;
      Top    : Real := -1.0;
      Pick   : Positive := 1;
   begin
      if Res.Error.Kind /= Ok or else Res.Note.Kind /= Nt.None then
         return Res;
      end if;
      Spread := Dev (Decider, Sd, Corr);
      if Spread > 0.0 and then abs Seam_Value <= 2.0 * Spread then
         for I in 1 .. 4 loop
            if abs (Decider (I) * Sd (I)) > Top then
               Top := abs (Decider (I) * Sd (I));
               Pick := I;
            end if;
         end loop;
         Res.Note :=
           (Kind   => Nt.Near_Limit,
            Input  => Pick,
            Name   => Names (Pick),
            Reason => null);
      end if;
      return Res;
   end Run;

   Erbs_A : constant Real := Real (Divisor_64);

   function Erbs_M
     (T_Mean, Sigma, Base, Days : U.Measured;
      Corr                      : U.Real_Array;
      Heating                   : Boolean) return U.Measured_Result;

   function Erbs_M
     (T_Mean, Sigma, Base, Days : U.Measured;
      Corr                      : U.Real_Array;
      Heating                   : Boolean) return U.Measured_Result
   is
      Plain               : constant Result :=
        Erbs (T_Mean.Value, Sigma.Value, Base.Value, Days.Value, Heating);
      S                   : constant Real := (if Heating then 1.0 else -1.0);
      Names               : constant U.Name_Array (1 .. 4) :=
        [N_T_Mean'Access, N_Sigma'Access, N_Base'Access, N_Days'Access];
      G, Dc               : Vec := [others => 0.0];
      Hv, E, Br, D, Rn, C : Real;
   begin
      if Plain.Error.Kind = Ok then
         Rn := H.Sqrt (Days.Value);
         Hv := S * (Base.Value - T_Mean.Value) / (Sigma.Value * Rn);
         E := H.Exp (-Erbs_A * abs Hv);
         Br := H.Ln_1p (E) / Erbs_A;
         if Hv > 0.0 then
            Br := Hv + Br;
            D := 1.0 / (1.0 + E);
         else
            D := E / (1.0 + E);
         end if;
         C := S / (Sigma.Value * Rn);
         G :=
           [-S * Days.Value * D,
            Days.Value * Rn * (Br - Hv * D),
            S * Days.Value * D,
            Sigma.Value * Rn * (1.5 * Br - 0.5 * Hv * D)];
         Dc := [-C, -Hv / Sigma.Value, C, -Hv / (2.0 * Days.Value)];
      end if;
      return
        Run
          (Plain,
           [T_Mean.Value, Sigma.Value, Base.Value, Days.Value],
           [T_Mean.Std_Dev, Sigma.Std_Dev, Base.Std_Dev, Days.Std_Dev],
           Corr,
           G,
           Dc,
           Hv,
           [U.Unbounded, U.Above_Zero, U.Unbounded, U.Above_Zero],
           Names);
   end Erbs_M;

   function Hdd_Monthly_Erbs
     (T_Mean, Sigma, Base, Days : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Erbs_M (T_Mean, Sigma, Base, Days, Corr, True));

   function Cdd_Monthly_Erbs
     (T_Mean, Sigma, Base, Days : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Erbs_M (T_Mean, Sigma, Base, Days, Corr, False));

   function Hitchin_M
     (T_Mean, Base, K, Days : U.Measured;
      Corr                  : U.Real_Array;
      Heating               : Boolean) return U.Measured_Result;

   function Hitchin_M
     (T_Mean, Base, K, Days : U.Measured;
      Corr                  : U.Real_Array;
      Heating               : Boolean) return U.Measured_Result
   is
      Plain                                 : constant Result :=
        Hitchin (T_Mean.Value, Base.Value, K.Value, Days.Value, Heating);
      S                                     : constant Real :=
        (if Heating then 1.0 else -1.0);
      Names                                 : constant U.Name_Array (1 .. 4) :=
        [N_T_Mean'Access, N_Base'Access, N_K'Access, N_Days'Access];
      G, Dc                                 : Vec := [others => 0.0];
      X, T, Z, Z2, E, W, Hh, Dt, Dk, Gv, Gx : Real;
   begin
      if Plain.Error.Kind = Ok then
         X := S * (Base.Value - T_Mean.Value);
         T := abs X;
         Z := K.Value * T;
         if Z < 0.25 then
            Z2 := Z * Z;
            Hh :=
              (1.0
               - Z / 2.0
               + Z2 / 12.0
               - Z2 * Z2 / 720.0
               + Z2 * Z2 * Z2 / 30240.0
               - Z2 * Z2 * Z2 * Z2 / 1_209_600.0)
              / K.Value;
            Dt :=
              -0.5
              + Z / 6.0
              - Z * Z2 / 180.0
              + Z * Z2 * Z2 / 5040.0
              - Z * Z2 * Z2 * Z2 / 151_200.0;
            Dk :=
              1.0
              - Z2 / 12.0
              + Z2 * Z2 / 240.0
              - Z2 * Z2 * Z2 / 6048.0
              + Z2 * Z2 * Z2 * Z2 / 172_800.0;
            Dk := -Dk / (K.Value * K.Value);
         else
            E := H.Exp (-Z);
            W := -H.Exp_M1 (-Z);
            Hh := T * E / W;
            Dt := E * (W - Z) / (W * W);
            Dk := -T * T * E / (W * W);
         end if;
         if X > 0.0 then
            Gv := Hh + X;
            Gx := 1.0 + Dt;
         else
            Gv := Hh;
            Gx := -Dt;
         end if;
         G := [-S * Days.Value * Gx, S * Days.Value * Gx, Days.Value * Dk, Gv];
         Dc := [-S, S, 0.0, 0.0];
      end if;
      return
        Run
          (Plain,
           [T_Mean.Value, Base.Value, K.Value, Days.Value],
           [T_Mean.Std_Dev, Base.Std_Dev, K.Std_Dev, Days.Std_Dev],
           Corr,
           G,
           Dc,
           X,
           [U.Unbounded, U.Unbounded, U.Above_Zero, U.Above_Zero],
           Names);
   end Hitchin_M;

   function Hdd_Monthly_Hitchin
     (T_Mean, Base, K, Days : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Hitchin_M (T_Mean, Base, K, Days, Corr, True));

   function Cdd_Monthly_Hitchin
     (T_Mean, Base, K, Days : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Hitchin_M (T_Mean, Base, K, Days, Corr, False));
end Ricemath_Energy_Basic.Generic_Monthly;
