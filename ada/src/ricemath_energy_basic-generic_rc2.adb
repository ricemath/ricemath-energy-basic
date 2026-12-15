package body Ricemath_Energy_Basic.Generic_Rc2
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_C_Air      : aliased constant String := "c_air";
   Name_C_Mass     : aliased constant String := "c_mass";
   Name_G_Air_Out  : aliased constant String := "g_air_out";
   Name_G_Air_Mass : aliased constant String := "g_air_mass";
   Name_G_Mass_Out : aliased constant String := "g_mass_out";
   Name_Dt         : aliased constant String := "dt";
   Name_State      : aliased constant String := "state";
   Name_T_Out      : aliased constant String := "t_out";
   Name_Q_Air      : aliased constant String := "q_air";
   Name_Q_Mass     : aliased constant String := "q_mass";

   Why_Finite       : aliased constant String := "must be finite";
   Why_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Negative : aliased constant String :=
     "must be finite and at least 0";
   Why_Overflow     : aliased constant String := "overflow";
   Why_No_Path      : aliased constant String :=
     "a node has no path to the outside";

   type Rule is (Finite, Positive, Non_Negative);

   function Check (Name : Text; V : Real; R : Rule) return Error;
   function Finite_Pair (A, B : Real) return Pair_Result;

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

   --  The first error of two checks. The checks have no side effect.
   function Pick (A, B : Error) return Error
   is (if A.Kind = Ok then B else A);

   function Failed (E : Error) return Pair_Result
   is (Values => [0.0, 0.0], Error => E);

   function Check_Net (Net : K.Two_Node) return Error
   is (Pick
         (Pick
            (Pick
               (Pick
                  (Check (Name_C_Air'Access, Net.C_Air, Positive),
                   Check (Name_C_Mass'Access, Net.C_Mass, Positive)),
                Check (Name_G_Air_Out'Access, Net.G_Air_Out, Non_Negative)),
             Check (Name_G_Air_Mass'Access, Net.G_Air_Mass, Non_Negative)),
          Check (Name_G_Mass_Out'Access, Net.G_Mass_Out, Non_Negative)));

   function Check_Inputs (T_Out, Q_Air, Q_Mass : Real) return Error
   is (Pick
         (Pick
            (Check (Name_T_Out'Access, T_Out, Finite),
             Check (Name_Q_Air'Access, Q_Air, Finite)),
          Check (Name_Q_Mass'Access, Q_Mass, Finite)));

   --  The pair of src/rc2.rs finite_pair: No_Value when a value is not finite.
   function Finite_Pair (A, B : Real) return Pair_Result is
   begin
      if H.Is_Finite (A) and then H.Is_Finite (B) then
         return (Values => [A, B], Error => (Kind => Ok));
      end if;
      return
        Failed ((Kind => No_Value, No_Value_Reason => Why_Overflow'Access));
   end Finite_Pair;

   --  Sum of the pair products of the conductances; must be above 0.
   function Det_Of (Net : K.Two_Node) return Real
   is (Net.G_Air_Out * Net.G_Air_Mass
       + Net.G_Air_Out * Net.G_Mass_Out
       + Net.G_Air_Mass * Net.G_Mass_Out);

   function No_Path return Pair_Result
   is (Failed ((Kind => No_Value, No_Value_Reason => Why_No_Path'Access)));

   type Rates is record
      Air_Self, Air_From_Mass, Mass_From_Air, Mass_Self, Gap : Real;
   end record;

   function Rates_Of (Net : K.Two_Node) return Rates;
   function Diff_Exp (Mu_Slow, Mu_Fast, Del : Real) return Real;

   function Rates_Of (Net : K.Two_Node) return Rates is
      Air_Self      : constant Real :=
        -(Net.G_Air_Out + Net.G_Air_Mass) / Net.C_Air;
      Air_From_Mass : constant Real := Net.G_Air_Mass / Net.C_Air;
      Mass_From_Air : constant Real := Net.G_Air_Mass / Net.C_Mass;
      Mass_Self     : constant Real :=
        -(Net.G_Air_Mass + Net.G_Mass_Out) / Net.C_Mass;
      Differ        : constant Real := Air_Self - Mass_Self;
   begin
      return
        (Air_Self, Air_From_Mass, Mass_From_Air, Mass_Self,
         H.Sqrt (Differ * Differ + 4.0 * (Air_From_Mass * Mass_From_Air)));
   end Rates_Of;

   function Lam_Fast (X : Rates) return Real
   is ((X.Air_Self + X.Mass_Self - X.Gap) * 0.5);

   function Steady_Temps
     (Net : K.Two_Node; Det, T_Out, Q_Air, Q_Mass : Real) return Pair
   is ([T_Out
        + ((Net.G_Air_Mass + Net.G_Mass_Out) * Q_Air
           + Net.G_Air_Mass * Q_Mass)
          / Det,
        T_Out
        + (Net.G_Air_Mass * Q_Air
           + (Net.G_Air_Out + Net.G_Air_Mass) * Q_Mass)
          / Det]);

   --  (exp (mu_slow) - exp (mu_fast)) / delta without cancellation.
   function Diff_Exp (Mu_Slow, Mu_Fast, Del : Real) return Real is
   begin
      if Del < 1.0 then
         if Del > 0.0 then
            return H.Exp (Mu_Fast) * (H.Exp_M1 (Del) / Del);
         end if;
         return H.Exp (Mu_Fast);
      end if;
      return (H.Exp (Mu_Slow) - H.Exp (Mu_Fast)) / Del;
   end Diff_Exp;

   function Steady
     (Net : K.Two_Node; T_Out, Q_Air, Q_Mass : Real) return Pair_Result
   is
      E : constant Error :=
        Pick (Check_Net (Net), Check_Inputs (T_Out, Q_Air, Q_Mass));
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         Det : constant Real := Det_Of (Net);
      begin
         if not (Det > 0.0) then
            return No_Path;
         end if;
         declare
            X : constant Pair := Steady_Temps (Net, Det, T_Out, Q_Air, Q_Mass);
         begin
            return Finite_Pair (X (1), X (2));
         end;
      end;
   end Steady;

   function Time_Constants (Net : K.Two_Node) return Pair_Result is
      E : constant Error := Check_Net (Net);
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         Det  : constant Real := Det_Of (Net);
      begin
         if not (Det > 0.0) then
            return No_Path;
         end if;
         declare
            Fast : constant Real := Lam_Fast (Rates_Of (Net));
         begin
            return
              Finite_Pair
                (-Fast * ((Net.C_Air * Net.C_Mass) / Det), -(1.0 / Fast));
         end;
      end;
   end Time_Constants;

   function Step
     (Net                       : K.Two_Node;
      Dt                        : Real;
      State                     : Pair;
      T_Out, Q_Air, Q_Mass      : Real) return Pair_Result
   is
      E : constant Error :=
        Pick
          (Pick
             (Pick
                (Pick
                   (Check_Net (Net), Check (Name_Dt'Access, Dt, Non_Negative)),
                 Pick
                   (Check (Name_State'Access, State (1), Finite),
                    Check (Name_State'Access, State (2), Finite))),
              Check (Name_T_Out'Access, T_Out, Finite)),
           Pick
             (Check (Name_Q_Air'Access, Q_Air, Finite),
              Check (Name_Q_Mass'Access, Q_Mass, Finite)));
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         Det : constant Real := Det_Of (Net);
      begin
         if not (Det > 0.0) then
            return No_Path;
         end if;
         declare
            X       : constant Pair :=
              Steady_Temps (Net, Det, T_Out, Q_Air, Q_Mass);
            Rt      : constant Rates := Rates_Of (Net);
            Fast    : constant Real := Lam_Fast (Rt);
            Slow    : constant Real := (Det / (Net.C_Air * Net.C_Mass)) / Fast;
            Mu_Slow : constant Real := Slow * Dt;
            Mu_Fast : constant Real := Fast * Dt;
            Del   : constant Real := Rt.Gap * Dt;
            E1      : constant Real := H.Exp_M1 (Mu_Slow);
            Dd      : constant Real := Diff_Exp (Mu_Slow, Mu_Fast, Del);
            Y_Air   : constant Real := State (1) - X (1);
            Y_Mass  : constant Real := State (2) - X (2);
            Z_Air   : constant Real :=
              Dt * (Rt.Air_Self * Y_Air + Rt.Air_From_Mass * Y_Mass);
            Z_Mass  : constant Real :=
              Dt * (Rt.Mass_From_Air * Y_Air + Rt.Mass_Self * Y_Mass);
         begin
            return
              Finite_Pair
                (State (1) + (E1 * Y_Air + Dd * (Z_Air - Mu_Slow * Y_Air)),
                 State (2) + (E1 * Y_Mass + Dd * (Z_Mass - Mu_Slow * Y_Mass)));
         end;
      end;
   end Step;

end Ricemath_Energy_Basic.Generic_Rc2;
