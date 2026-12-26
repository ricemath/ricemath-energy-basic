with Ricemath_Energy_Basic.Notes;

package body Ricemath_Energy_Basic.Generic_Sine
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_T_Min   : aliased constant String := "t_min";
   Name_T_Max   : aliased constant String := "t_max";
   Name_Next    : aliased constant String := "t_min_next";
   Name_Base    : aliased constant String := "base";
   Name_Upper   : aliased constant String := "upper";
   Why_Finite   : aliased constant String := "must be finite";
   Why_Max      : aliased constant String := "must be at least t_min";
   Why_Next     : aliased constant String := "must be at most t_max";
   Why_Upper    : aliased constant String := "must be greater than base";
   Why_Overflow : aliased constant String := "overflow";

   function Bad (Name, Why : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Why);

   --  check_day, then (double) t_min_next, then base, as in src/sine.rs.
   function Day_Inputs
     (Lo, Hi, Next, Base : Real; Double : Boolean) return Error
   is (if not H.Is_Finite (Lo)
       then Bad (Name_T_Min'Access, Why_Finite'Access)
       elsif not H.Is_Finite (Hi)
       then Bad (Name_T_Max'Access, Why_Finite'Access)
       elsif Hi < Lo
       then Bad (Name_T_Max'Access, Why_Max'Access)
       elsif Double and then not H.Is_Finite (Next)
       then Bad (Name_Next'Access, Why_Finite'Access)
       elsif Double and then Next > Hi
       then Bad (Name_Next'Access, Why_Next'Access)
       elsif not H.Is_Finite (Base)
       then Bad (Name_Base'Access, Why_Finite'Access)
       else (Kind => Ok));

   --  The upper cutoff check, after the ordinary arguments.
   function Upper_Input (Base, Upper : Real) return Error
   is (if not H.Is_Finite (Upper)
       then Bad (Name_Upper'Access, Why_Finite'Access)
       elsif Upper <= Base
       then Bad (Name_Upper'Access, Why_Upper'Access)
       else (Kind => Ok));

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (V, (Kind => Ok))
       else (0.0, (Kind => No_Value, No_Value_Reason => Why_Overflow'Access)));

   function Not_Finite return Real;
   function Heating (Lo, Hi, Base : Real) return Real;
   function Cooling (Lo, Hi, Base : Real) return Real;
   function Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Real;
   function Single_Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Result;
   function Double_Cutoff
     (Lo, Hi, Next, Base, Upper : Real; Vertical : Boolean) return Result;

   --  A value that is not finite, the stand-in for asin outside [-1, 1].
   function Not_Finite return Real is
      V : Real := H.Max;
   begin
      V := V * V;
      return V;
   end Not_Finite;

   function Asin (S : Real) return Real
   is (if abs S > 1.0 then Not_Finite else H.Asin (S));

   function Heating (Lo, Hi, Base : Real) return Real is
      Mean : constant Real := H.Half * Lo + H.Half * Hi;
      Amp  : constant Real := H.Half * Hi - H.Half * Lo;
   begin
      if Base >= Hi then
         return Base - Mean;
      elsif Base <= Lo then
         return 0.0;
      end if;
      declare
         S       : constant Real := (Base - Mean) / Amp;
         Th      : constant Real := Asin (S);
         Cs      : constant Real := H.Sqrt ((1.0 - S) * (1.0 + S));
         Half_Pi : constant Real := H.Pi * H.Half;
      begin
         return ((Base - Mean) * (Half_Pi + Th) + Amp * Cs) / H.Pi;
      end;
   end Heating;

   function Cooling (Lo, Hi, Base : Real) return Real is
      Mean : constant Real := H.Half * Lo + H.Half * Hi;
      Amp  : constant Real := H.Half * Hi - H.Half * Lo;
   begin
      if Base <= Lo then
         return Mean - Base;
      elsif Base >= Hi then
         return 0.0;
      end if;
      declare
         S       : constant Real := (Base - Mean) / Amp;
         Th      : constant Real := Asin (S);
         Cs      : constant Real := H.Sqrt ((1.0 - S) * (1.0 + S));
         Half_Pi : constant Real := H.Pi * H.Half;
      begin
         return ((Mean - Base) * (Half_Pi - Th) + Amp * Cs) / H.Pi;
      end;
   end Cooling;

   --  Cutoff cooling after the checks; Vertical removes the capped part.
   function Cutoff (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Real
   is
      Horizontal : constant Real :=
        Cooling (Lo, Hi, Base) - Cooling (Lo, Hi, Upper);
      Mean       : constant Real := H.Half * Lo + H.Half * Hi;
      Amp        : constant Real := H.Half * Hi - H.Half * Lo;
      Fraction   : Real;
   begin
      if not Vertical or else Upper >= Hi then
         return Horizontal;
      end if;
      if Upper < Lo then
         Fraction := 1.0;
      else
         Fraction := (H.Pi * H.Half - Asin ((Upper - Mean) / Amp)) / H.Pi;
      end if;
      return Horizontal - (Upper - Base) * Fraction;
   end Cutoff;

   function Hdd_Single_Sine (T_Min, T_Max, Base : Real) return Result is
      E : constant Error := Day_Inputs (T_Min, T_Max, 0.0, Base, False);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Heating (T_Min, T_Max, Base));
   end Hdd_Single_Sine;

   function Cdd_Single_Sine (T_Min, T_Max, Base : Real) return Result is
      E : constant Error := Day_Inputs (T_Min, T_Max, 0.0, Base, False);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Cooling (T_Min, T_Max, Base));
   end Cdd_Single_Sine;

   function Hdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is
      E : constant Error := Day_Inputs (T_Min, T_Max, T_Min_Next, Base, True);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Heating (T_Min, T_Max, Base)
           + H.Half * Heating (T_Min_Next, T_Max, Base));
   end Hdd_Double_Sine;

   function Cdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is
      E : constant Error := Day_Inputs (T_Min, T_Max, T_Min_Next, Base, True);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Cooling (T_Min, T_Max, Base)
           + H.Half * Cooling (T_Min_Next, T_Max, Base));
   end Cdd_Double_Sine;

   function Single_Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Result
   is
      E : Error := Day_Inputs (Lo, Hi, 0.0, Base, False);
   begin
      if E.Kind = Ok then
         E := Upper_Input (Base, Upper);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Cutoff (Lo, Hi, Base, Upper, Vertical));
   end Single_Cutoff;

   function Double_Cutoff
     (Lo, Hi, Next, Base, Upper : Real; Vertical : Boolean) return Result
   is
      E : Error := Day_Inputs (Lo, Hi, Next, Base, True);
   begin
      if E.Kind = Ok then
         E := Upper_Input (Base, Upper);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Cutoff (Lo, Hi, Base, Upper, Vertical)
           + H.Half * Cutoff (Next, Hi, Base, Upper, Vertical));
   end Double_Cutoff;

   function Cdd_Single_Sine_Horizontal
     (T_Min, T_Max, Base, Upper : Real) return Result
   is (Single_Cutoff (T_Min, T_Max, Base, Upper, False));

   function Cdd_Single_Sine_Vertical
     (T_Min, T_Max, Base, Upper : Real) return Result
   is (Single_Cutoff (T_Min, T_Max, Base, Upper, True));

   function Cdd_Double_Sine_Horizontal
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result
   is (Double_Cutoff (T_Min, T_Max, T_Min_Next, Base, Upper, False));

   function Cdd_Double_Sine_Vertical
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result
   is (Double_Cutoff (T_Min, T_Max, T_Min_Next, Base, Upper, True));

   --  Measured calls: port of src/sine/uncertainty.rs. Kinds: 1 heating,
   --  2 cooling, 3 horizontal cutoff, 4 vertical cutoff.
   package Nt renames Ricemath_Energy_Basic.Notes;
   use type Nt.Note_Kind;

   Name_Input    : aliased constant String := "input";
   Collapsed_Why : aliased constant String :=
     "t_min, t_max and the base or upper limit have direction-dependent"
     & " slopes at a collapsed day";
   No_Slope_Why  : aliased constant String :=
     "input has no finite single derivative";

   subtype Vec is U.Real_Array (1 .. 5);
   subtype G3 is U.Real_Array (1 .. 3);
   subtype G4 is U.Real_Array (1 .. 4);
   type Places is array (1 .. 4) of Natural;
   type Boolean_Pair is array (1 .. 2) of Boolean;
   type Candidates is array (1 .. 3) of Vec;
   type Flags is array (1 .. 3) of Boolean;

   --  Deviation of a linear form with gradient G over N inputs.
   function Dev (G, Sd : Vec; Corr : U.Real_Array; N : Natural) return Real;

   function Dev (G, Sd : Vec; Corr : U.Real_Array; N : Natural) return Real is
      Var : Real := 0.0;
      T   : Real;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            T := G (I) * Sd (I) * (G (J) * Sd (J));
            if Corr'Length = 0 then
               if I /= J then
                  T := 0.0;
               end if;
            elsif T /= 0.0 then
               T := T * Corr (Corr'First + (I - 1) * N + (J - 1));
            end if;
            Var := Var + T;
         end loop;
      end loop;
      return (if Var > 0.0 then H.Sqrt (Var) else 0.0);
   end Dev;

   --  Gradient of one day (min, max, base) at X.
   function Day (Heat : Boolean; Lo, Hi, X : Real) return G3;

   function Day (Heat : Boolean; Lo, Hi, X : Real) return G3 is
      Half_Pi            : constant Real := H.Pi * H.Half;
      D_Mean, D_Amp, D_X : Real;
      S, Th, Cs          : Real;
   begin
      if (Heat and then X >= Hi) then
         D_Mean := -1.0;
         D_Amp := 0.0;
         D_X := 1.0;
      elsif (not Heat and then X <= Lo) then
         D_Mean := 1.0;
         D_Amp := 0.0;
         D_X := -1.0;
      elsif (Heat and then X <= Lo) or else (not Heat and then X >= Hi) then
         D_Mean := 0.0;
         D_Amp := 0.0;
         D_X := 0.0;
      else
         S := (X - 0.5 * Lo - 0.5 * Hi) / (0.5 * Hi - 0.5 * Lo);
         Th := H.Asin (S);
         Cs := H.Sqrt ((1.0 - S) * (1.0 + S));
         if Heat then
            D_Mean := -(Half_Pi + Th) / H.Pi;
            D_Amp := Cs / H.Pi;
            D_X := (Half_Pi + Th) / H.Pi;
         else
            D_Mean := (Half_Pi - Th) / H.Pi;
            D_Amp := Cs / H.Pi;
            D_X := -(Half_Pi - Th) / H.Pi;
         end if;
      end if;
      return [0.5 * D_Mean - 0.5 * D_Amp, 0.5 * D_Mean + 0.5 * D_Amp, D_X];
   end Day;

   --  The day gradient with a zero for the absent upper limit.
   function Day_Grad (Heat : Boolean; Lo, Hi, X : Real) return G4;

   function Day_Grad (Heat : Boolean; Lo, Hi, X : Real) return G4 is
      D : constant G3 := Day (Heat, Lo, Hi, X);
   begin
      return [D (1), D (2), D (3), 0.0];
   end Day_Grad;

   --  Gradient (min, max, base, upper) of the cutoff in one region.
   function Cutoff_Grad
     (Vertical : Boolean; Region : Natural; Lo, Hi, Base, Upper : Real)
      return G4;

   function Cutoff_Grad
     (Vertical : Boolean; Region : Natural; Lo, Hi, Base, Upper : Real)
      return G4
   is
      B                       : constant G3 := Day (False, Lo, Hi, Base);
      T                       : constant G3 := Day (False, Lo, Hi, Upper);
      Hz                      : constant G4 :=
        [B (1) - T (1), B (2) - T (2), B (3), -T (3)];
      Gap                     : constant Real := Upper - Base;
      W, Amp, Uc, S, Frac, Cs : Real;
      Ds_Lo, Ds_Hi, Ds_Up     : Real;
      V                       : G4;
      function D_Frac (Ds : Real) return Real
      is (if Ds = 0.0 then 0.0 else -Ds / (H.Pi * Cs));
   begin
      if not Vertical or else Region = 2 then
         return Hz;
      end if;
      if Region = 0 then
         V := [0.0, 0.0, -1.0, 1.0];
      else
         W := Hi - Lo;
         Amp := 0.5 * Hi - 0.5 * Lo;
         Uc := Real'Min (Real'Max (Upper, Lo), Hi);
         S :=
           Real'Min (Real'Max ((Uc - 0.5 * Lo - 0.5 * Hi) / Amp, -1.0), 1.0);
         Frac := (0.5 * H.Pi - H.Asin (S)) / H.Pi;
         Cs := H.Sqrt ((1.0 - S) * (1.0 + S));
         Ds_Lo := -2.0 * (Hi - Uc) / (W * W);
         Ds_Hi := -2.0 * (Uc - Lo) / (W * W);
         Ds_Up := 1.0 / Amp;
         V :=
           [Gap * D_Frac (Ds_Lo),
            Gap * D_Frac (Ds_Hi),
            -Frac,
            Frac + Gap * D_Frac (Ds_Up)];
      end if;
      return [Hz (1) - V (1), Hz (2) - V (2), Hz (3) - V (3), Hz (4) - V (4)];
   end Cutoff_Grad;

   --  Places a day gradient in the input order with a weight.
   function Embed
     (G : G4; At_P : Places; Weight : Real; N : Natural) return Vec;

   function Embed
     (G : G4; At_P : Places; Weight : Real; N : Natural) return Vec
   is
      Out_V : Vec := [others => 0.0];
   begin
      for I in 1 .. 4 loop
         if At_P (I) /= 0 and then At_P (I) <= N then
            Out_V (At_P (I)) := Out_V (At_P (I)) + Weight * G (I);
         end if;
      end loop;
      return Out_V;
   end Embed;

   --  Private helpers of Run: the same tests, in the same order.
   function Seam_Grad (Slot, K : Positive) return G4
   is (if K = 1
       then (if Slot = 3 then [-1.0, 0.0, 1.0, 0.0] else [-1.0, 0.0, 0.0, 1.0])
       else
         (if Slot = 3 then [0.0, -1.0, 1.0, 0.0] else [0.0, -1.0, 0.0, 1.0]));

   function Is_Collapsed
     (Width, Width_U, P, Mean, Mean_U : Real) return Boolean
   is (Width <= 2.0 * Width_U
       and then abs (P - Mean) <= 2.0 * Mean_U
       and then (Width_U > 0.0 or else Mean_U > 0.0));

   function Sd_Valid (Sd : Vec; N : Positive) return Boolean;

   function Sd_Valid (Sd : Vec; N : Positive) return Boolean is
   begin
      for I in 1 .. N loop
         if not (H.Is_Finite (Sd (I)) and then Sd (I) >= 0.0) then
            return False;
         end if;
      end loop;
      return True;
   end Sd_Valid;

   function Run
     (Kind   : Positive;
      Double : Boolean;
      Plain  : Result;
      V, Sd  : Vec;
      N      : Positive;
      Corr   : U.Real_Array) return U.Measured_Result;

   function Run
     (Kind   : Positive;
      Double : Boolean;
      Plain  : Result;
      V, Sd  : Vec;
      N      : Positive;
      Corr   : U.Real_Array) return U.Measured_Result
   is
      Cut           : constant Boolean := Kind >= 3;
      Weight        : constant Real := (if Double then 0.5 else 1.0);
      Names         : constant U.Name_Array (1 .. 5) :=
        (if Double
         then
           [Name_T_Min'Access,
            Name_T_Max'Access,
            Name_Next'Access,
            Name_Base'Access,
            Name_Upper'Access]
         else
           [Name_T_Min'Access,
            Name_T_Max'Access,
            Name_Base'Access,
            Name_Upper'Access,
            Name_Input'Access]);
      Warn          : Nt.Note;
      Unavail       : Boolean := False;
      Reason        : Nt.Name_Access := null;
      First, Second : Candidates := [others => [others => 0.0]];
      Has1, Has2    : Flags := [others => False];
      Best          : Vec := [others => 0.0];
      Largest       : Real := -1.0;
      G             : Vec;
      Size          : Real;
      Res           : U.Measured_Result (N);

      procedure Warn_At (Pos : Positive);

      procedure Warn_At (Pos : Positive) is
      begin
         if Warn.Kind = Nt.None then
            Warn :=
              (Kind   => Nt.Near_Limit,
               Input  => Pos,
               Name   => Names (Pos),
               Reason => null);
         end if;
      end Warn_At;

      function Dev4 (G : G4; At_P : Places) return Real
      is (Dev (Embed (G, At_P, 1.0, N), Sd, Corr, N));

      function Val (At_P : Places; K : Positive) return Real
      is (if At_P (K) = 0 then 0.0 else V (At_P (K)));

      procedure Joins
        (Half_No : Natural; At_P : Places; Reach : out Boolean_Pair);

      procedure Joins
        (Half_No : Natural; At_P : Places; Reach : out Boolean_Pair)
      is
         Lo                    : constant Real := Val (At_P, 1);
         Hi                    : constant Real := Val (At_P, 2);
         Base                  : constant Real := Val (At_P, 3);
         Upper                 : constant Real := Val (At_P, 4);
         Width                 : constant Real := Hi - Lo;
         Mean                  : constant Real := 0.5 * Lo + 0.5 * Hi;
         Width_U               : constant Real :=
           Dev4 ([-1.0, 1.0, 0.0, 0.0], At_P);
         Gap_U                 : constant Real :=
           Dev4 ([0.0, 0.0, -1.0, 1.0], At_P);
         P, Seam, Du, Mean_U   : Real;
         To_Lo, To_Hi, To_Mean : G4;
      begin
         Reach := [others => False];
         if Width_U > 0.0 and then Width <= 2.0 * Width_U then
            Warn_At (if Half_No = 0 then 2 else 3);
         end if;
         for Slot in 3 .. (if Cut then 4 else 3) loop
            P := (if Slot = 3 then Base else Upper);
            To_Lo := Seam_Grad (Slot, 1);
            To_Hi := Seam_Grad (Slot, 2);
            for K in 1 .. 2 loop
               Seam := (if K = 1 then Lo else Hi);
               Du := Dev4 ((if K = 1 then To_Lo else To_Hi), At_P);
               if Du > 0.0 and then abs (P - Seam) <= 2.0 * Du then
                  Warn_At (At_P (Slot));
                  if Slot = 4 then
                     Reach (K) := True;
                  end if;
               end if;
            end loop;
            To_Mean := [-0.5, -0.5, 0.0, 0.0];
            To_Mean (Slot) := 1.0;
            Mean_U := Dev4 (To_Mean, At_P);
            if Is_Collapsed (Width, Width_U, P, Mean, Mean_U) then
               Unavail := True;
               Reason := Collapsed_Why'Access;
               return;
            end if;
         end loop;
         if Cut and then Gap_U > 0.0 and then Upper - Base <= 2.0 * Gap_U then
            Warn_At (At_P (4));
         end if;
      end Joins;

      procedure Half
        (Half_No : Natural; Cand : out Candidates; Has : out Flags);

      procedure Half
        (Half_No : Natural; Cand : out Candidates; Has : out Flags)
      is
         Lo_At     : constant Positive := (if Half_No = 0 then 1 else 3);
         Base_At   : constant Positive := (if Double then 4 else 3);
         At_P      : constant Places :=
           [Lo_At, 2, Base_At, (if Cut then Base_At + 1 else 0)];
         Reach     : Boolean_Pair;
         Lo        : constant Real := Val (At_P, 1);
         Hi        : constant Real := Val (At_P, 2);
         Base      : constant Real := Val (At_P, 3);
         Upper     : constant Real := Val (At_P, 4);
         Nominal   : Natural;
         Low, High : Boolean;
         At_Join   : Real;
         Wanted    : Boolean;
      begin
         Cand := [others => [others => 0.0]];
         Has := [others => False];
         Joins (Half_No, At_P, Reach);
         if Unavail then
            return;
         end if;
         if Kind = 4 then
            Nominal := (if Upper >= Hi then 2 elsif Upper >= Lo then 1 else 0);
            Low := Reach (1) and then Nominal <= 1;
            High := Reach (2) and then Nominal >= 1;
            At_Join :=
              (if Reach (1) then Lo elsif Reach (2) then Hi else Upper);
            for Region in 0 .. 2 loop
               Wanted :=
                 Region = Nominal
                 or else (case Region is
                            when 0      => Low,
                            when 1      => Low or else High,
                            when others => High);
               if Wanted then
                  Cand (Region + 1) :=
                    Embed
                      (Cutoff_Grad (True, Region, Lo, Hi, Base, At_Join),
                       At_P,
                       Weight,
                       N);
                  Has (Region + 1) := True;
               end if;
            end loop;
         else
            Cand (1) :=
              Embed
                ((if Cut
                  then Cutoff_Grad (False, 2, Lo, Hi, Base, Upper)
                  else Day_Grad (Kind = 1, Lo, Hi, Base)),
                 At_P,
                 Weight,
                 N);
            Has (1) := True;
         end if;
      end Half;
      procedure Combine;

      procedure Combine is
      begin
         for A in 1 .. 3 loop
            for B in 1 .. 3 loop
               if Has1 (A) and then Has2 (B) then
                  G := First (A);
                  if Double then
                     for I in 1 .. N loop
                        G (I) := G (I) + Second (B) (I);
                     end loop;
                  end if;
                  for I in 1 .. N loop
                     if not H.Is_Finite (G (I)) and then Sd (I) > 0.0 then
                        Unavail := True;
                        Reason := No_Slope_Why'Access;
                     end if;
                  end loop;
                  Size := Dev (G, Sd, Corr, N);
                  if Size > Largest then
                     Largest := Size;
                     Best := G;
                  end if;
               end if;
            end loop;
         end loop;
      end Combine;

   begin
      if Plain.Error.Kind /= Ok then
         return
           U.Propagate
             (Plain.Value,
              Plain.Error,
              V (1 .. N),
              Sd (1 .. N),
              [1 .. N => 0.0],
              Corr,
              [1 .. N => U.Unbounded],
              Names (1 .. N));
      end if;
      if not Sd_Valid (Sd, N) then
         return
           U.Propagate
             (Plain.Value,
              Plain.Error,
              V (1 .. N),
              Sd (1 .. N),
              [1 .. N => 0.0],
              Corr,
              [1 .. N => U.Unbounded],
              Names (1 .. N));
      end if;
      Half (0, First, Has1);
      if Double and then not Unavail then
         Half (1, Second, Has2);
      else
         Has2 (1) := True;
      end if;
      if not Unavail then
         Combine;
      end if;
      Res :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           V (1 .. N),
           Sd (1 .. N),
           (if Unavail then [1 .. N => 0.0] else Best (1 .. N)),
           Corr,
           [1 .. N => U.Unbounded],
           Names (1 .. N));
      if Res.Error.Kind /= Ok then
         return Res;
      end if;
      Res.Note :=
        (if Unavail
         then
           (Kind => Nt.Unavailable, Input => 0, Name => null, Reason => Reason)
         else Warn);
      return Res;
   end Run;

   function Hdd_Single_Sine
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (1,
          False,
          Hdd_Single_Sine (T_Min.Value, T_Max.Value, Base.Value),
          [T_Min.Value, T_Max.Value, Base.Value, 0.0, 0.0],
          [T_Min.Std_Dev, T_Max.Std_Dev, Base.Std_Dev, 0.0, 0.0],
          3,
          Corr));

   function Cdd_Single_Sine
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (2,
          False,
          Cdd_Single_Sine (T_Min.Value, T_Max.Value, Base.Value),
          [T_Min.Value, T_Max.Value, Base.Value, 0.0, 0.0],
          [T_Min.Std_Dev, T_Max.Std_Dev, Base.Std_Dev, 0.0, 0.0],
          3,
          Corr));

   function Hdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (1,
          True,
          Hdd_Double_Sine
            (T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value),
          [T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value, 0.0],
          [T_Min.Std_Dev,
           T_Max.Std_Dev,
           T_Min_Next.Std_Dev,
           Base.Std_Dev,
           0.0],
          4,
          Corr));

   function Cdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (2,
          True,
          Cdd_Double_Sine
            (T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value),
          [T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value, 0.0],
          [T_Min.Std_Dev,
           T_Max.Std_Dev,
           T_Min_Next.Std_Dev,
           Base.Std_Dev,
           0.0],
          4,
          Corr));

   function Cdd_Single_Sine_Horizontal
     (T_Min, T_Max, Base, Upper : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (3,
          False,
          Cdd_Single_Sine_Horizontal
            (T_Min.Value, T_Max.Value, Base.Value, Upper.Value),
          [T_Min.Value, T_Max.Value, Base.Value, Upper.Value, 0.0],
          [T_Min.Std_Dev, T_Max.Std_Dev, Base.Std_Dev, Upper.Std_Dev, 0.0],
          4,
          Corr));

   function Cdd_Single_Sine_Vertical
     (T_Min, T_Max, Base, Upper : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (4,
          False,
          Cdd_Single_Sine_Vertical
            (T_Min.Value, T_Max.Value, Base.Value, Upper.Value),
          [T_Min.Value, T_Max.Value, Base.Value, Upper.Value, 0.0],
          [T_Min.Std_Dev, T_Max.Std_Dev, Base.Std_Dev, Upper.Std_Dev, 0.0],
          4,
          Corr));

   function Cdd_Double_Sine_Horizontal
     (T_Min, T_Max, T_Min_Next, Base, Upper : U.Measured;
      Corr                                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (3,
          True,
          Cdd_Double_Sine_Horizontal
            (T_Min.Value,
             T_Max.Value,
             T_Min_Next.Value,
             Base.Value,
             Upper.Value),
          [T_Min.Value,
           T_Max.Value,
           T_Min_Next.Value,
           Base.Value,
           Upper.Value],
          [T_Min.Std_Dev,
           T_Max.Std_Dev,
           T_Min_Next.Std_Dev,
           Base.Std_Dev,
           Upper.Std_Dev],
          5,
          Corr));

   function Cdd_Double_Sine_Vertical
     (T_Min, T_Max, T_Min_Next, Base, Upper : U.Measured;
      Corr                                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Run
         (4,
          True,
          Cdd_Double_Sine_Vertical
            (T_Min.Value,
             T_Max.Value,
             T_Min_Next.Value,
             Base.Value,
             Upper.Value),
          [T_Min.Value,
           T_Max.Value,
           T_Min_Next.Value,
           Base.Value,
           Upper.Value],
          [T_Min.Std_Dev,
           T_Max.Std_Dev,
           T_Min_Next.Std_Dev,
           Base.Std_Dev,
           Upper.Std_Dev],
          5,
          Corr));

end Ricemath_Energy_Basic.Generic_Sine;
