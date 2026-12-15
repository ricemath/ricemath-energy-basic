package body Ricemath_Energy_Basic.Generic_Fit
  with SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);
   Dp_Name      : aliased constant String := "dp";
   Q_Name       : aliased constant String := "q";
   T_Name       : aliased constant String := "t_mean";
   E_Name       : aliased constant String := "energy";
   Base_Name    : aliased constant String := "base";
   Lo_Name      : aliased constant String := "base_lo";
   Hi_Name      : aliased constant String := "base_hi";
   Steps_Name   : aliased constant String := "steps";
   Finite_Why   : aliased constant String := "must be finite";
   Positive_Why : aliased constant String :=
     "must be finite and greater than 0";
   Two_Why      : aliased constant String := "needs at least 2 points";
   Three_Why    : aliased constant String := "needs at least 3 points";
   Dp_Length    : aliased constant String := "must have the length of dp";
   T_Length     : aliased constant String := "must have the length of t_mean";
   Equal_Dp     : aliased constant String := "all dp are equal";
   Spread       : aliased constant String := "degrees have no spread";
   No_Base      : aliased constant String := "no base has spread";
   Overflow     : aliased constant String := "overflow";
   Hi_Why       : aliased constant String := "must be greater than base_lo";
   Steps_Why    : aliased constant String := "needs at least 2";
   function Bad (Name, Why : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Why);
   function Missing (Why : Text) return Error
   is (Kind => No_Value, No_Value_Reason => Why);
   function Check
     (Name : Text; V : Real; Positive : Boolean := False) return Error
   is (if H.Is_Finite (V) and then (not Positive or else V > 0.0)
       then (Kind => Ok)
       else
         Bad
           (Name,
            (if Positive then Positive_Why'Access else Finite_Why'Access)));
   function Pair (X, Y : Real_Array; Logs : Boolean) return Error;
   function Pair (X, Y : Real_Array; Logs : Boolean) return Error is
      X_Name : constant Text :=
        (if Logs then Dp_Name'Access else T_Name'Access);
      Y_Name : constant Text :=
        (if Logs then Q_Name'Access else E_Name'Access);
      E      : Error;
   begin
      if X'Length < (if Logs then 2 else 3) then
         return
           Bad (X_Name, (if Logs then Two_Why'Access else Three_Why'Access));
      elsif Y'Length /= X'Length then
         return
           Bad (Y_Name, (if Logs then Dp_Length'Access else T_Length'Access));
      end if;
      for V of X loop
         E := Check (X_Name, V, Logs);
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      for V of Y loop
         E := Check (Y_Name, V, Logs);
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      return (Kind => Ok);
   end Pair;
   function Centered
     (X, Y : Real_Array; Logs : Boolean; Base : Real; Kind : Degree_Day_Kind)
      return Vector_Result;
   function Centered
     (X, Y : Real_Array; Logs : Boolean; Base : Real; Kind : Degree_Day_Kind)
      return Vector_Result
   is
      Count, Sx, Sy, Xx, Xy, Yy : Real := 0.0;
      Mx, My, Dx, Dy, Slope, R2 : Real;
      function Point (I : Integer) return Real;
      function Point (I : Integer) return Real is
         Gap : Real;
      begin
         if Logs then
            return H.Ln (X (I));
         end if;
         Gap := (if Kind = Heating then Base - X (I) else X (I) - Base);
         return (if Gap > 0.0 then Gap else 0.0);
      end Point;
      function Value (I : Integer) return Real
      is (if Logs then H.Ln (Y (I)) else Y (I));
   begin
      for J in 0 .. X'Length - 1 loop
         Count := Count + 1.0;
         Sx := Sx + Point (X'First + J);
         Sy := Sy + Value (Y'First + J);
      end loop;
      Mx := Sx / Count;
      My := Sy / Count;
      for J in 0 .. X'Length - 1 loop
         Dx := Point (X'First + J) - Mx;
         Dy := Value (Y'First + J) - My;
         Xx := Xx + Dx * Dx;
         Xy := Xy + Dx * Dy;
         Yy := Yy + Dy * Dy;
      end loop;
      if Xx = 0.0 then
         return
           ([others => 0.0],
            Missing ((if Logs then Equal_Dp'Access else Spread'Access)));
      end if;
      Slope := Xy / Xx;
      R2 := (if Yy = 0.0 then 1.0 else (Xy * Xy) / (Xx * Yy));
      if R2 > 1.0 then
         R2 := 1.0;
      end if;
      return ([My - Slope * Mx, Slope, R2, 0.0], (Kind => Ok));
   end Centered;
   function Finish (V : Real_Array) return Error;
   function Finish (V : Real_Array) return Error is
   begin
      for X of V loop
         if not H.Is_Finite (X) then
            return Missing (Overflow'Access);
         end if;
      end loop;
      return (Kind => Ok);
   end Finish;
   function Power_Law_Fit (Dp, Q : Real_Array) return Fit_Result is
      E : Error := Pair (Dp, Q, True);
      V : Vector_Result;
      C : Real;
   begin
      if E.Kind /= Ok then
         return ((0.0, 0.0, 0.0), E);
      end if;
      V := Centered (Dp, Q, True, 0.0, Heating);
      if V.Error.Kind /= Ok then
         return ((0.0, 0.0, 0.0), V.Error);
      end if;
      C := H.Exp (V.Value (1));
      E := Finish ([C, V.Value (2), V.Value (3)]);
      return ((C, V.Value (2), V.Value (3)), E);
   exception
      when Constraint_Error =>
         return ((0.0, 0.0, 0.0), Missing (Overflow'Access));
   end Power_Law_Fit;
   function Degree_Day_Regression
     (T_Mean, Energy : Real_Array; Base : Real; Kind : Degree_Day_Kind)
      return Vector_Result
   is
      E : Error := Pair (T_Mean, Energy, False);
      V : Vector_Result;
   begin
      if E.Kind = Ok then
         E := Check (Base_Name'Access, Base);
      end if;
      if E.Kind /= Ok then
         return ([others => 0.0], E);
      end if;
      V := Centered (T_Mean, Energy, False, Base, Kind);
      if V.Error.Kind = Ok then
         V.Error := Finish (V.Value);
      end if;
      return V;
   end Degree_Day_Regression;
   function Search
     (X, Y   : Real_Array;
      Kind   : Degree_Day_Kind;
      Lo, Hi : Real;
      Steps  : Natural) return Vector_Result;
   function Search
     (X, Y   : Real_Array;
      Kind   : Degree_Day_Kind;
      Lo, Hi : Real;
      Steps  : Natural) return Vector_Result
   is
      Count, Index, Best      : Real := 0.0;
      Top                     : Real := -1.0;
      Found                   : Boolean := False;
      Width, Base, A, B, C, D : Real;
      Ratio                   : constant Real :=
        (H.Sqrt (Real (Long_Float'(5.0))) - 1.0) * 0.5;
      V                       : Vector_Result;
      function At_Base (Base : Real) return Vector_Result
      is (Centered (X, Y, False, Base, Kind));
      function Score (Base : Real) return Real;
      function Score (Base : Real) return Real is
         R : constant Vector_Result := At_Base (Base);
      begin
         return (if R.Error.Kind = Ok then R.Value (3) else -1.0);
      end Score;
   begin
      for J in 1 .. Steps loop
         Count := Count + 1.0;
      end loop;
      Width := (Hi - Lo) / Count;
      for J in 0 .. Steps loop
         Base := (if J = Steps then Hi else Lo + Index * Width);
         Index := Index + 1.0;
         V := At_Base (Base);
         if V.Error.Kind = Ok and then (not Found or else V.Value (3) > Top)
         then
            Found := True;
            Best := Base;
            Top := V.Value (3);
         end if;
      end loop;
      if not Found then
         return ([others => 0.0], Missing (No_Base'Access));
      end if;
      A := (if Best - Width > Lo then Best - Width else Lo);
      B := (if Best + Width < Hi then Best + Width else Hi);
      for J in 1 .. 60 loop
         C := B - (B - A) * Ratio;
         D := A + (B - A) * Ratio;
         if Score (C) > Score (D) then
            B := D;
         else
            A := C;
         end if;
      end loop;
      Base := (A + B) * 0.5;
      V := At_Base (Base);
      if V.Error.Kind /= Ok then
         return V;
      end if;
      V.Value := [Base, V.Value (1), V.Value (2), V.Value (3)];
      V.Error := Finish (V.Value);
      return V;
   end Search;
   function Variable_Base_Fit
     (T_Mean, Energy   : Real_Array;
      Kind             : Degree_Day_Kind;
      Base_Lo, Base_Hi : Real;
      Steps            : Natural) return Vector_Result
   is
      E : Error := Pair (T_Mean, Energy, False);
   begin
      if E.Kind = Ok then
         E := Check (Lo_Name'Access, Base_Lo);
      end if;
      if E.Kind = Ok then
         E := Check (Hi_Name'Access, Base_Hi);
      end if;
      if E.Kind = Ok and then Base_Hi <= Base_Lo then
         E := Bad (Hi_Name'Access, Hi_Why'Access);
      end if;
      if E.Kind = Ok and then Steps < 2 then
         E := Bad (Steps_Name'Access, Steps_Why'Access);
      end if;
      if E.Kind /= Ok then
         return ([others => 0.0], E);
      end if;
      return Search (T_Mean, Energy, Kind, Base_Lo, Base_Hi, Steps);
   end Variable_Base_Fit;
end Ricemath_Energy_Basic.Generic_Fit;
