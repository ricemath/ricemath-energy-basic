package body Ricemath_Energy_Basic.Generic_Rc1
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_R     : aliased constant String := "r";
   Name_C     : aliased constant String := "c";
   Name_Dt    : aliased constant String := "dt";
   Name_T0    : aliased constant String := "t0";
   Name_T_Out : aliased constant String := "t_out";
   Name_Q     : aliased constant String := "q";
   Name_T_Set : aliased constant String := "t_set";

   Why_Finite       : aliased constant String := "must be finite";
   Why_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Negative : aliased constant String :=
     "must be finite and at least 0";
   Why_Overflow     : aliased constant String := "overflow";

   type Rule is (Finite, Positive, Non_Negative);

   function Check (Name : Text; V : Real; R : Rule) return Error;
   function Finite_Result (V : Real) return Result;
   procedure Response (R, C, Dt : Real; E : out Real; D : out U.Real_Array);
   function Check_Six
     (R, C, Dt, T0, T_Out, X : Real; Dt_Rule : Rule; X_Name : Text)
      return Error;

   --  The check of src/error.rs: Ok, or Invalid_Input with name and reason.
   function Check (Name : Text; V : Real; R : Rule) return Error is
      Good : constant Boolean :=
        (case R is
           when Finite       => H.Is_Finite (V),
           when Positive     => H.Is_Finite (V) and then V > 0.0,
           when Non_Negative => H.Is_Finite (V) and then V >= 0.0);
      Why  : constant Text :=
        (case R is
           when Finite       => Why_Finite'Access,
           when Positive     => Why_Positive'Access,
           when Non_Negative => Why_Non_Negative'Access);
   begin
      if Good then
         return (Kind => Ok);
      end if;
      return (Kind => Invalid_Input, Name => Name, Reason => Why);
   end Check;

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finite_Result (V : Real) return Result is
   begin
      if H.Is_Finite (V) then
         return (Value => V, Error => (Kind => Ok));
      end if;
      return
        (Value => 0.0,
         Error => (Kind => No_Value, No_Value_Reason => Why_Overflow'Access));
   end Finite_Result;

   --  The checks of the six-argument functions, in argument order.
   function Check_Six
     (R, C, Dt, T0, T_Out, X : Real; Dt_Rule : Rule; X_Name : Text)
      return Error
   is
      E : Error := Check (Name_R'Access, R, Positive);
   begin
      if E.Kind = Ok then
         E := Check (Name_C'Access, C, Positive);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Dt'Access, Dt, Dt_Rule);
      end if;
      if E.Kind = Ok then
         E := Check (Name_T0'Access, T0, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_T_Out'Access, T_Out, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (X_Name, X, Finite);
      end if;
      return E;
   end Check_Six;

   function Time_Constant (R, C : Real) return Result is
      E : Error := Check (Name_R'Access, R, Positive);
   begin
      if E.Kind = Ok then
         E := Check (Name_C'Access, C, Positive);
      end if;
      if E.Kind /= Ok then
         return (Value => 0.0, Error => E);
      end if;
      return Finite_Result (R * C);
   end Time_Constant;

   function Steady (R, T_Out, Q : Real) return Result is
      E : Error := Check (Name_R'Access, R, Positive);
   begin
      if E.Kind = Ok then
         E := Check (Name_T_Out'Access, T_Out, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Q'Access, Q, Finite);
      end if;
      if E.Kind /= Ok then
         return (Value => 0.0, Error => E);
      end if;
      return Finite_Result (T_Out + R * Q);
   end Steady;

   function Step (R, C, Dt, T0, T_Out, Q : Real) return Result is
      E : constant Error :=
        Check_Six (R, C, Dt, T0, T_Out, Q, Non_Negative, Name_Q'Access);
   begin
      if E.Kind /= Ok then
         return (Value => 0.0, Error => E);
      end if;
      declare
         Tau  : constant Real := R * C;
         T_Ss : constant Real := T_Out + R * Q;
         Ex   : constant Real := -H.Exp_M1 (-(Dt / Tau));
      begin
         return Finite_Result (T0 + (T_Ss - T0) * Ex);
      end;
   end Step;

   function Heat_For_Setpoint (R, C, Dt, T0, T_Out, T_Set : Real) return Result
   is
      E : constant Error :=
        Check_Six (R, C, Dt, T0, T_Out, T_Set, Positive, Name_T_Set'Access);
   begin
      if E.Kind /= Ok then
         return (Value => 0.0, Error => E);
      end if;
      declare
         Tau  : constant Real := R * C;
         Ex   : constant Real := -H.Exp_M1 (-(Dt / Tau));
         T_Ss : constant Real := T0 + (T_Set - T0) / Ex;
      begin
         return Finite_Result ((T_Ss - T_Out) / R);
      end;
   end Heat_For_Setpoint;

   --  Measured calls. The nominal call is the plain call.

   --  The response e = 1 - exp (-dt / (r c)) and its slopes for r, c, dt.
   procedure Response (R, C, Dt : Real; E : out Real; D : out U.Real_Array) is
      Tau   : constant Real := R * C;
      X     : constant Real := Dt / Tau;
      Decay : constant Real := H.Exp (-X);
      D_Tau : constant Real := -Decay * X / Tau;
   begin
      E := -H.Exp_M1 (-X);
      D := [D_Tau * C, D_Tau * R, Decay / Tau];
   end Response;

   function Time_Constant
     (R, C : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result := Time_Constant (R.Value, C.Value);
      G     : U.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G := [C.Value, R.Value];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [R.Value, C.Value],
           [R.Std_Dev, C.Std_Dev],
           G,
           Corr,
           [U.Above_Zero, U.Above_Zero],
           [Name_R'Access, Name_C'Access]);
   end Time_Constant;

   function Steady
     (R, T_Out, Q : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result := Steady (R.Value, T_Out.Value, Q.Value);
      G     : U.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G := [Q.Value, 1.0, R.Value];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [R.Value, T_Out.Value, Q.Value],
           [R.Std_Dev, T_Out.Std_Dev, Q.Std_Dev],
           G,
           Corr,
           [U.Above_Zero, U.Unbounded, U.Unbounded],
           [Name_R'Access, Name_T_Out'Access, Name_Q'Access]);
   end Steady;

   function Step
     (R, C, Dt, T0, T_Out, Q : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Step (R.Value, C.Value, Dt.Value, T0.Value, T_Out.Value, Q.Value);
      G     : U.Real_Array (1 .. 6) := [others => 0.0];
      E     : Real;
      D     : U.Real_Array (1 .. 3);
   begin
      if Plain.Error.Kind = Ok then
         Response (R.Value, C.Value, Dt.Value, E, D);
         declare
            Swing : constant Real :=
              T_Out.Value + R.Value * Q.Value - T0.Value;
         begin
            G :=
              [Swing * D (1) + E * Q.Value,
               Swing * D (2),
               Swing * D (3),
               1.0 - E,
               E,
               R.Value * E];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [R.Value, C.Value, Dt.Value, T0.Value, T_Out.Value, Q.Value],
           [R.Std_Dev,
            C.Std_Dev,
            Dt.Std_Dev,
            T0.Std_Dev,
            T_Out.Std_Dev,
            Q.Std_Dev],
           G,
           Corr,
           [U.Above_Zero,
            U.Above_Zero,
            U.At_Least_Zero,
            U.Unbounded,
            U.Unbounded,
            U.Unbounded],
           [Name_R'Access,
            Name_C'Access,
            Name_Dt'Access,
            Name_T0'Access,
            Name_T_Out'Access,
            Name_Q'Access]);
   end Step;

   function Heat_For_Setpoint
     (R, C, Dt, T0, T_Out, T_Set : U.Measured;
      Corr                       : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Heat_For_Setpoint
          (R.Value, C.Value, Dt.Value, T0.Value, T_Out.Value, T_Set.Value);
      G     : U.Real_Array (1 .. 6) := [others => 0.0];
      E     : Real;
      D     : U.Real_Array (1 .. 3);
   begin
      if Plain.Error.Kind = Ok then
         Response (R.Value, C.Value, Dt.Value, E, D);
         declare
            De : constant Real :=
              -(T_Set.Value - T0.Value) / (E * E * R.Value);
         begin
            G :=
              [-Plain.Value / R.Value + De * D (1),
               De * D (2),
               De * D (3),
               (1.0 - 1.0 / E) / R.Value,
               -1.0 / R.Value,
               1.0 / (E * R.Value)];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [R.Value, C.Value, Dt.Value, T0.Value, T_Out.Value, T_Set.Value],
           [R.Std_Dev,
            C.Std_Dev,
            Dt.Std_Dev,
            T0.Std_Dev,
            T_Out.Std_Dev,
            T_Set.Std_Dev],
           G,
           Corr,
           [U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.Unbounded,
            U.Unbounded,
            U.Unbounded],
           [Name_R'Access,
            Name_C'Access,
            Name_Dt'Access,
            Name_T0'Access,
            Name_T_Out'Access,
            Name_T_Set'Access]);
   end Heat_For_Setpoint;

end Ricemath_Energy_Basic.Generic_Rc1;
