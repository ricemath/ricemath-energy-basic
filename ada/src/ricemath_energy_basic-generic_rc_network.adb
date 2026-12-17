package body Ricemath_Energy_Basic.Generic_Rc_Network
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_Net         : aliased constant String := "net";
   Name_Capacitance : aliased constant String := "capacitance";
   Name_G_Out       : aliased constant String := "g_out";
   Name_G           : aliased constant String := "g";
   Name_Dt          : aliased constant String := "dt";
   Name_State       : aliased constant String := "state";
   Name_T_Out       : aliased constant String := "t_out";
   Name_Heat        : aliased constant String := "heat";

   Why_Finite       : aliased constant String := "must be finite";
   Why_Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Negative : aliased constant String :=
     "must be finite and at least 0";
   Why_Overflow     : aliased constant String := "overflow";
   Why_Nodes        : aliased constant String := "must have at least one node";
   Why_Too_Many     : aliased constant String := "must have at most 8 nodes";
   Why_Symmetric    : aliased constant String :=
     "must be symmetric with a zero diagonal";
   Why_No_Path      : aliased constant String :=
     "a node has no path to the outside";
   Why_Singular     : aliased constant String :=
     "the network is numerically singular";

   type Rule is (Finite, Strict_Positive, Non_Negative);
   type Flags is array (1 .. Max_Nodes) of Boolean;

   type Eigen_Pair is record
      Values  : Vector;
      Vectors : Matrix;
   end record;

   function Check (Name : Text; V : Real; R : Rule) return Error;
   function Invalid (Name, Reason : Text) return Error;
   function None (Reason : Text) return Error;
   function Fail (E : Error) return Vector_Result;
   function Check_Count (N : Natural) return Error;
   function Check_Items
     (Name : Text; V : Vector; N : Natural; R : Rule) return Error;
   function Check_G (Net : Network) return Error;
   function Check_Net (Net : Network) return Error;
   function Paths (Net : Network) return Error;
   function Check_Step
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Error;
   function Conductance (Net : Network) return Matrix;
   function Solve (A0 : Matrix; B0 : Vector; N : Positive) return Vector;
   function Scaled (Net : Network) return Matrix;
   function Eigen (A0 : Matrix; N : Positive) return Eigen_Pair;
   procedure Rotate
     (M : in out Matrix; N : Positive; P, Q : Positive; C, S : Real);
   procedure Sort_Down (V : in out Vector; N : Positive);
   function Finite_Vector (V : Vector; N : Natural) return Vector_Result;
   function Mode_Z (Lambda, Start, Source, Dt : Real) return Real;

   function Invalid (Name, Reason : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Reason);

   function None (Reason : Text) return Error
   is (Kind => No_Value, No_Value_Reason => Reason);

   function Fail (E : Error) return Vector_Result
   is (Count => 0, Values => [others => 0.0], Error => E);

   function Check (Name : Text; V : Real; R : Rule) return Error is
      Good : constant Boolean :=
        (case R is
           when Finite          => H.Is_Finite (V),
           when Strict_Positive => H.Is_Finite (V) and then V > 0.0,
           when Non_Negative    => H.Is_Finite (V) and then V >= 0.0);
      Why  : constant Text :=
        (case R is
           when Finite          => Why_Finite'Access,
           when Strict_Positive => Why_Positive'Access,
           when Non_Negative    => Why_Non_Negative'Access);
   begin
      if Good then
         return (Kind => Ok);
      end if;
      return Invalid (Name, Why);
   end Check;

   function Check_Count (N : Natural) return Error is
   begin
      if N = 0 then
         return Invalid (Name_Net'Access, Why_Nodes'Access);
      end if;
      if N > Max_Nodes then
         return Invalid (Name_Net'Access, Why_Too_Many'Access);
      end if;
      return (Kind => Ok);
   end Check_Count;

   function Check_Items
     (Name : Text; V : Vector; N : Natural; R : Rule) return Error
   is
      E : Error;
   begin
      for I in 1 .. N loop
         E := Check (Name, V (I), R);
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Items;

   function Check_G (Net : Network) return Error is
      E : Error;
      N : constant Positive := Net.Count;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            E := Check (Name_G'Access, Net.G (I, J), Non_Negative);
            if E.Kind /= Ok then
               return E;
            end if;
            if abs (Net.G (I, J) - Net.G (J, I)) > 0.0
              or else (I = J and then Net.G (I, J) > 0.0)
            then
               return Invalid (Name_G'Access, Why_Symmetric'Access);
            end if;
         end loop;
      end loop;
      return (Kind => Ok);
   end Check_G;

   function Check_Net (Net : Network) return Error is
      E : Error := Check_Count (Net.Count);
   begin
      if E.Kind = Ok then
         E :=
           Check_Items
             (Name_Capacitance'Access,
              Net.Capacitance,
              Net.Count,
              Strict_Positive);
      end if;
      if E.Kind = Ok then
         E :=
           Check_Items (Name_G_Out'Access, Net.G_Out, Net.Count, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check_G (Net);
      end if;
      return E;
   end Check_Net;

   function Paths (Net : Network) return Error is
      N       : constant Positive := Net.Count;
      Reached : Flags := [others => False];
      Before  : Flags;
      Sweep   : Natural := 0;
   begin
      for I in 1 .. N loop
         Reached (I) := Net.G_Out (I) > 0.0;
      end loop;
      while Sweep < N loop
         Sweep := Sweep + 1;
         Before := Reached;
         for I in 1 .. N loop
            for J in 1 .. N loop
               if Before (J) and then Net.G (I, J) > 0.0 then
                  Reached (I) := True;
               end if;
            end loop;
         end loop;
      end loop;
      for I in 1 .. N loop
         if not Reached (I) then
            return None (Why_No_Path'Access);
         end if;
      end loop;
      return (Kind => Ok);
   end Paths;

   function Check_Step
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Error
   is
      E : Error := Check_Net (Net);
   begin
      if E.Kind = Ok then
         E := Check (Name_Dt'Access, Dt, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check_Items (Name_State'Access, State, Net.Count, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_T_Out'Access, T_Out, Finite);
      end if;
      if E.Kind = Ok then
         E := Check_Items (Name_Heat'Access, Heat, Net.Count, Finite);
      end if;
      return E;
   end Check_Step;

   function Conductance (Net : Network) return Matrix is
      K        : Matrix := [others => [others => 0.0]];
      Diagonal : Real;
      N        : constant Positive := Net.Count;
   begin
      for I in 1 .. N loop
         Diagonal := Net.G_Out (I);
         for J in 1 .. N loop
            Diagonal := Diagonal + Net.G (I, J);
            K (I, J) := -Net.G (I, J);
         end loop;
         K (I, I) := Diagonal;
      end loop;
      return K;
   end Conductance;

   function Solve (A0 : Matrix; B0 : Vector; N : Positive) return Vector is
      A      : Matrix := A0;
      B      : Vector := B0;
      X      : Vector := [others => 0.0];
      Factor : Real;
      Sum    : Real;
   begin
      for P in 1 .. N loop
         for I in P + 1 .. N loop
            Factor := A (I, P) / A (P, P);
            for J in P .. N loop
               A (I, J) := A (I, J) - Factor * A (P, J);
            end loop;
            B (I) := B (I) - Factor * B (P);
         end loop;
      end loop;
      for I in reverse 1 .. N loop
         Sum := B (I);
         for J in I + 1 .. N loop
            Sum := Sum - A (I, J) * X (J);
         end loop;
         X (I) := Sum / A (I, I);
      end loop;
      return X;
   end Solve;

   function Scaled (Net : Network) return Matrix is
      K    : constant Matrix := Conductance (Net);
      Root : Vector := [others => 0.0];
      S    : Matrix := [others => [others => 0.0]];
      N    : constant Positive := Net.Count;
   begin
      for I in 1 .. N loop
         Root (I) := H.Sqrt (Net.Capacitance (I));
      end loop;
      for I in 1 .. N loop
         for J in 1 .. N loop
            S (I, J) := K (I, J) / Root (I) / Root (J);
         end loop;
      end loop;
      return S;
   end Scaled;

   procedure Rotate
     (M : in out Matrix; N : Positive; P, Q : Positive; C, S : Real)
   is
      A, B : Real;
   begin
      for I in 1 .. N loop
         A := M (I, P);
         B := M (I, Q);
         M (I, P) := C * A - S * B;
         M (I, Q) := S * A + C * B;
      end loop;
   end Rotate;

   --  Eigenvalues and eigenvectors (columns) by Jacobi rotations.
   function Eigen (A0 : Matrix; N : Positive) return Eigen_Pair is
      A, V    : Matrix := [others => [others => 0.0]];
      Values  : Vector := [others => 0.0];
      Off     : Real;
      Size    : Real;
      Theta   : Real;
      Root    : Real;
      T_Rot   : Real;
      C       : Real;
      S       : Real;
      App     : Real;
      Aqq     : Real;
      X       : Real;
      Y       : Real;
      Rotated : Boolean;
      Sweep   : Natural := 0;
   begin
      A := A0;
      for I in 1 .. N loop
         V (I, I) := 1.0;
      end loop;
      while Sweep < 60 loop
         Sweep := Sweep + 1;
         Rotated := False;
         for P in 1 .. N loop
            for Q in P + 1 .. N loop
               Off := A (P, Q);
               Size := H.Sqrt (abs A (P, P)) * H.Sqrt (abs A (Q, Q));
               if abs Off > H.Epsilon * Size and then abs Off >= H.Min_Positive
               then
                  Rotated := True;
                  Theta := (A (Q, Q) - A (P, P)) / (2.0 * Off);
                  Root := abs Theta + H.Sqrt (Theta * Theta + 1.0);
                  if Theta < 0.0 then
                     T_Rot := -1.0 / Root;
                  else
                     T_Rot := 1.0 / Root;
                  end if;
                  C := 1.0 / H.Sqrt (T_Rot * T_Rot + 1.0);
                  S := T_Rot * C;
                  App := A (P, P) - T_Rot * Off;
                  Aqq := A (Q, Q) + T_Rot * Off;
                  Rotate (A, N, P, Q, C, S);
                  for J in 1 .. N loop
                     X := A (J, P);
                     Y := A (J, Q);
                     A (P, J) := X;
                     A (Q, J) := Y;
                  end loop;
                  A (P, P) := App;
                  A (Q, Q) := Aqq;
                  A (P, Q) := 0.0;
                  A (Q, P) := 0.0;
                  Rotate (V, N, P, Q, C, S);
               end if;
            end loop;
         end loop;
         exit when not Rotated;
      end loop;
      for I in 1 .. N loop
         Values (I) := A (I, I);
      end loop;
      return (Values => Values, Vectors => V);
   end Eigen;

   function Finite_Vector (V : Vector; N : Natural) return Vector_Result is
   begin
      for I in 1 .. N loop
         if not H.Is_Finite (V (I)) then
            return Fail (None (Why_Overflow'Access));
         end if;
      end loop;
      return (Count => N, Values => V, Error => (Kind => Ok));
   end Finite_Vector;

   function Steady
     (Net : Network; T_Out : Real; Heat : Vector) return Vector_Result
   is
      E : Error := Check_Net (Net);
      U : Vector;
   begin
      if E.Kind = Ok then
         E := Check (Name_T_Out'Access, T_Out, Finite);
      end if;
      if E.Kind = Ok then
         E := Check_Items (Name_Heat'Access, Heat, Net.Count, Finite);
      end if;
      if E.Kind = Ok then
         E := Paths (Net);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      U := Solve (Conductance (Net), Heat, Net.Count);
      for I in 1 .. Net.Count loop
         U (I) := T_Out + U (I);
      end loop;
      return Finite_Vector (U, Net.Count);
   end Steady;

   procedure Sort_Down (V : in out Vector; N : Positive) is
      Key : Real;
      J   : Natural;
   begin
      for I in 2 .. N loop
         Key := V (I);
         J := I - 1;
         while J >= 1 and then V (J) < Key loop
            V (J + 1) := V (J);
            J := J - 1;
         end loop;
         V (J + 1) := Key;
      end loop;
   end Sort_Down;

   function Time_Constants (Net : Network) return Vector_Result is
      E    : Error := Check_Net (Net);
      Pair : Eigen_Pair;
      Tau  : Vector := [others => 0.0];
      N    : Positive;
   begin
      if E.Kind = Ok then
         E := Paths (Net);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      N := Net.Count;
      Pair := Eigen (Scaled (Net), N);
      for I in 1 .. N loop
         Tau (I) := 1.0 / Pair.Values (I);
      end loop;
      Sort_Down (Tau, N);
      for I in 1 .. N loop
         if Tau (I) <= 0.0 then
            return Fail (None (Why_Singular'Access));
         end if;
      end loop;
      return Finite_Vector (Tau, N);
   end Time_Constants;

   function Mode_Z (Lambda, Start, Source, Dt : Real) return Real is
      X, Gain : Real;
   begin
      if Lambda > 0.0 then
         X := Lambda * Dt;
      else
         X := 0.0;
      end if;
      if X > 0.0 then
         Gain := -H.Exp_M1 (-X) / X;
      else
         Gain := 1.0;
      end if;
      return H.Exp (-X) * Start + Gain * Dt * Source;
   end Mode_Z;

   function Step_Exact
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Vector_Result
   is
      E      : constant Error := Check_Step (Net, Dt, State, T_Out, Heat);
      N      : Positive;
      Pair   : Eigen_Pair;
      Root   : Vector := [others => 0.0];
      Y      : Vector := [others => 0.0];
      Start  : Real;
      Source : Real;
      Z      : Real;
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      N := Net.Count;
      for I in 1 .. N loop
         Root (I) := H.Sqrt (Net.Capacitance (I));
      end loop;
      Pair := Eigen (Scaled (Net), N);
      for Mode in 1 .. N loop
         Start := 0.0;
         Source := 0.0;
         for I in 1 .. N loop
            Start :=
              Start + Pair.Vectors (I, Mode) * Root (I) * (State (I) - T_Out);
            Source := Source + Pair.Vectors (I, Mode) * Heat (I) / Root (I);
         end loop;
         Z := Mode_Z (Pair.Values (Mode), Start, Source, Dt);
         for I in 1 .. N loop
            Y (I) := Y (I) + Pair.Vectors (I, Mode) * Z;
         end loop;
      end loop;
      for I in 1 .. N loop
         Y (I) := T_Out + Y (I) / Root (I);
      end loop;
      return Finite_Vector (Y, N);
   end Step_Exact;

   function Step_Cn
     (Net : Network; Dt : Real; State : Vector; T_Out : Real; Heat : Vector)
      return Vector_Result
   is
      E          : constant Error := Check_Step (Net, Dt, State, T_Out, Heat);
      N          : Positive;
      K          : Matrix;
      Left       : Matrix := [others => [others => 0.0]];
      Right      : Vector := [others => 0.0];
      Flow       : Real;
      Step_Delta : Vector;
      Step_Out   : Vector := [others => 0.0];
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      N := Net.Count;
      K := Conductance (Net);
      for I in 1 .. N loop
         Flow := Heat (I);
         for J in 1 .. N loop
            Flow := Flow - K (I, J) * (State (J) - T_Out);
            Left (I, J) := 0.5 * Dt * K (I, J);
         end loop;
         Left (I, I) := Left (I, I) + Net.Capacitance (I);
         Right (I) := Dt * Flow;
      end loop;
      Step_Delta := Solve (Left, Right, N);
      for I in 1 .. N loop
         Step_Out (I) := State (I) + Step_Delta (I);
      end loop;
      return Finite_Vector (Step_Out, N);
   end Step_Cn;

end Ricemath_Energy_Basic.Generic_Rc_Network;
