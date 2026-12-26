with Ricemath_Energy_Basic.Notes;

package body Ricemath_Energy_Basic.Generic_Infiltration
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);

   Why_Finite   : aliased constant String := "must be finite";
   Why_Positive : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Neg  : aliased constant String := "must be finite and at least 0";
   Why_Exp      : aliased constant String :=
     "must be greater than 0 and at most 1";
   Why_Above    : aliased constant String := "must be greater than c_out";
   Why_Flow     : aliased constant String :=
     "Sherman-Grimsrud flow is not finite";
   Why_Enhanced : aliased constant String := "enhanced flow is not finite";
   Why_Ach      : aliased constant String :=
     "air changes per hour is not finite";
   Why_Rate     : aliased constant String := "air change rate is not finite";
   Why_Points   : aliased constant String := "needs at least 2 points";
   Why_Length   : aliased constant String := "must have the length of times";
   Why_Equal    : aliased constant String := "must not all be equal";

   N_Ela     : aliased constant String := "ela";
   N_Dt      : aliased constant String := "dt";
   N_Wind    : aliased constant String := "wind";
   N_C_Stack : aliased constant String := "c_stack";
   N_C_Wind  : aliased constant String := "c_wind";
   N_C       : aliased constant String := "c";
   N_N       : aliased constant String := "n";
   N_Shelter : aliased constant String := "shelter";
   N_Flow    : aliased constant String := "flow";
   N_Volume  : aliased constant String := "volume";
   N_C0      : aliased constant String := "c0";
   N_C1      : aliased constant String := "c1";
   N_C_Out   : aliased constant String := "c_out";
   N_Times   : aliased constant String := "times";
   N_Conc    : aliased constant String := "conc";
   N_Rate    : aliased constant String := "rate";

   type Rule is (Finite, Positive, Non_Negative);

   --  The check of src/error.rs: Ok, or Invalid_Input with name and reason.
   function Check (Name : Text; V : Real; R : Rule) return Error
   is (if (case R is
             when Finite       => H.Is_Finite (V),
             when Positive     => H.Is_Finite (V) and then V > 0.0,
             when Non_Negative => H.Is_Finite (V) and then V >= 0.0)
       then (Kind => Ok)
       else
         (Kind   => Invalid_Input,
          Name   => Name,
          Reason =>
            (case R is
               when Finite       => Why_Finite'Access,
               when Positive     => Why_Positive'Access,
               when Non_Negative => Why_Non_Neg'Access)));

   function Bad (Name, Why : Text) return Result
   is (Value => 0.0,
       Error => (Kind => Invalid_Input, Name => Name, Reason => Why));

   function Fail (E : Error) return Result
   is (Value => 0.0, Error => E);

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finish (V : Real; Why : Text) return Result
   is (if H.Is_Finite (V)
       then (Value => V, Error => (Kind => Ok))
       else
         (Value => 0.0, Error => (Kind => No_Value, No_Value_Reason => Why)));

   function Sherman_Grimsrud_Flow
     (Ela, Dt, Wind, C_Stack, C_Wind : Real) return Result
   is
      E : constant Error :=
        (if Check (N_Ela'Access, Ela, Non_Negative).Kind /= Ok
         then Check (N_Ela'Access, Ela, Non_Negative)
         elsif Check (N_Dt'Access, Dt, Finite).Kind /= Ok
         then Check (N_Dt'Access, Dt, Finite)
         elsif Check (N_Wind'Access, Wind, Non_Negative).Kind /= Ok
         then Check (N_Wind'Access, Wind, Non_Negative)
         elsif Check (N_C_Stack'Access, C_Stack, Non_Negative).Kind /= Ok
         then Check (N_C_Stack'Access, C_Stack, Non_Negative)
         else Check (N_C_Wind'Access, C_Wind, Non_Negative));
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return
        Finish
          (Ela * H.Sqrt (C_Stack * abs Dt + C_Wind * (Wind * Wind)),
           Why_Flow'Access);
   end Sherman_Grimsrud_Flow;

   function Enhanced_Flow
     (C, N, Dt, Wind, C_Stack, C_Wind, Shelter : Real) return Result
   is
      Two    : constant Long_Float := 2.0;
      Qs, Qw : Real;
      E      : constant Error :=
        (if Check (N_C'Access, C, Non_Negative).Kind /= Ok
         then Check (N_C'Access, C, Non_Negative)
         elsif Check (N_N'Access, N, Positive).Kind /= Ok
         then Check (N_N'Access, N, Positive)
         elsif N > 1.0
         then
           (Kind   => Invalid_Input,
            Name   => N_N'Access,
            Reason => Why_Exp'Access)
         elsif Check (N_Dt'Access, Dt, Finite).Kind /= Ok
         then Check (N_Dt'Access, Dt, Finite)
         elsif Check (N_Wind'Access, Wind, Non_Negative).Kind /= Ok
         then Check (N_Wind'Access, Wind, Non_Negative)
         elsif Check (N_C_Stack'Access, C_Stack, Non_Negative).Kind /= Ok
         then Check (N_C_Stack'Access, C_Stack, Non_Negative)
         elsif Check (N_C_Wind'Access, C_Wind, Non_Negative).Kind /= Ok
         then Check (N_C_Wind'Access, C_Wind, Non_Negative)
         else Check (N_Shelter'Access, Shelter, Non_Negative));
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      Qs := C * C_Stack * H.Powf (abs Dt, N);
      Qw := C * C_Wind * H.Powf (Shelter * Wind, Real (Two) * N);
      return Finish (H.Sqrt (Qs * Qs + Qw * Qw), Why_Enhanced'Access);
   end Enhanced_Flow;

   function Air_Changes_Per_Hour (Flow, Volume : Real) return Result is
      Hour : constant Long_Float := 3600.0;
      E    : constant Error :=
        (if Check (N_Flow'Access, Flow, Non_Negative).Kind /= Ok
         then Check (N_Flow'Access, Flow, Non_Negative)
         else Check (N_Volume'Access, Volume, Positive));
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return Finish (Real (Hour) * Flow / Volume, Why_Ach'Access);
   end Air_Changes_Per_Hour;

   function Ach_From_Decay (C0, C1, C_Out, Dt : Real) return Result is
      E : constant Error :=
        (if Check (N_C0'Access, C0, Finite).Kind /= Ok
         then Check (N_C0'Access, C0, Finite)
         elsif Check (N_C1'Access, C1, Finite).Kind /= Ok
         then Check (N_C1'Access, C1, Finite)
         elsif Check (N_C_Out'Access, C_Out, Finite).Kind /= Ok
         then Check (N_C_Out'Access, C_Out, Finite)
         else Check (N_Dt'Access, Dt, Positive));
   begin
      if E.Kind /= Ok then
         return Fail (E);
      elsif C0 <= C_Out then
         return Bad (N_C0'Access, Why_Above'Access);
      elsif C1 <= C_Out then
         return Bad (N_C1'Access, Why_Above'Access);
      end if;
      return Finish (H.Ln_1p ((C0 - C1) / (C1 - C_Out)) / Dt, Why_Rate'Access);
   end Ach_From_Decay;

   function Ach_From_Decay_Series
     (Times, Conc : Real_Array; C_Out : Real) return Result
   is
      Count, Sum_Time, Sum_Ln                   : Real := 0.0;
      Mean_Time, Mean_Ln, Sum_Sq, Sum_Prod, Dev : Real := 0.0;
      E                                         : Error;
   begin
      if Times'Length < 2 then
         return Bad (N_Times'Access, Why_Points'Access);
      elsif Conc'Length /= Times'Length then
         return Bad (N_Conc'Access, Why_Length'Access);
      end if;
      for T of Times loop
         E := Check (N_Times'Access, T, Finite);
         if E.Kind /= Ok then
            return Fail (E);
         end if;
      end loop;
      for C of Conc loop
         E := Check (N_Conc'Access, C, Finite);
         if E.Kind /= Ok then
            return Fail (E);
         end if;
      end loop;
      E := Check (N_C_Out'Access, C_Out, Finite);
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      for C of Conc loop
         if C <= C_Out then
            return Bad (N_Conc'Access, Why_Above'Access);
         end if;
      end loop;
      for I in Times'Range loop
         Count := Count + 1.0;
         Sum_Time := Sum_Time + Times (I);
         Sum_Ln := Sum_Ln + H.Ln (Conc (I - Times'First + Conc'First) - C_Out);
      end loop;
      Mean_Time := Sum_Time / Count;
      Mean_Ln := Sum_Ln / Count;
      for I in Times'Range loop
         Dev := Times (I) - Mean_Time;
         Sum_Sq := Sum_Sq + Dev * Dev;
         Sum_Prod :=
           Sum_Prod
           + Dev
             * (H.Ln (Conc (I - Times'First + Conc'First) - C_Out) - Mean_Ln);
      end loop;
      if Sum_Sq <= 0.0 then
         return Bad (N_Times'Access, Why_Equal'Access);
      end if;
      return Finish (-(Sum_Prod / Sum_Sq), Why_Rate'Access);
   end Ach_From_Decay_Series;

   function Ach_From_Constant_Injection
     (Rate, Conc, C_Out, Volume : Real) return Result
   is
      E : constant Error :=
        (if Check (N_Rate'Access, Rate, Positive).Kind /= Ok
         then Check (N_Rate'Access, Rate, Positive)
         elsif Check (N_Conc'Access, Conc, Finite).Kind /= Ok
         then Check (N_Conc'Access, Conc, Finite)
         elsif Check (N_C_Out'Access, C_Out, Finite).Kind /= Ok
         then Check (N_C_Out'Access, C_Out, Finite)
         else Check (N_Volume'Access, Volume, Positive));
   begin
      if E.Kind /= Ok then
         return Fail (E);
      elsif Conc <= C_Out then
         return Bad (N_Conc'Access, Why_Above'Access);
      end if;
      return Finish (Rate / ((Conc - C_Out) * Volume), Why_Rate'Access);
   end Ach_From_Constant_Injection;

   --  Measured calls. The nominal call is the plain call, so the value and
   --  the nominal errors are those of the plain function.

   --  Deviation of the difference of inputs I and J (sign -1 on J) with the
   --  correlation matrix; zero when it is not finite or not positive.
   function Diff_Dev
     (S : U.Real_Array; Corr : U.Real_Array; N, I, J : Integer) return Real;

   function Diff_Dev
     (S : U.Real_Array; Corr : U.Real_Array; N, I, J : Integer) return Real
   is
      Var : Real := S (I) * S (I) + S (J) * S (J);
   begin
      if Corr'Length = N * N then
         Var :=
           Var - 2.0 * S (I) * S (J) * Corr (Corr'First + (I - 1) * N + J - 1);
      end if;
      return (if Var > 0.0 then H.Sqrt (Var) else 0.0);
   end Diff_Dev;

   --  The seam rule of src/infiltration/uncertainty.rs: an input minus c_out
   --  within two deviations of that difference gives near_limit on Name. The
   --  later hit replaces an earlier note.
   procedure Concentration_Note
     (R    : in out U.Measured_Result;
      Mean : Real;
      Dev  : Real;
      Pos  : Integer;
      Name : Ricemath_Energy_Basic.Notes.Name_Access);

   procedure Concentration_Note
     (R    : in out U.Measured_Result;
      Mean : Real;
      Dev  : Real;
      Pos  : Integer;
      Name : Ricemath_Energy_Basic.Notes.Name_Access) is
   begin
      if R.Error.Kind = Ok and then Dev > 0.0 and then Mean <= 2.0 * Dev then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Near_Limit,
            Input  => Pos,
            Name   => Name,
            Reason => null);
      end if;
   end Concentration_Note;

   function Air_Changes_Per_Hour
     (Flow, Volume : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Air_Changes_Per_Hour (Flow.Value, Volume.Value);
      Hour  : constant Long_Float := 3600.0;
      G     : U.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G :=
           [Real (Hour) / Volume.Value,
            -(Real (Hour) * Flow.Value / Volume.Value) / Volume.Value];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Flow.Value, Volume.Value],
           [Flow.Std_Dev, Volume.Std_Dev],
           G,
           Corr,
           [U.Above_Zero, U.Above_Zero],
           [N_Flow'Access, N_Volume'Access]);
   end Air_Changes_Per_Hour;

   function Ach_From_Decay
     (C0, C1, C_Out, Dt : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Ach_From_Decay (C0.Value, C1.Value, C_Out.Value, Dt.Value);
      G     : U.Real_Array (1 .. 4) := [others => 0.0];
      Sd    : constant U.Real_Array (1 .. 4) :=
        [C0.Std_Dev, C1.Std_Dev, C_Out.Std_Dev, Dt.Std_Dev];
      R     : U.Measured_Result (4);
   begin
      if Plain.Error.Kind = Ok then
         G :=
           [1.0 / ((C0.Value - C_Out.Value) * Dt.Value),
            -1.0 / ((C1.Value - C_Out.Value) * Dt.Value),
            (1.0 / (C1.Value - C_Out.Value) - 1.0 / (C0.Value - C_Out.Value))
            / Dt.Value,
            -Plain.Value / Dt.Value];
      end if;
      R :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [C0.Value, C1.Value, C_Out.Value, Dt.Value],
           Sd,
           G,
           Corr,
           [U.Unbounded, U.Unbounded, U.Unbounded, U.Above_Zero],
           [N_C0'Access, N_C1'Access, N_C_Out'Access, N_Dt'Access]);
      if R.Error.Kind = Ok then
         Concentration_Note
           (R,
            C0.Value - C_Out.Value,
            Diff_Dev (Sd, Corr, 4, 1, 3),
            1,
            N_C0'Access);
         Concentration_Note
           (R,
            C1.Value - C_Out.Value,
            Diff_Dev (Sd, Corr, 4, 2, 3),
            2,
            N_C1'Access);
      end if;
      return R;
   end Ach_From_Decay;

   function Ach_From_Constant_Injection
     (Rate, Conc, C_Out, Volume : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Ach_From_Constant_Injection
          (Rate.Value, Conc.Value, C_Out.Value, Volume.Value);
      G     : U.Real_Array (1 .. 4) := [others => 0.0];
      Sd    : constant U.Real_Array (1 .. 4) :=
        [Rate.Std_Dev, Conc.Std_Dev, C_Out.Std_Dev, Volume.Std_Dev];
      R     : U.Measured_Result (4);
   begin
      if Plain.Error.Kind = Ok then
         G :=
           [1.0 / ((Conc.Value - C_Out.Value) * Volume.Value),
            -Plain.Value / (Conc.Value - C_Out.Value),
            Plain.Value / (Conc.Value - C_Out.Value),
            -Plain.Value / Volume.Value];
      end if;
      R :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Rate.Value, Conc.Value, C_Out.Value, Volume.Value],
           Sd,
           G,
           Corr,
           [U.Above_Zero, U.Unbounded, U.Unbounded, U.Above_Zero],
           [N_Rate'Access, N_Conc'Access, N_C_Out'Access, N_Volume'Access]);
      if R.Error.Kind = Ok then
         Concentration_Note
           (R,
            Conc.Value - C_Out.Value,
            Diff_Dev (Sd, Corr, 4, 2, 3),
            2,
            N_Conc'Access);
      end if;
      return R;
   end Ach_From_Constant_Injection;
   Why_Dt_Slope   : aliased constant String :=
     "dt has no finite single derivative near zero";
   Why_Stack_Wind : aliased constant String :=
     "c_stack and c_wind have direction-dependent slopes near zero flow";

   --  Both sides of the dt seam: the result with the larger deviation.
   function Seam_Result
     (Plain      : Result;
      Values, Sd : U.Real_Array;
      G          : U.Real_Array;
      Index      : Standard.Positive;
      Corr       : U.Real_Array;
      Limits     : U.Limit_Array;
      Names      : U.Name_Array) return U.Measured_Result;

   function Seam_Result
     (Plain      : Result;
      Values, Sd : U.Real_Array;
      G          : U.Real_Array;
      Index      : Standard.Positive;
      Corr       : U.Real_Array;
      Limits     : U.Limit_Array;
      Names      : U.Name_Array) return U.Measured_Result
   is
      First : constant U.Measured_Result :=
        U.Propagate
          (Plain.Value, Plain.Error, Values, Sd, G, Corr, Limits, Names);
      Other : U.Real_Array := G;
   begin
      Other (Index) := -Other (Index);
      if abs Values (Index) <= 2.0 * Sd (Index) and then Sd (Index) > 0.0 then
         declare
            Second : U.Measured_Result :=
              U.Propagate
                (Plain.Value,
                 Plain.Error,
                 Values,
                 Sd,
                 Other,
                 Corr,
                 Limits,
                 Names);
         begin
            if Second.Error.Kind = Ok
              and then First.Error.Kind = Ok
              and then Second.Std_Dev > First.Std_Dev
            then
               Second.Note := First.Note;
               return Second;
            end if;
         end;
      end if;
      return First;
   end Seam_Result;

   procedure Mark_Dt
     (R : in out U.Measured_Result; Pos : Standard.Positive; Dt, Sd : Real);

   procedure Mark_Dt
     (R : in out U.Measured_Result; Pos : Standard.Positive; Dt, Sd : Real) is
   begin
      if R.Error.Kind = Ok and then Sd > 0.0 and then abs Dt <= 2.0 * Sd then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Near_Limit,
            Input  => Pos,
            Name   => N_Dt'Access,
            Reason => null);
      end if;
   end Mark_Dt;

   function Sherman_Grimsrud_Flow
     (Ela, Dt, Wind, C_Stack, C_Wind : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Sherman_Grimsrud_Flow
          (Ela.Value, Dt.Value, Wind.Value, C_Stack.Value, C_Wind.Value);
      G     : U.Real_Array (1 .. 5) := [others => 0.0];
      Bad   : array (1 .. 5) of Boolean := [others => False];
      A     : constant Real := Ela.Value;
      B     : constant Real := Dt.Value;
      C     : constant Real := Wind.Value;
      D     : constant Real := C_Stack.Value;
      E     : constant Real := C_Wind.Value;
      Sd    : constant U.Real_Array (1 .. 5) :=
        [Ela.Std_Dev,
         Dt.Std_Dev,
         Wind.Std_Dev,
         C_Stack.Std_Dev,
         C_Wind.Std_Dev];
      R     : U.Measured_Result (5);
   begin
      if Plain.Error.Kind = Ok then
         declare
            Root : constant Real := H.Sqrt (D * abs B + E * C * C);
            Sg   : constant Real := (if B > 0.0 then 1.0 else -1.0);
         begin
            if A = 0.0 then
               G (1) := Root;
            elsif Root = 0.0 then
               G (3) := A * H.Sqrt (E);
               Bad := [False, D > 0.0, False, abs B > 0.0, C > 0.0];
            else
               G :=
                 [Root,
                  A * D * Sg / (2.0 * Root),
                  A * E * C / Root,
                  A * abs B / (2.0 * Root),
                  A * C * C / (2.0 * Root)];
            end if;
         end;
      end if;
      R :=
        Seam_Result
          (Plain,
           [A, B, C, D, E],
           Sd,
           G,
           2,
           Corr,
           [U.Above_Zero,
            U.Unbounded,
            U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero],
           [N_Ela'Access,
            N_Dt'Access,
            N_Wind'Access,
            N_C_Stack'Access,
            N_C_Wind'Access]);
      Mark_Dt (R, 2, B, Dt.Std_Dev);
      if R.Error.Kind = Ok then
         for I in 1 .. 5 loop
            if Sd (I) > 0.0 and then Bad (I) then
               R.Note :=
                 (Kind   => Ricemath_Energy_Basic.Notes.Unavailable,
                  Input  => I,
                  Name   => null,
                  Reason => Why_Dt_Slope'Access);
               exit;
            end if;
         end loop;
      end if;
      return R;
   end Sherman_Grimsrud_Flow;

   --  Private helper of Enhanced_Flow: the gradient, in the same order of
   --  the calculations.
   procedure Enhanced_Gradient
     (A, B, Cc, D, E, F, Hh : Real;
      G                     : in out U.Real_Array;
      Bad                   : in out Boolean);

   procedure Enhanced_Gradient
     (A, B, Cc, D, E, F, Hh : Real;
      G                     : in out U.Real_Array;
      Bad                   : in out Boolean) is
   begin
      declare
         P     : constant Real := H.Powf (abs Cc, B);
         Q     : constant Real := H.Powf (Hh * D, 2.0 * B);
         Stack : constant Real := E * P;
         Windq : constant Real := F * Q;
         Norm  : constant Real := H.Sqrt (Stack * Stack + Windq * Windq);
      begin
         if A = 0.0 then
            G (1) := Norm;
         elsif Norm = 0.0 then
            Bad := True;
         else
            declare
               S    : constant Real := Stack / Norm;
               W    : constant Real := Windq / Norm;
               Expo : constant Real :=
                 (if Cc = 0.0 then 0.0 else S * Stack * H.Ln (abs Cc))
                 + (if Hh * D = 0.0
                    then 0.0
                    else 2.0 * W * Windq * H.Ln (Hh * D));
               Dts  : constant Real :=
                 (if E = 0.0
                  then 0.0
                  else
                    E
                    * E
                    * B
                    * H.Powf (abs Cc, 2.0 * B - 1.0)
                    * (if Cc > 0.0 then 1.0 elsif Cc < 0.0 then -1.0 else 0.0)
                    / Norm);
               Ws   : constant Real :=
                 (if F = 0.0
                  then 0.0
                  else
                    F * F * 2.0 * B * H.Powf (Hh * D, 4.0 * B - 1.0) / Norm);
            begin
               G :=
                 [Norm,
                  A * Expo,
                  A * Dts,
                  A * Ws * Hh,
                  A * S * P,
                  A * W * Q,
                  A * Ws * D];
            end;
         end if;
      end;
   end Enhanced_Gradient;

   function Enhanced_Flow
     (C, N, Dt, Wind, C_Stack, C_Wind, Shelter : U.Measured;
      Corr                                     : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Enhanced_Flow
          (C.Value,
           N.Value,
           Dt.Value,
           Wind.Value,
           C_Stack.Value,
           C_Wind.Value,
           Shelter.Value);
      A     : constant Real := C.Value;
      B     : constant Real := N.Value;
      Cc    : constant Real := Dt.Value;
      D     : constant Real := Wind.Value;
      E     : constant Real := C_Stack.Value;
      F     : constant Real := C_Wind.Value;
      Hh    : constant Real := Shelter.Value;
      G     : U.Real_Array (1 .. 7) := [others => 0.0];
      Bad   : Boolean := False;
      Sd    : constant U.Real_Array (1 .. 7) :=
        [C.Std_Dev,
         N.Std_Dev,
         Dt.Std_Dev,
         Wind.Std_Dev,
         C_Stack.Std_Dev,
         C_Wind.Std_Dev,
         Shelter.Std_Dev];
      R     : U.Measured_Result (7);
   begin
      if Plain.Error.Kind = Ok then
         Enhanced_Gradient (A, B, Cc, D, E, F, Hh, G, Bad);
      end if;
      R :=
        Seam_Result
          (Plain,
           [A, B, Cc, D, E, F, Hh],
           Sd,
           G,
           3,
           Corr,
           [U.Above_Zero,
            U.Above_Zero,
            U.Unbounded,
            U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero],
           [N_C'Access,
            N_N'Access,
            N_Dt'Access,
            N_Wind'Access,
            N_C_Stack'Access,
            N_C_Wind'Access,
            N_Shelter'Access]);
      Mark_Dt (R, 3, Cc, Dt.Std_Dev);
      if R.Error.Kind = Ok
        and then N.Std_Dev > 0.0
        and then B + 2.0 * N.Std_Dev >= 1.0
      then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Near_Limit,
            Input  => 2,
            Name   => N_N'Access,
            Reason => null);
      end if;
      if R.Error.Kind = Ok
        and then Dt.Std_Dev > 0.0
        and then abs Cc <= 2.0 * Dt.Std_Dev
        and then E > 0.0
        and then (B < 0.5 or else (F * Hh * D = 0.0 and then B < 1.0))
      then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Unavailable,
            Input  => 3,
            Name   => null,
            Reason => Why_Dt_Slope'Access);
      elsif R.Error.Kind = Ok and then Bad then
         for I in 2 .. 7 loop
            if Sd (I) > 0.0 then
               R.Note :=
                 (Kind   => Ricemath_Energy_Basic.Notes.Unavailable,
                  Input  => I,
                  Name   => null,
                  Reason => Why_Stack_Wind'Access);
               exit;
            end if;
         end loop;
      end if;
      return R;
   end Enhanced_Flow;
end Ricemath_Energy_Basic.Generic_Infiltration;
