package body Ricemath_Energy_Basic.Generic_Balance
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   C24 : constant Long_Float := 24.0;

   Name_T_Set       : aliased constant String := "t_set";
   Name_Gains       : aliased constant String := "gains";
   Name_Ua          : aliased constant String := "ua";
   Name_Degree_Days : aliased constant String := "degree_days";
   Name_Efficiency  : aliased constant String := "efficiency";
   Name_Energy      : aliased constant String := "energy";

   Why_Finite       : aliased constant String := "must be finite";
   Why_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Negative : aliased constant String :=
     "must be finite and at least 0";

   Why_Balance : aliased constant String :=
     "balance-point temperature is not finite";
   Why_Energy  : aliased constant String := "degree-day energy is not finite";
   Why_Ua      : aliased constant String :=
     "heat loss coefficient is not finite";

   type Rule is (Finite, Positive, Non_Negative);

   function Check (Name : Text; V : Real; R : Rule) return Error;
   function Finite_Result (V : Real; Why : Text) return Result;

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
   function Finite_Result (V : Real; Why : Text) return Result is
   begin
      if H.Is_Finite (V) then
         return (Value => V, Error => (Kind => Ok));
      end if;
      return
        (Value => 0.0, Error => (Kind => No_Value, No_Value_Reason => Why));
   end Finite_Result;

   function Failed (E : Error) return Result
   is (Value => 0.0, Error => E);

   function Balance_Point (T_Set, Gains, Ua : Real) return Result is
      E : Error := Check (Name_T_Set'Access, T_Set, Finite);
   begin
      if E.Kind = Ok then
         E := Check (Name_Gains'Access, Gains, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Ua'Access, Ua, Positive);
      end if;
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Result (T_Set - Gains / Ua, Why_Balance'Access);
   end Balance_Point;

   function Degree_Day_Energy
     (Ua, Degree_Days, Efficiency : Real) return Result
   is
      E : Error := Check (Name_Ua'Access, Ua, Non_Negative);
   begin
      if E.Kind = Ok then
         E := Check (Name_Degree_Days'Access, Degree_Days, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Efficiency'Access, Efficiency, Positive);
      end if;
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return
        Finite_Result
          (Real (C24) * Ua * Degree_Days / Efficiency, Why_Energy'Access);
   end Degree_Day_Energy;

   function Ua_From_Energy
     (Energy, Degree_Days, Efficiency : Real) return Result
   is
      E : Error := Check (Name_Energy'Access, Energy, Non_Negative);
   begin
      if E.Kind = Ok then
         E := Check (Name_Degree_Days'Access, Degree_Days, Positive);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Efficiency'Access, Efficiency, Positive);
      end if;
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return
        Finite_Result
          (Energy * Efficiency / (Real (C24) * Degree_Days), Why_Ua'Access);
   end Ua_From_Energy;

   --  Measured calls. The nominal call is the plain call, so the value and
   --  the nominal errors are those of the plain function.

   function Balance_Point
     (T_Set, Gains, Ua : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Balance_Point (T_Set.Value, Gains.Value, Ua.Value);
      G     : U.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G := [1.0, -1.0 / Ua.Value, Gains.Value / (Ua.Value * Ua.Value)];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [T_Set.Value, Gains.Value, Ua.Value],
           [T_Set.Std_Dev, Gains.Std_Dev, Ua.Std_Dev],
           G,
           Corr,
           [U.Unbounded, U.Unbounded, U.Above_Zero],
           [Name_T_Set'Access, Name_Gains'Access, Name_Ua'Access]);
   end Balance_Point;

   function Degree_Day_Energy
     (Ua, Degree_Days, Efficiency : U.Measured;
      Corr                        : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Degree_Day_Energy (Ua.Value, Degree_Days.Value, Efficiency.Value);
      G     : U.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G :=
           [Real (C24) * Degree_Days.Value / Efficiency.Value,
            Real (C24) * Ua.Value / Efficiency.Value,
            -(Real (C24)
              * Ua.Value
              * Degree_Days.Value
              / (Efficiency.Value * Efficiency.Value))];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Ua.Value, Degree_Days.Value, Efficiency.Value],
           [Ua.Std_Dev, Degree_Days.Std_Dev, Efficiency.Std_Dev],
           G,
           Corr,
           [U.At_Least_Zero, U.At_Least_Zero, U.Above_Zero],
           [Name_Ua'Access, Name_Degree_Days'Access, Name_Efficiency'Access]);
   end Degree_Day_Energy;

   function Ua_From_Energy
     (Energy, Degree_Days, Efficiency : U.Measured;
      Corr                            : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is
      Plain : constant Result :=
        Ua_From_Energy (Energy.Value, Degree_Days.Value, Efficiency.Value);
      G     : U.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Error.Kind = Ok then
         G :=
           [Efficiency.Value / (Real (C24) * Degree_Days.Value),
            -(Energy.Value
              * Efficiency.Value
              / (Real (C24) * Degree_Days.Value * Degree_Days.Value)),
            Energy.Value / (Real (C24) * Degree_Days.Value)];
      end if;
      return
        U.Propagate
          (Plain.Value,
           Plain.Error,
           [Energy.Value, Degree_Days.Value, Efficiency.Value],
           [Energy.Std_Dev, Degree_Days.Std_Dev, Efficiency.Std_Dev],
           G,
           Corr,
           [U.At_Least_Zero, U.Above_Zero, U.Above_Zero],
           [Name_Energy'Access,
            Name_Degree_Days'Access,
            Name_Efficiency'Access]);
   end Ua_From_Energy;

end Ricemath_Energy_Basic.Generic_Balance;
