with Ricemath_Energy_Basic.Notes;

package body Ricemath_Energy_Basic.Generic_Daily
  with SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);
   Lo_Name    : aliased constant String := "t_min";
   Hi_Name    : aliased constant String := "t_max";
   Next_Name  : aliased constant String := "t_min_next";
   Base_Name  : aliased constant String := "base";
   Finite_Why : aliased constant String := "must be finite";
   Hi_Why     : aliased constant String := "must be at least t_min";
   Next_Why   : aliased constant String := "must be at most t_max";
   Overflow   : aliased constant String := "overflow";
   Quarter_64 : constant Long_Float := 0.25;
   Quarter    : constant Real := Real (Quarter_64);
   function Bad (Name, Why : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Why);
   function Inputs (Lo, Hi, Next, Base : Real; Double : Boolean) return Error
   is (if not H.Is_Finite (Lo)
       then Bad (Lo_Name'Access, Finite_Why'Access)
       elsif not H.Is_Finite (Hi)
       then Bad (Hi_Name'Access, Finite_Why'Access)
       elsif Hi < Lo
       then Bad (Hi_Name'Access, Hi_Why'Access)
       elsif Double and then not H.Is_Finite (Next)
       then Bad (Next_Name'Access, Finite_Why'Access)
       elsif Double and then Next > Hi
       then Bad (Next_Name'Access, Next_Why'Access)
       elsif not H.Is_Finite (Base)
       then Bad (Base_Name'Access, Finite_Why'Access)
       else (Kind => Ok));
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (V, (Kind => Ok))
       else (0.0, (Kind => No_Value, No_Value_Reason => Overflow'Access)));
   function Triangle (Lo, Hi, Base : Real) return Real
   is (if Base <= Lo
       then 0.5 * Lo + 0.5 * Hi - Base
       elsif Base >= Hi
       then 0.0
       else
         (declare
            Height : constant Real := Hi - Base;
          begin
            Height * Height / (2.0 * (Hi - Lo))));
   function Daily
     (Lo, Hi, Next, Base : Real;
      Method             : Natural;
      Heating, Double    : Boolean := False) return Result;
   function Daily
     (Lo, Hi, Next, Base : Real;
      Method             : Natural;
      Heating, Double    : Boolean := False) return Result
   is
      E       : constant Error := Inputs (Lo, Hi, Next, Base, Double);
      Mean, V : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Mean := 0.5 * Lo + 0.5 * Hi;
      if Method = 2 then
         V :=
           (if Heating
            then Triangle (-Hi, -Lo, -Base)
            else Triangle (Lo, Hi, Base));
         if Double then
            V :=
              0.5
              * V
              + 0.5
                * (if Heating
                   then Triangle (-Hi, -Next, -Base)
                   else Triangle (Next, Hi, Base));
         end if;
      elsif Method = 0 then
         V := (if Heating then Base - Mean else Mean - Base);
         V := (if V > 0.0 then V else 0.0);
      elsif Heating then
         V :=
           (if Hi <= Base
            then Base - Mean
            elsif Mean <= Base
            then 0.5 * (Base - Lo) - Quarter * (Hi - Base)
            elsif Lo < Base
            then Quarter * (Base - Lo)
            else 0.0);
      else
         V :=
           (if Lo >= Base
            then Mean - Base
            elsif Mean >= Base
            then 0.5 * (Hi - Base) - Quarter * (Base - Lo)
            elsif Hi > Base
            then Quarter * (Hi - Base)
            else 0.0);
      end if;
      return Finish (V);
   end Daily;
   function Hdd_Mean (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 0, True));
   function Cdd_Mean (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 0));
   function Hdd_Met_Office (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 1, True));
   function Cdd_Met_Office (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 1));
   function Hdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 2, True));
   function Cdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 2));
   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min_Next, Base, 2, True, True));
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min_Next, Base, 2, False, True));
   --  Measured calls: port of src/daily/uncertainty.rs. Kinds: 0 and 1 single
   --  triangle, 2 and 3 double triangle, 4 and 5 mean, 6 and 7 Met Office
   --  (even kinds heating, odd kinds cooling).
   package Nt renames Ricemath_Energy_Basic.Notes;
   use type Nt.Note_Kind;

   Collapsed_Why : aliased constant String :=
     "t_min, t_max and base have direction-dependent slopes at a collapsed"
     & " day";

   subtype Vec is U.Real_Array (1 .. 4);
   type Candidates is array (1 .. 4) of Vec;
   type Flags is array (1 .. 4) of Boolean;

   --  Deviation of the output for a gradient, N inputs.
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

   function Allowed
     (Kind, Region, Nominal : Natural; Reach : Flags) return Boolean;

   function Allowed
     (Kind, Region, Nominal : Natural; Reach : Flags) return Boolean is
   begin
      if Kind in 4 .. 5 then
         return Region < 2 and then (Region = Nominal or else Reach (1));
      elsif Kind < 4 then
         return
           Region /= 2
           and then (Region = Nominal
                     or else (Reach (1) and then Region <= 1)
                     or else (Reach (3) and then (Region in 1 | 3)));
      end if;
      return
        Region = Nominal
        or else (case Region is
                   when 0      => Reach (1),
                   when 1      => Reach (1) or else Reach (2),
                   when 2      => Reach (2) or else Reach (3),
                   when others => Reach (3));
   end Allowed;

   procedure Slopes
     (Kind, Region : Natural; Width, Height : Real; Low, High : out Real);

   procedure Slopes
     (Kind, Region : Natural; Width, Height : Real; Low, High : out Real)
   is
      F : Real;
   begin
      if Kind in 4 .. 5 then
         Low := (if Region = 0 then 0.5 else 0.0);
         High := Low;
      elsif Kind >= 6 then
         case Region is
            when 0      =>
               Low := 0.5;
               High := 0.5;

            when 1      =>
               Low := 0.25;
               High := 0.5;

            when 2      =>
               Low := 0.0;
               High := 0.25;

            when others =>
               Low := 0.0;
               High := 0.0;
         end case;
      elsif Region = 0 then
         Low := 0.5;
         High := 0.5;
      elsif Region = 3 then
         Low := 0.0;
         High := 0.0;
      else
         F :=
           (if Width > 0.0
            then Real'Min (Real'Max (Height / Width, 0.0), 1.0)
            else 0.0);
         Low := 0.5 * F * F;
         High := F - 0.5 * F * F;
      end if;
   end Slopes;

   --  Private helpers of Half: the same tests, in the same order.
   function Seam_Of (Kind, J : Natural; Lo, Hi, Mean : Real) return Real
   is (if Kind in 4 .. 5
       then Mean
       elsif J = 1
       then Lo
       elsif J = 2
       then (if Kind >= 6 then Mean else Hi)
       else Hi);

   procedure Seam_Slopes (Kind, J : Natural; Slope_L, Slope_H : out Real);

   procedure Seam_Slopes (Kind, J : Natural; Slope_L, Slope_H : out Real) is
   begin
      if Kind in 4 .. 5 or else (Kind >= 6 and then J = 2) then
         Slope_L := -0.5;
         Slope_H := -0.5;
      elsif J = 1 then
         Slope_L := -1.0;
         Slope_H := 0.0;
      else
         Slope_L := 0.0;
         Slope_H := -1.0;
      end if;
   end Seam_Slopes;

   function Nominal_Of
     (Kind : Natural; Lo, Hi, Mean, Base : Real) return Natural;

   function Nominal_Of
     (Kind : Natural; Lo, Hi, Mean, Base : Real) return Natural is
   begin
      if Kind in 4 .. 5 then
         return (if Base >= Mean then 1 else 0);
      elsif Base <= Lo then
         return 0;
      elsif Base >= Hi then
         return 3;
      elsif Kind >= 6 and then Base >= Mean then
         return 2;
      else
         return 1;
      end if;
   end Nominal_Of;

   function Collapsed
     (Kind : Natural; Width, Width_U, Base, Mean, Mean_U : Real) return Boolean
   is (Kind not in 4 .. 5
       and then Width <= 2.0 * Width_U
       and then abs (Base - Mean) <= 2.0 * Mean_U
       and then (Width_U > 0.0 or else Mean_U > 0.0));

   --  One half of a day: the candidate gradients and the note. Unavail is set
   --  for the collapsed day.
   procedure Half
     (Kind         : Natural;
      Lo, Hi, Base : Real;
      Lo_Index     : Positive;
      Double       : Boolean;
      Sd           : Vec;
      Corr         : U.Real_Array;
      N            : Natural;
      Cand         : out Candidates;
      Has          : out Flags;
      Note         : in out Nt.Note;
      Unavail      : out Boolean);

   procedure Half
     (Kind         : Natural;
      Lo, Hi, Base : Real;
      Lo_Index     : Positive;
      Double       : Boolean;
      Sd           : Vec;
      Corr         : U.Real_Array;
      N            : Natural;
      Cand         : out Candidates;
      Has          : out Flags;
      Note         : in out Nt.Note;
      Unavail      : out Boolean)
   is
      Width            : constant Real := Hi - Lo;
      Mean             : constant Real := 0.5 * Lo + 0.5 * Hi;
      Base_Index       : constant Positive := (if Double then 4 else 3);
      function Decision (Low, High : Real) return Vec;
      function Decision (Low, High : Real) return Vec is
         G : Vec := [others => 0.0];
      begin
         G (Lo_Index) := Low;
         G (2) := High;
         G (Base_Index) := -Low - High;
         return G;
      end Decision;
      Width_U          : constant Real :=
        Dev (Decision (-1.0, 1.0), Sd, Corr, N);
      Mean_U           : constant Real :=
        Dev (Decision (-0.5, -0.5), Sd, Corr, N);
      Reach            : Flags := [others => False];
      Nominal          : Natural;
      Low, High        : Real;
      Du               : Real;
      Seam             : Real;
      Slope_L, Slope_H : Real;
   begin
      goto Skip;
      <<Skip>>
      Cand := [others => [others => 0.0]];
      Has := [others => False];
      Unavail := False;
      if Width_U > 0.0 and then Width <= 2.0 * Width_U then
         Note :=
           (Kind   => Nt.Near_Limit,
            Input  => (if Lo_Index = 1 then 2 else 3),
            Name   =>
              (if Lo_Index = 1 then Hi_Name'Access else Next_Name'Access),
            Reason => null);
      end if;
      if Collapsed (Kind, Width, Width_U, Base, Mean, Mean_U) then
         Unavail := True;
         return;
      end if;
      for J in 1 .. 3 loop
         Seam := Seam_Of (Kind, J, Lo, Hi, Mean);
         Seam_Slopes (Kind, J, Slope_L, Slope_H);
         Du := Dev (Decision (Slope_L, Slope_H), Sd, Corr, N);
         if Du > 0.0 and then abs (Base - Seam) <= 2.0 * Du then
            Reach (J) := True;
            Note :=
              (Kind   => Nt.Near_Limit,
               Input  => Base_Index,
               Name   => Base_Name'Access,
               Reason => null);
         end if;
      end loop;
      Nominal := Nominal_Of (Kind, Lo, Hi, Mean, Base);
      for Region in 0 .. 3 loop
         if Allowed (Kind, Region, Nominal, Reach) then
            Slopes (Kind, Region, Width, Hi - Base, Low, High);
            if Kind mod 2 = 0 then
               Low := Low - 0.5;
               High := High - 0.5;
            end if;
            Cand (Region + 1) := Decision (Low, High);
            Has (Region + 1) := True;
         end if;
      end loop;
   end Half;

   function Run
     (Kind  : Natural;
      Plain : Result;
      V     : Vec;
      Sd_In : Vec;
      N     : Natural;
      Corr  : U.Real_Array) return U.Measured_Result;

   function Run
     (Kind  : Natural;
      Plain : Result;
      V     : Vec;
      Sd_In : Vec;
      N     : Natural;
      Corr  : U.Real_Array) return U.Measured_Result
   is
      Double   : constant Boolean := Kind in 2 .. 3;
      Base     : constant Real := (if Double then V (4) else V (3));
      Names    : constant U.Name_Array (1 .. 4) :=
        [Lo_Name'Access,
         Hi_Name'Access,
         (if Double then Next_Name'Access else Base_Name'Access),
         Base_Name'Access];
      C1, C2   : Candidates;
      H1, H2   : Flags := [others => False];
      N1, N2   : Nt.Note;
      Un1, Un2 : Boolean := False;
      Best     : Vec := [others => 0.0];
      Largest  : Real := -1.0;
      G        : Vec;
      Size     : Real;
      Res      : U.Measured_Result (N);
      Note     : Nt.Note;
   begin
      if Plain.Error.Kind /= Ok then
         return
           U.Propagate
             (Plain.Value,
              Plain.Error,
              V (1 .. N),
              Sd_In (1 .. N),
              [1 .. N => 0.0],
              Corr,
              [1 .. N => U.Unbounded],
              Names (1 .. N));
      end if;
      for I in 1 .. N loop
         if not (H.Is_Finite (Sd_In (I)) and then Sd_In (I) >= 0.0) then
            return
              U.Propagate
                (Plain.Value,
                 Plain.Error,
                 V (1 .. N),
                 Sd_In (1 .. N),
                 [1 .. N => 0.0],
                 Corr,
                 [1 .. N => U.Unbounded],
                 Names (1 .. N));
         end if;
      end loop;
      Half
        (Kind, V (1), V (2), Base, 1, Double, Sd_In, Corr, N, C1, H1, N1, Un1);
      if Double then
         Half
           (Kind,
            V (3),
            V (2),
            Base,
            3,
            True,
            Sd_In,
            Corr,
            N,
            C2,
            H2,
            N2,
            Un2);
      else
         H2 (1) := True;
      end if;
      for A in 1 .. 4 loop
         for B in 1 .. 4 loop
            if H1 (A) and then H2 (B) then
               G := C1 (A);
               if Double then
                  for I in 1 .. 4 loop
                     G (I) := 0.5 * G (I) + 0.5 * C2 (B) (I);
                  end loop;
               end if;
               Size := Dev (G, Sd_In, Corr, N);
               if Size > Largest then
                  Largest := Size;
                  Best := G;
               end if;
            end if;
         end loop;
      end loop;
      Res :=
        U.Propagate
          (Plain.Value,
           Plain.Error,
           V (1 .. N),
           Sd_In (1 .. N),
           Best (1 .. N),
           Corr,
           [1 .. N => U.Unbounded],
           Names (1 .. N));
      if Res.Error.Kind /= Ok then
         return Res;
      end if;
      Note := (if N2.Kind /= Nt.None then N2 else N1);
      if Un1 or else Un2 then
         Note :=
           (Kind   => Nt.Unavailable,
            Input  => 0,
            Name   => null,
            Reason => Collapsed_Why'Access);
      end if;
      Res.Note := Note;
      return Res;
   end Run;

   function Three
     (Kind               : Natural;
      Plain              : Result;
      T_Min, T_Max, Base : U.Measured;
      Corr               : U.Real_Array) return U.Measured_Result
   is (Run
         (Kind,
          Plain,
          [T_Min.Value, T_Max.Value, Base.Value, 0.0],
          [T_Min.Std_Dev, T_Max.Std_Dev, Base.Std_Dev, 0.0],
          3,
          Corr));

   function Hdd_Mean
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (4,
          Hdd_Mean (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));
   function Cdd_Mean
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (5,
          Cdd_Mean (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));
   function Hdd_Met_Office
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (6,
          Hdd_Met_Office (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));
   function Cdd_Met_Office
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (7,
          Cdd_Met_Office (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));
   function Hdd_Single_Triangle
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (0,
          Hdd_Single_Triangle (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));
   function Cdd_Single_Triangle
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Three
         (1,
          Cdd_Single_Triangle (T_Min.Value, T_Max.Value, Base.Value),
          T_Min,
          T_Max,
          Base,
          Corr));

   function Four
     (Kind                           : Natural;
      Plain                          : Result;
      T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array) return U.Measured_Result
   is (Run
         (Kind,
          Plain,
          [T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value],
          [T_Min.Std_Dev, T_Max.Std_Dev, T_Min_Next.Std_Dev, Base.Std_Dev],
          4,
          Corr));

   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Four
         (2,
          Hdd_Double_Triangle
            (T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value),
          T_Min,
          T_Max,
          T_Min_Next,
          Base,
          Corr));
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result
   is (Four
         (3,
          Cdd_Double_Triangle
            (T_Min.Value, T_Max.Value, T_Min_Next.Value, Base.Value),
          T_Min,
          T_Max,
          T_Min_Next,
          Base,
          Corr));
end Ricemath_Energy_Basic.Generic_Daily;
