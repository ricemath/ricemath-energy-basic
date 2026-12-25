package body Ricemath_Energy_Basic.Generic_Iso13790
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_H_Ve         : aliased constant String := "h_ve";
   Name_H_Is         : aliased constant String := "h_is";
   Name_H_W          : aliased constant String := "h_w";
   Name_H_Ms         : aliased constant String := "h_ms";
   Name_H_Em         : aliased constant String := "h_em";
   Name_C_M          : aliased constant String := "c_m";
   Name_Dt           : aliased constant String := "dt";
   Name_Mass         : aliased constant String := "mass";
   Name_T_Sup        : aliased constant String := "t_sup";
   Name_T_Ext        : aliased constant String := "t_ext";
   Name_Phi_Air      : aliased constant String := "phi_air";
   Name_Phi_Surface  : aliased constant String := "phi_surface";
   Name_Phi_Mass     : aliased constant String := "phi_mass";
   Name_Set_Air      : aliased constant String := "set_air";
   Name_Phi_Int      : aliased constant String := "phi_int";
   Name_Phi_Sol      : aliased constant String := "phi_sol";
   Name_Air_Fraction : aliased constant String := "air_fraction";
   Name_A_M          : aliased constant String := "a_m";
   Name_A_T          : aliased constant String := "a_t";
   Name_H_Surface    : aliased constant String := "h_surface";

   Why_Finite       : aliased constant String := "must be finite";
   Why_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Negative : aliased constant String :=
     "must be finite and at least 0";
   Why_Overflow     : aliased constant String := "overflow";
   Why_At_Most_One  : aliased constant String := "must be at most 1";
   Why_At_Most_At   : aliased constant String := "must be at most a_t";

   type Rule is (Finite, Positive, Non_Negative);

   type Reduced is record
      Air_Share   : Real;
      Air_Sum     : Real;
      Surface_Sum : Real;
      Drive       : Real;
      G           : Real;
      Net         : Real;
   end record;

   type Pair is array (1 .. 2) of Real;

   function Check (Name : Text; V : Real; R : Rule) return Error;
   function Invalid (Name, Reason : Text) return Error;
   function Check_Building (B : Building) return Error;
   function Check_Input (Item : Input) return Error;
   function Reduce
     (B : Building; Dt, Mass : Real; Item : Input; R : out Reduced)
      return Error;
   function Make_State
     (Mass_End, Mass_Mean, Surface, Air : Real) return State_Result;
   function Fail_State (E : Error) return State_Result;
   function Fail_Value (E : Error) return Result;
   function Phi (X : Real) return Pair;
   function Temperatures
     (B : Building; Item : Input; R : Reduced; Mass_End, Mass_Mean : Real)
      return State_Result;

   function Invalid (Name, Reason : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Reason);

   --  The check of src/error.rs.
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
      return Invalid (Name, Why);
   end Check;

   function Check_Building (B : Building) return Error is
      E : Error := Check (Name_H_Ve'Access, B.H_Ve, Non_Negative);
   begin
      if E.Kind = Ok then
         E := Check (Name_H_Is'Access, B.H_Is, Positive);
      end if;
      if E.Kind = Ok then
         E := Check (Name_H_W'Access, B.H_W, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_H_Ms'Access, B.H_Ms, Positive);
      end if;
      if E.Kind = Ok then
         E := Check (Name_H_Em'Access, B.H_Em, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_C_M'Access, B.C_M, Positive);
      end if;
      return E;
   end Check_Building;

   function Check_Input (Item : Input) return Error is
      E : Error := Check (Name_T_Sup'Access, Item.T_Sup, Finite);
   begin
      if E.Kind = Ok then
         E := Check (Name_T_Ext'Access, Item.T_Ext, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Phi_Air'Access, Item.Phi_Air, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Phi_Surface'Access, Item.Phi_Surface, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Phi_Mass'Access, Item.Phi_Mass, Finite);
      end if;
      return E;
   end Check_Input;

   --  Eliminate the air and surface nodes. Net is the mass-node heat.
   function Reduce
     (B : Building; Dt, Mass : Real; Item : Input; R : out Reduced)
      return Error
   is
      E                                                                     :
        Error := Check_Building (B);
      Air_Sum, Air_Share, H_Tr1, H_Tr2, Surface_Sum, Drive, Through, G, Phi :
        Real;
   begin
      if E.Kind = Ok then
         E := Check (Name_Dt'Access, Dt, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Mass'Access, Mass, Finite);
      end if;
      if E.Kind = Ok then
         E := Check_Input (Item);
      end if;
      if E.Kind /= Ok then
         R := (others => 0.0);
         return E;
      end if;
      Air_Sum := B.H_Is + B.H_Ve;
      Air_Share := B.H_Is / Air_Sum;
      H_Tr1 := Air_Share * B.H_Ve;
      H_Tr2 := H_Tr1 + B.H_W;
      Surface_Sum := H_Tr2 + B.H_Ms;
      Drive :=
        Item.Phi_Surface
        + B.H_W * Item.T_Ext
        + H_Tr1 * Item.T_Sup
        + Air_Share * Item.Phi_Air;
      Through := B.H_Ms / Surface_Sum;
      G := Through * H_Tr2 + B.H_Em;
      Phi := Item.Phi_Mass + B.H_Em * Item.T_Ext + Through * Drive;
      R := (Air_Share, Air_Sum, Surface_Sum, Drive, G, Phi - G * Mass);
      return (Kind => Ok);
   end Reduce;

   function Fail_State (E : Error) return State_Result
   is (Value => (others => 0.0), Error => E);

   function Make_State
     (Mass_End, Mass_Mean, Surface, Air : Real) return State_Result
   is
      Values : constant array (1 .. 4) of Real :=
        [Mass_End, Mass_Mean, Surface, Air];
   begin
      for V of Values loop
         if not H.Is_Finite (V) then
            return
              Fail_State
                ((Kind => No_Value, No_Value_Reason => Why_Overflow'Access));
         end if;
      end loop;
      return
        (Value => (Mass_End, Mass_Mean, Surface, Air), Error => (Kind => Ok));
   end Make_State;

   function Temperatures
     (B : Building; Item : Input; R : Reduced; Mass_End, Mass_Mean : Real)
      return State_Result
   is
      Surface : constant Real :=
        (B.H_Ms * Mass_Mean + R.Drive) / R.Surface_Sum;
      Air     : constant Real :=
        R.Air_Share
        * Surface
        + (B.H_Ve * Item.T_Sup + Item.Phi_Air) / R.Air_Sum;
   begin
      return Make_State (Mass_End, Mass_Mean, Surface, Air);
   end Temperatures;

   --  (1 - exp(-x)) / x and (x - 1 + exp(-x)) / x^2 for x >= 0.
   function Phi (X : Real) return Pair is
      Sum : Real := 1.0;
   begin
      if X < 1.0 then
         for N in reverse 3 .. 20 loop
            Sum := 1.0 - X * Sum / Real (N);
         end loop;
         return [1.0 - X * 0.5 * Sum, 0.5 * Sum];
      end if;
      declare
         First : constant Real := -H.Exp_M1 (-X) / X;
      begin
         return [First, (1.0 - First) / X];
      end;
   end Phi;

   function Step_Cn
     (B : Building; Dt, Mass : Real; Item : Input) return State_Result
   is
      R      : Reduced;
      E      : constant Error := Reduce (B, Dt, Mass, Item, R);
      Change : Real;
   begin
      if E.Kind /= Ok then
         return Fail_State (E);
      end if;
      Change := R.Net * (Dt / (B.C_M + 0.5 * R.G * Dt));
      return Temperatures (B, Item, R, Mass + Change, Mass + 0.5 * Change);
   end Step_Cn;

   function Step_Exact
     (B : Building; Dt, Mass : Real; Item : Input) return State_Result
   is
      R       : Reduced;
      E       : constant Error := Reduce (B, Dt, Mass, Item, R);
      Ratio   : Real;
      Weights : Pair;
      Change  : Real;
   begin
      if E.Kind /= Ok then
         return Fail_State (E);
      end if;
      Ratio := Dt / B.C_M;
      Weights := Phi (R.G * Ratio);
      Change := R.Net * Ratio;
      return
        Temperatures
          (B,
           Item,
           R,
           Mass + Change * Weights (1),
           Mass + Change * Weights (2));
   end Step_Exact;

   function Fail_Value (E : Error) return Result
   is (Value => 0.0, Error => E);

   function Demand_Cn
     (B : Building; Dt, Mass : Real; Item : Input; Set_Air : Real)
      return Result
   is
      Free          : constant State_Result := Step_Cn (B, Dt, Mass, Item);
      R             : Reduced;
      E             : Error;
      Mass_Slope    : Real;
      Surface_Slope : Real;
      Slope         : Real;
      Power         : Real;
   begin
      if Free.Error.Kind /= Ok then
         return Fail_Value (Free.Error);
      end if;
      E := Check (Name_Set_Air'Access, Set_Air, Finite);
      if E.Kind /= Ok then
         return Fail_Value (E);
      end if;
      E := Reduce (B, Dt, Mass, Item, R);
      if E.Kind /= Ok then
         return Fail_Value (E);
      end if;
      Mass_Slope :=
        B.H_Ms
        / R.Surface_Sum
        * R.Air_Share
        * 0.5
        * Dt
        / (B.C_M + 0.5 * R.G * Dt);
      Surface_Slope := (B.H_Ms * Mass_Slope + R.Air_Share) / R.Surface_Sum;
      Slope := 1.0 / R.Air_Sum + R.Air_Share * Surface_Slope;
      Power := (Set_Air - Free.Value.Air) / Slope;
      if H.Is_Finite (Power) then
         return (Value => Power, Error => (Kind => Ok));
      end if;
      return
        Fail_Value
          ((Kind => No_Value, No_Value_Reason => Why_Overflow'Access));
   end Demand_Cn;

   function Gain_Split
     (Phi_Int, Phi_Sol, Air_Fraction, A_M, A_T, H_W, H_Surface : Real)
      return Triple_Result
   is
      E            : Error := Check (Name_Phi_Int'Access, Phi_Int, Finite);
      Rest         : Real;
      Mass_Part    : Real;
      Surface_Part : Real;
      Split        : Triple;
   begin
      if E.Kind = Ok then
         E := Check (Name_Phi_Sol'Access, Phi_Sol, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Air_Fraction'Access, Air_Fraction, Non_Negative);
      end if;
      if E.Kind = Ok and then Air_Fraction > 1.0 then
         E := Invalid (Name_Air_Fraction'Access, Why_At_Most_One'Access);
      end if;
      if E.Kind = Ok then
         E := Check (Name_A_M'Access, A_M, Positive);
      end if;
      if E.Kind = Ok then
         E := Check (Name_A_T'Access, A_T, Positive);
      end if;
      if E.Kind = Ok and then A_M > A_T then
         E := Invalid (Name_A_M'Access, Why_At_Most_At'Access);
      end if;
      if E.Kind = Ok then
         E := Check (Name_H_W'Access, H_W, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_H_Surface'Access, H_Surface, Positive);
      end if;
      if E.Kind /= Ok then
         return (Values => [others => 0.0], Error => E);
      end if;
      Rest := (1.0 - Air_Fraction) * Phi_Int + Phi_Sol;
      Mass_Part := A_M / A_T;
      Surface_Part := 1.0 - Mass_Part - H_W / (H_Surface * A_T);
      Split := [Air_Fraction * Phi_Int, Surface_Part * Rest, Mass_Part * Rest];
      for V of Split loop
         if not H.Is_Finite (V) then
            return
              (Values => [others => 0.0],
               Error  =>
                 (Kind => No_Value, No_Value_Reason => Why_Overflow'Access));
         end if;
      end loop;
      return (Values => Split, Error => (Kind => Ok));
   end Gain_Split;

   function Gain_Split
     (Phi_Int, Phi_Sol, Air_Fraction, A_M, A_T, H_W, H_Surface : U.Measured;
      Corr                                                     :
        U.Real_Array := U.No_Corr) return Measured_Triple
   is
      Plain   : constant Triple_Result :=
        Gain_Split
          (Phi_Int.Value,
           Phi_Sol.Value,
           Air_Fraction.Value,
           A_M.Value,
           A_T.Value,
           H_W.Value,
           H_Surface.Value);
      Pi      : constant Real := Phi_Int.Value;
      Ps      : constant Real := Phi_Sol.Value;
      Af      : constant Real := Air_Fraction.Value;
      Am      : constant Real := A_M.Value;
      At_V    : constant Real := A_T.Value;
      Hw      : constant Real := H_W.Value;
      Hs      : constant Real := H_Surface.Value;
      Air     : U.Real_Array (1 .. 7) := [others => 0.0];
      Surface : U.Real_Array (1 .. 7) := [others => 0.0];
      Mass    : U.Real_Array (1 .. 7) := [others => 0.0];
      Out_R   : Measured_Triple;
      Values  : constant U.Real_Array (1 .. 7) :=
        [Pi, Ps, Af, Am, At_V, Hw, Hs];
      Sd      : constant U.Real_Array (1 .. 7) :=
        [Phi_Int.Std_Dev,
         Phi_Sol.Std_Dev,
         Air_Fraction.Std_Dev,
         A_M.Std_Dev,
         A_T.Std_Dev,
         H_W.Std_Dev,
         H_Surface.Std_Dev];
      Lims    : constant U.Limit_Array (1 .. 7) :=
        [U.Unbounded,
         U.Unbounded,
         U.Unbounded,
         U.Above_Zero,
         U.Unbounded,
         U.At_Least_Zero,
         U.Above_Zero];
      Names   : constant U.Name_Array (1 .. 7) :=
        [Name_Phi_Int'Access,
         Name_Phi_Sol'Access,
         Name_Air_Fraction'Access,
         Name_A_M'Access,
         Name_A_T'Access,
         Name_H_W'Access,
         Name_H_Surface'Access];
   begin
      if Plain.Error.Kind = Ok then
         declare
            Rest   : constant Real := (1.0 - Af) * Pi + Ps;
            D_Rest : constant U.Real_Array (1 .. 7) :=
              [1.0 - Af, 1.0, -Pi, 0.0, 0.0, 0.0, 0.0];
            Mp     : constant Real := Am / At_V;
            D_Mp   : constant U.Real_Array (1 .. 7) :=
              [0.0, 0.0, 0.0, 1.0 / At_V, -Am / (At_V * At_V), 0.0, 0.0];
            Sp     : constant Real := 1.0 - Mp - Hw / (Hs * At_V);
            D_Sp   : constant U.Real_Array (1 .. 7) :=
              [0.0,
               0.0,
               0.0,
               -1.0 / At_V,
               Am / (At_V * At_V) + Hw / (Hs * At_V * At_V),
               -1.0 / (Hs * At_V),
               Hw / (Hs * Hs * At_V)];
         begin
            Air (1) := Af;
            Air (3) := Pi;
            for I in 1 .. 7 loop
               Surface (I) := D_Sp (I) * Rest + Sp * D_Rest (I);
               Mass (I) := D_Mp (I) * Rest + Mp * D_Rest (I);
            end loop;
         end;
      end if;
      for K in 1 .. 3 loop
         Out_R (K) :=
           U.Propagate
             ((if Plain.Error.Kind = Ok then Plain.Values (K) else 0.0),
              Plain.Error,
              Values,
              Sd,
              (case K is
                 when 1      => Air,
                 when 2      => Surface,
                 when others => Mass),
              Corr,
              Lims,
              Names);
      end loop;
      return Out_R;
   end Gain_Split;

end Ricemath_Energy_Basic.Generic_Iso13790;
