with Ricemath_Energy_Basic.Notes;

package body Ricemath_Energy_Basic.Generic_Power_Law
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use type Ricemath_Energy_Basic.Notes.Note_Kind;
   package H is new Generic_Float_Helpers (Real);

   Why_Finite   : aliased constant String := "must be finite";
   Why_Positive : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Neg  : aliased constant String := "must be finite and at least 0";
   Why_Exp      : aliased constant String :=
     "must be greater than 0 and at most 1";
   Why_Z0       : aliased constant String := "must be below z and z_ref";
   Why_Overflow : aliased constant String := "overflow";
   Why_Empty    : aliased constant String := "must not be empty";
   Why_Unique   : aliased constant String := "no unique neutral level";
   Why_Out      : aliased constant String := "must hold every opening";
   N_Leaks      : aliased constant String := "leaks";
   N_Out        : aliased constant String := "out";
   Why_Sum      : aliased constant String := "negative sum";

   N_Rho_Out   : aliased constant String := "rho_out";
   N_G         : aliased constant String := "g";
   N_Height    : aliased constant String := "height";
   N_T_In      : aliased constant String := "t_in";
   N_T_Out     : aliased constant String := "t_out";
   N_Rho       : aliased constant String := "rho";
   N_Cp        : aliased constant String := "cp";
   N_Speed     : aliased constant String := "speed";
   N_Speed_Ref : aliased constant String := "speed_ref";
   N_Z_Ref     : aliased constant String := "z_ref";
   N_Z         : aliased constant String := "z";
   N_Alpha     : aliased constant String := "alpha";
   N_Z0        : aliased constant String := "z0";
   N_Speed_Met : aliased constant String := "speed_met";
   N_Z_Met     : aliased constant String := "z_met";
   N_Alpha_Met : aliased constant String := "alpha_met";
   N_Delta_Met : aliased constant String := "delta_met";
   N_Delta     : aliased constant String := "delta";
   N_C         : aliased constant String := "c";
   N_N         : aliased constant String := "n";
   N_Dp        : aliased constant String := "dp";
   N_Dp_Ref    : aliased constant String := "dp_ref";
   N_Cd        : aliased constant String := "cd";
   N_Q_Stack   : aliased constant String := "q_stack";
   N_Q_Wind    : aliased constant String := "q_wind";
   N_B         : aliased constant String := "b";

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

   --  The first error of two: the checks run in argument order.
   function Pick (A, B : Error) return Error
   is (if A.Kind /= Ok then A else B);

   --  The check_n of src/power_law.rs: n in (0, 1].
   function Check_N (V : Real) return Error
   is (if Check (N_N'Access, V, Positive).Kind /= Ok
       then Check (N_N'Access, V, Positive)
       elsif V > 1.0
       then
         (Kind => Invalid_Input, Name => N_N'Access, Reason => Why_Exp'Access)
       else (Kind => Ok));

   --  The finite check of src/error.rs, or the error E when it is set.
   function Finish (E : Error; V : Real) return Result
   is (if E.Kind /= Ok
       then (Value => 0.0, Error => E)
       elsif H.Is_Finite (V)
       then (Value => V, Error => (Kind => Ok))
       else
         (Value => 0.0,
          Error =>
            (Kind => No_Value, No_Value_Reason => Why_Overflow'Access)));

   function Stack_Pressure
     (Rho_Out, G, Height, T_In, T_Out : Real) return Result
   is
      E : constant Error :=
        Pick
          (Check (N_Rho_Out'Access, Rho_Out, Positive),
           Pick
             (Check (N_G'Access, G, Positive),
              Pick
                (Check (N_Height'Access, Height, Finite),
                 Pick
                   (Check (N_T_In'Access, T_In, Positive),
                    Check (N_T_Out'Access, T_Out, Positive)))));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return Finish (E, Rho_Out * G * Height * ((T_In - T_Out) / T_In));
   end Stack_Pressure;

   function Wind_Pressure (Rho, Cp, Speed : Real) return Result is
      E : constant Error :=
        Pick
          (Check (N_Rho'Access, Rho, Positive),
           Pick
             (Check (N_Cp'Access, Cp, Finite),
              Check (N_Speed'Access, Speed, Non_Negative)));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return Finish (E, 0.5 * Rho * Cp * (Speed * Speed));
   end Wind_Pressure;

   function Wind_Speed_Power_Law
     (Speed_Ref, Z_Ref, Z, Alpha : Real) return Result
   is
      E : constant Error :=
        Pick
          (Check (N_Speed_Ref'Access, Speed_Ref, Non_Negative),
           Pick
             (Check (N_Z_Ref'Access, Z_Ref, Positive),
              Pick
                (Check (N_Z'Access, Z, Positive),
                 Check (N_Alpha'Access, Alpha, Non_Negative))));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return Finish (E, Speed_Ref * H.Powf (Z / Z_Ref, Alpha));
   end Wind_Speed_Power_Law;

   function Wind_Speed_Log_Law (Speed_Ref, Z_Ref, Z, Z0 : Real) return Result
   is
      E : constant Error :=
        Pick
          (Check (N_Speed_Ref'Access, Speed_Ref, Non_Negative),
           Pick
             (Check (N_Z_Ref'Access, Z_Ref, Positive),
              Pick
                (Check (N_Z'Access, Z, Positive),
                 Pick
                   (Check (N_Z0'Access, Z0, Positive),
                    (if Z0 >= Z or else Z0 >= Z_Ref
                     then
                       (Kind   => Invalid_Input,
                        Name   => N_Z0'Access,
                        Reason => Why_Z0'Access)
                     else (Kind => Ok))))));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return Finish (E, Speed_Ref * H.Ln (Z / Z0) / H.Ln (Z_Ref / Z0));
   end Wind_Speed_Log_Law;

   function Wind_Speed_Site
     (Speed_Met, Z_Met, Alpha_Met, Delta_Met, Z, Alpha, Delta_Site : Real)
      return Result
   is
      E : constant Error :=
        Pick
          (Check (N_Speed_Met'Access, Speed_Met, Non_Negative),
           Pick
             (Check (N_Z_Met'Access, Z_Met, Positive),
              Pick
                (Check (N_Alpha_Met'Access, Alpha_Met, Non_Negative),
                 Pick
                   (Check (N_Delta_Met'Access, Delta_Met, Positive),
                    Pick
                      (Check (N_Z'Access, Z, Positive),
                       Pick
                         (Check (N_Alpha'Access, Alpha, Non_Negative),
                          Check (N_Delta'Access, Delta_Site, Positive)))))));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return
        Finish
          (E,
           Speed_Met
           * H.Powf (Delta_Met / Z_Met, Alpha_Met)
           * H.Powf (Z / Delta_Site, Alpha));
   end Wind_Speed_Site;

   function Wind_Pressure_At_Height
     (Rho, Cp, Speed_Ref, Z_Ref, Z, Alpha : Real) return Result
   is
      E : constant Error :=
        Pick
          (Check (N_Rho'Access, Rho, Positive),
           Pick
             (Check (N_Cp'Access, Cp, Finite),
              Pick
                (Check (N_Speed_Ref'Access, Speed_Ref, Non_Negative),
                 Pick
                   (Check (N_Z_Ref'Access, Z_Ref, Positive),
                    Pick
                      (Check (N_Z'Access, Z, Positive),
                       Check (N_Alpha'Access, Alpha, Non_Negative))))));
      S : constant Result :=
        (if E.Kind = Ok
         then Wind_Speed_Power_Law (Speed_Ref, Z_Ref, Z, Alpha)
         else (Value => 0.0, Error => E));
   begin
      if S.Error.Kind /= Ok then
         return S;
      end if;
      return Finish (E, 0.5 * Rho * Cp * (S.Value * S.Value));
   end Wind_Pressure_At_Height;

   function Power_Law_Flow (C, N, Dp : Real) return Result is
      E : constant Error :=
        Pick
          (Check (N_C'Access, C, Non_Negative),
           Pick (Check_N (N), Check (N_Dp'Access, Dp, Finite)));
      V : Real;
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      if abs Dp > 0.0 then
         V := C * H.Powf (abs Dp, N);
         return Finish (E, (if Dp > 0.0 then V else -V));
      end if;
      return (Value => 0.0, Error => (Kind => Ok));
   end Power_Law_Flow;

   procedure Neutral_Inputs
     (Leaks                   : Leak_Array;
      Rho_Out, G, T_In, T_Out : Real;
      Lo, Hi                  : out Real;
      E                       : out Error);
   function Opening_Flow
     (L : Leak; Height, Rho_Out, G, T_In, T_Out : Real) return Result;

   --  Validate opening rows before the four scalar arguments.
   procedure Neutral_Inputs
     (Leaks                   : Leak_Array;
      Rho_Out, G, T_In, T_Out : Real;
      Lo, Hi                  : out Real;
      E                       : out Error) is
   begin
      Lo := 0.0;
      Hi := 0.0;
      if Leaks'Length = 0 then
         E :=
           (Kind   => Invalid_Input,
            Name   => N_Leaks'Access,
            Reason => Why_Empty'Access);
         return;
      end if;
      Lo := Leaks (Leaks'First).Z;
      Hi := Lo;
      for L of Leaks loop
         E :=
           Pick
             (Check (N_Z'Access, L.Z, Finite),
              Pick (Check (N_C'Access, L.C, Non_Negative), Check_N (L.N)));
         if E.Kind /= Ok then
            return;
         end if;
         Lo := (if L.Z < Lo then L.Z else Lo);
         Hi := (if L.Z > Hi then L.Z else Hi);
      end loop;
      E :=
        Pick
          (Check (N_Rho_Out'Access, Rho_Out, Positive),
           Pick
             (Check (N_G'Access, G, Positive),
              Pick
                (Check (N_T_In'Access, T_In, Positive),
                 Check (N_T_Out'Access, T_Out, Positive))));
   end Neutral_Inputs;

   --  Check the height difference before passing it to Stack_Pressure.
   function Opening_Flow
     (L : Leak; Height, Rho_Out, G, T_In, T_Out : Real) return Result
   is
      V : Result := Finish ((Kind => Ok), L.Z - Height);
   begin
      if V.Error.Kind /= Ok then
         return V;
      end if;
      V := Stack_Pressure (Rho_Out, G, V.Value, T_In, T_Out);
      if V.Error.Kind /= Ok then
         return V;
      end if;
      return Power_Law_Flow (L.C, L.N, V.Value);
   end Opening_Flow;

   function Neutral_Level
     (Leaks : Leak_Array; Rho_Out, G, T_In, T_Out : Real) return Result
   is
      Lo, Hi, Mid, Sum, Tolerance : Real;
      Factor                      : constant Real := 4.0 * H.Epsilon;
      E                           : Error;
      V                           : Result;
      Active                      : Boolean := False;
   begin
      Neutral_Inputs (Leaks, Rho_Out, G, T_In, T_Out, Lo, Hi, E);
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      for L of Leaks loop
         Active := Active or else L.C > 0.0;
      end loop;
      if T_In = T_Out or else Lo = Hi or else not Active then
         return
           (Value => 0.0,
            Error => (Kind => No_Value, No_Value_Reason => Why_Unique'Access));
      end if;
      Tolerance := Factor * abs Lo + Factor * abs Hi;
      for Iteration in 1 .. 200 loop
         exit when Hi - Lo <= Tolerance;
         Mid := 0.5 * Lo + 0.5 * Hi;
         Sum := 0.0;
         for L of Leaks loop
            V := Opening_Flow (L, Mid, Rho_Out, G, T_In, T_Out);
            if V.Error.Kind /= Ok then
               return V;
            end if;
            V := Finish (E, Sum + V.Value);
            if V.Error.Kind /= Ok then
               return V;
            end if;
            Sum := V.Value;
         end loop;
         if (Sum > 0.0) = (T_In > T_Out) then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Finish (E, 0.5 * Lo + 0.5 * Hi);
   end Neutral_Level;

   function Stack_Flows
     (Leaks                   : Leak_Array;
      Rho_Out, G, T_In, T_Out : Real;
      Out_Flows               : in out Real_Array) return Result
   is
      Lo, Hi   : Real;
      E        : Error;
      Level, V : Result;
      Inflow   : Real := 0.0;
   begin
      Neutral_Inputs (Leaks, Rho_Out, G, T_In, T_Out, Lo, Hi, E);
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      if Out_Flows'Length < Leaks'Length then
         return
           (Value => 0.0,
            Error =>
              (Kind   => Invalid_Input,
               Name   => N_Out'Access,
               Reason => Why_Out'Access));
      end if;
      Level := Neutral_Level (Leaks, Rho_Out, G, T_In, T_Out);
      if Level.Error.Kind /= Ok then
         return Level;
      end if;
      for I in Leaks'Range loop
         V := Opening_Flow (Leaks (I), Level.Value, Rho_Out, G, T_In, T_Out);
         if V.Error.Kind /= Ok then
            return V;
         end if;
         Out_Flows (Out_Flows'First + (I - Leaks'First)) := V.Value;
         if V.Value < 0.0 then
            V := Finish (E, Inflow - V.Value);
            if V.Error.Kind /= Ok then
               return V;
            end if;
            Inflow := V.Value;
         end if;
      end loop;
      return Finish (E, Inflow);
   end Stack_Flows;

   function Leakage_Area (C, N, Dp_Ref, Rho, Cd : Real) return Result is
      E : constant Error :=
        Pick
          (Check (N_C'Access, C, Non_Negative),
           Pick
             (Check_N (N),
              Pick
                (Check (N_Dp_Ref'Access, Dp_Ref, Positive),
                 Pick
                   (Check (N_Rho'Access, Rho, Positive),
                    Check (N_Cd'Access, Cd, Positive)))));
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      return
        Finish
          (E, C * H.Powf (Dp_Ref, N) * H.Sqrt (Rho / (2.0 * Dp_Ref)) / Cd);
   end Leakage_Area;

   function Superpose_Flows (Q_Stack, Q_Wind, N, B : Real) return Result is
      E          : constant Error :=
        Pick
          (Check (N_Q_Stack'Access, Q_Stack, Non_Negative),
           Pick
             (Check (N_Q_Wind'Access, Q_Wind, Non_Negative),
              Pick (Check_N (N), Check (N_B'Access, B, Finite))));
      Inv, Inner : Real;
   begin
      if E.Kind /= Ok then
         return Finish (E, 0.0);
      end if;
      Inv := 1.0 / N;
      Inner :=
        H.Powf (Q_Stack, Inv)
        + H.Powf (Q_Wind, Inv)
        + B * H.Powf (Q_Stack * Q_Wind, Inv * 0.5);
      if Inner < 0.0 then
         return
           (Value => 0.0,
            Error => (Kind => No_Value, No_Value_Reason => Why_Sum'Access));
      end if;
      return Finish (E, H.Powf (Inner, N));
   end Superpose_Flows;
   --  Measured calls. The nominal call is the plain call.

   function Stack_Pressure
     (Rho_Out, G, Height, T_In, T_Out : U.Measured;
      Corr                            : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Stack_Pressure
          (Rho_Out.Value, G.Value, Height.Value, T_In.Value, T_Out.Value);
      Gr    : U.Real_Array (1 .. 5) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            F : constant Real := (T_In.Value - T_Out.Value) / T_In.Value;
         begin
            Gr :=
              [G.Value * Height.Value * F,
               Rho_Out.Value * Height.Value * F,
               Rho_Out.Value * G.Value * F,
               Rho_Out.Value
               * G.Value
               * Height.Value
               * T_Out.Value
               / (T_In.Value * T_In.Value),
               -Rho_Out.Value * G.Value * Height.Value / T_In.Value];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Rho_Out.Value, G.Value, Height.Value, T_In.Value, T_Out.Value],
           [Rho_Out.Std_Dev,
            G.Std_Dev,
            Height.Std_Dev,
            T_In.Std_Dev,
            T_Out.Std_Dev],
           Gr,
           Corr,
           [U.Above_Zero,
            U.Above_Zero,
            U.Unbounded,
            U.Above_Zero,
            U.Above_Zero],
           [N_Rho_Out'Access,
            N_G'Access,
            N_Height'Access,
            N_T_In'Access,
            N_T_Out'Access]);
   end Stack_Pressure;

   function Wind_Pressure
     (Rho, Cp, Speed : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Wind_Pressure (Rho.Value, Cp.Value, Speed.Value);
      Gr    : U.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         Gr :=
           [0.5 * Cp.Value * Speed.Value * Speed.Value,
            0.5 * Rho.Value * Speed.Value * Speed.Value,
            Rho.Value * Cp.Value * Speed.Value];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Rho.Value, Cp.Value, Speed.Value],
           [Rho.Std_Dev, Cp.Std_Dev, Speed.Std_Dev],
           Gr,
           Corr,
           [U.Above_Zero, U.Unbounded, U.At_Least_Zero],
           [N_Rho'Access, N_Cp'Access, N_Speed'Access]);
   end Wind_Pressure;

   function Wind_Speed_Power_Law
     (Speed_Ref, Z_Ref, Z, Alpha : U.Measured;
      Corr                       : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Wind_Speed_Power_Law
          (Speed_Ref.Value, Z_Ref.Value, Z.Value, Alpha.Value);
      Gr    : U.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            P : constant Real := H.Powf (Z.Value / Z_Ref.Value, Alpha.Value);
            W : constant Real := Speed_Ref.Value * P;
         begin
            Gr :=
              [P,
               -W * Alpha.Value / Z_Ref.Value,
               W * Alpha.Value / Z.Value,
               W * H.Ln (Z.Value / Z_Ref.Value)];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Speed_Ref.Value, Z_Ref.Value, Z.Value, Alpha.Value],
           [Speed_Ref.Std_Dev, Z_Ref.Std_Dev, Z.Std_Dev, Alpha.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero, U.Above_Zero, U.Above_Zero, U.At_Least_Zero],
           [N_Speed_Ref'Access, N_Z_Ref'Access, N_Z'Access, N_Alpha'Access]);
   end Wind_Speed_Power_Law;

   function Wind_Speed_Site
     (Speed_Met, Z_Met, Alpha_Met, Delta_Met, Z, Alpha, Delta_Site :
        U.Measured;
      Corr                                                         :
        U.Real_Array := U.No_Corr) return U.Measured_Result
   is
      Plain : constant Result :=
        Wind_Speed_Site
          (Speed_Met.Value,
           Z_Met.Value,
           Alpha_Met.Value,
           Delta_Met.Value,
           Z.Value,
           Alpha.Value,
           Delta_Site.Value);
      Gr    : U.Real_Array (1 .. 7) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            P1 : constant Real :=
              H.Powf (Delta_Met.Value / Z_Met.Value, Alpha_Met.Value);
            P2 : constant Real :=
              H.Powf (Z.Value / Delta_Site.Value, Alpha.Value);
            W  : constant Real := Speed_Met.Value * P1 * P2;
         begin
            Gr :=
              [P1 * P2,
               -W * Alpha_Met.Value / Z_Met.Value,
               W * H.Ln (Delta_Met.Value / Z_Met.Value),
               W * Alpha_Met.Value / Delta_Met.Value,
               W * Alpha.Value / Z.Value,
               W * H.Ln (Z.Value / Delta_Site.Value),
               -W * Alpha.Value / Delta_Site.Value];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Speed_Met.Value,
            Z_Met.Value,
            Alpha_Met.Value,
            Delta_Met.Value,
            Z.Value,
            Alpha.Value,
            Delta_Site.Value],
           [Speed_Met.Std_Dev,
            Z_Met.Std_Dev,
            Alpha_Met.Std_Dev,
            Delta_Met.Std_Dev,
            Z.Std_Dev,
            Alpha.Std_Dev,
            Delta_Site.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero,
            U.Above_Zero,
            U.At_Least_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.At_Least_Zero,
            U.Above_Zero],
           [N_Speed_Met'Access,
            N_Z_Met'Access,
            N_Alpha_Met'Access,
            N_Delta_Met'Access,
            N_Z'Access,
            N_Alpha'Access,
            N_Delta'Access]);
   end Wind_Speed_Site;

   function Wind_Pressure_At_Height
     (Rho, Cp, Speed_Ref, Z_Ref, Z, Alpha : U.Measured;
      Corr                                : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Wind_Pressure_At_Height
          (Rho.Value,
           Cp.Value,
           Speed_Ref.Value,
           Z_Ref.Value,
           Z.Value,
           Alpha.Value);
      Gr    : U.Real_Array (1 .. 6) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            P : constant Real := H.Powf (Z.Value / Z_Ref.Value, Alpha.Value);
            W : constant Real := Speed_Ref.Value * P;
            K : constant Real := Rho.Value * Cp.Value * W;
         begin
            Gr :=
              [0.5 * Cp.Value * W * W,
               0.5 * Rho.Value * W * W,
               K * P,
               -K * W * Alpha.Value / Z_Ref.Value,
               K * W * Alpha.Value / Z.Value,
               K * W * H.Ln (Z.Value / Z_Ref.Value)];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Rho.Value,
            Cp.Value,
            Speed_Ref.Value,
            Z_Ref.Value,
            Z.Value,
            Alpha.Value],
           [Rho.Std_Dev,
            Cp.Std_Dev,
            Speed_Ref.Std_Dev,
            Z_Ref.Std_Dev,
            Z.Std_Dev,
            Alpha.Std_Dev],
           Gr,
           Corr,
           [U.Above_Zero,
            U.Unbounded,
            U.At_Least_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.At_Least_Zero],
           [N_Rho'Access,
            N_Cp'Access,
            N_Speed_Ref'Access,
            N_Z_Ref'Access,
            N_Z'Access,
            N_Alpha'Access]);
   end Wind_Pressure_At_Height;

   function Wind_Speed_Log_Law
     (Speed_Ref, Z_Ref, Z, Z0 : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Wind_Speed_Log_Law (Speed_Ref.Value, Z_Ref.Value, Z.Value, Z0.Value);
      Gr    : U.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            A : constant Real := H.Ln (Z.Value / Z0.Value);
            B : constant Real := H.Ln (Z_Ref.Value / Z0.Value);
            W : constant Real := Speed_Ref.Value * A / B;
         begin
            Gr :=
              [A / B,
               -W / (B * Z_Ref.Value),
               Speed_Ref.Value / (B * Z.Value),
               Speed_Ref.Value * (A - B) / (Z0.Value * B * B)];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Speed_Ref.Value, Z_Ref.Value, Z.Value, Z0.Value],
           [Speed_Ref.Std_Dev, Z_Ref.Std_Dev, Z.Std_Dev, Z0.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero, U.Above_Zero, U.Above_Zero, U.Above_Zero],
           [N_Speed_Ref'Access, N_Z_Ref'Access, N_Z'Access, N_Z0'Access]);
   end Wind_Speed_Log_Law;

   function Leakage_Area
     (C, N, Dp_Ref, Rho, Cd : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Leakage_Area (C.Value, N.Value, Dp_Ref.Value, Rho.Value, Cd.Value);
      Gr    : U.Real_Array (1 .. 5) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         declare
            Base : constant Real :=
              H.Powf (Dp_Ref.Value, N.Value)
              * H.Sqrt (Rho.Value / (2.0 * Dp_Ref.Value))
              / Cd.Value;
            L    : constant Real := C.Value * Base;
         begin
            Gr :=
              [Base,
               L * H.Ln (Dp_Ref.Value),
               L * (N.Value - 0.5) / Dp_Ref.Value,
               L / (2.0 * Rho.Value),
               -L / Cd.Value];
         end;
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [C.Value, N.Value, Dp_Ref.Value, Rho.Value, Cd.Value],
           [C.Std_Dev, N.Std_Dev, Dp_Ref.Std_Dev, Rho.Std_Dev, Cd.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero,
            U.Above_Zero],
           [N_C'Access,
            N_N'Access,
            N_Dp_Ref'Access,
            N_Rho'Access,
            N_Cd'Access]);
   end Leakage_Area;

   Why_No_Slope : aliased constant String :=
     "input has no finite single derivative";

   function Power_Law_Flow
     (C, N, Dp : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result := Power_Law_Flow (C.Value, N.Value, Dp.Value);
      Gr    : U.Real_Array (1 .. 3) := [others => 0.0];
      Mag   : constant Real := abs Dp.Value;
      Sign  : constant Real := (if Dp.Value > 0.0 then 1.0 else -1.0);
      R     : U.Measured_Result (3);
      Cusp  : Boolean := False;
   begin
      if Plain.Error.Kind = Ok then
         if Mag > 0.0 then
            declare
               P : constant Real := H.Powf (Mag, N.Value);
            begin
               Gr :=
                 [Sign * P,
                  C.Value * Sign * P * H.Ln (Mag),
                  (if C.Value = 0.0
                   then 0.0
                   else C.Value * N.Value * H.Powf (Mag, N.Value - 1.0))];
            end;
         elsif N.Value < 1.0 then
            Cusp := C.Value /= 0.0;
         else
            Gr (3) := C.Value;
         end if;
      end if;
      R :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [C.Value, N.Value, Dp.Value],
           [C.Std_Dev, N.Std_Dev, Dp.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero, U.Above_Zero, U.Unbounded],
           [N_C'Access, N_N'Access, N_Dp'Access]);
      if R.Error.Kind = Ok
        and then R.Note.Kind = Ricemath_Energy_Basic.Notes.None
        and then N.Std_Dev > 0.0
        and then N.Value + 2.0 * N.Std_Dev >= 1.0
      then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Near_Limit,
            Input  => 2,
            Name   => N_N'Access,
            Reason => null);
      end if;
      if Cusp and then R.Error.Kind = Ok and then Dp.Std_Dev > 0.0 then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Unavailable,
            Input  => 3,
            Name   => null,
            Reason => Why_No_Slope'Access);
      end if;
      return R;
   end Power_Law_Flow;

   function Superpose_Flows
     (Q_Stack, Q_Wind, N, B : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Superpose_Flows (Q_Stack.Value, Q_Wind.Value, N.Value, B.Value);
      Gr    : U.Real_Array (1 .. 4) := [others => 0.0];
      R     : U.Measured_Result (4);
      Qs    : constant Real := Q_Stack.Value;
      Qw    : constant Real := Q_Wind.Value;
   begin
      if Plain.Error.Kind = Ok then
         declare
            Inv   : constant Real := 1.0 / N.Value;
            Hf    : constant Real := 0.5 * Inv;
            A     : constant Real := H.Powf (Qs, Inv);
            W     : constant Real := H.Powf (Qw, Inv);
            Cm    : constant Real := H.Powf (Qs * Qw, Hf);
            Inner : constant Real := A + W + B.Value * Cm;
            function Lnq (X : Real) return Real
            is (if X > 0.0 then H.Ln (X) else 0.0);
            Mix_S : constant Real :=
              (if Qw = 0.0 then 0.0 else Hf * Cm / Qs * Qw);
            Mix_W : constant Real :=
              (if Qs = 0.0 then 0.0 else Hf * Cm / Qw * Qs);
            Gs    : constant Real :=
              (if Qs > 0.0 then Inv * A / Qs else 0.0) + B.Value * Mix_S;
            Gw    : constant Real :=
              (if Qw > 0.0 then Inv * W / Qw else 0.0) + B.Value * Mix_W;
            Gi    : constant Real :=
              A
              * Lnq (Qs)
              + W * Lnq (Qw)
              + B.Value * Cm * 0.5 * (Lnq (Qs) + Lnq (Qw));
            Gn    : constant Real := -Gi / (N.Value * N.Value);
            Fac   : constant Real :=
              (if Inner > 0.0
               then N.Value * H.Powf (Inner, N.Value - 1.0)
               else 1.0);
            Out_V : constant Real :=
              (if Inner > 0.0 then H.Powf (Inner, N.Value) else 0.0);
            Expl  : constant Real :=
              (if Inner > 0.0 then Out_V * H.Ln (Inner) else 0.0);
         begin
            Gr := [Fac * Gs, Fac * Gw, Expl + Fac * Gn, Fac * Cm];
         end;
      end if;
      R :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Qs, Qw, N.Value, B.Value],
           [Q_Stack.Std_Dev, Q_Wind.Std_Dev, N.Std_Dev, B.Std_Dev],
           Gr,
           Corr,
           [U.At_Least_Zero, U.At_Least_Zero, U.Above_Zero, U.Unbounded],
           [N_Q_Stack'Access, N_Q_Wind'Access, N_N'Access, N_B'Access]);
      if R.Error.Kind = Ok
        and then R.Note.Kind = Ricemath_Energy_Basic.Notes.None
        and then N.Std_Dev > 0.0
        and then N.Value + 2.0 * N.Std_Dev >= 1.0
      then
         R.Note :=
           (Kind   => Ricemath_Energy_Basic.Notes.Near_Limit,
            Input  => 3,
            Name   => N_N'Access,
            Reason => null);
      end if;
      return R;
   end Superpose_Flows;

end Ricemath_Energy_Basic.Generic_Power_Law;
