package body Ricemath_Energy_Basic.Generic_Fit
  with SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);
   subtype Vec is Vector_Result;
   Dp_N     : aliased constant String := "dp";
   Q_N      : aliased constant String := "q";
   T_N      : aliased constant String := "t_mean";
   E_N      : aliased constant String := "energy";
   B_N      : aliased constant String := "base";
   Fin      : aliased constant String := "must be finite";
   Pos      : aliased constant String := "must be finite and greater than 0";
   Two      : aliased constant String := "needs at least 2 points";
   Three    : aliased constant String := "needs at least 3 points";
   Dp_Len   : aliased constant String := "must have the length of dp";
   T_Len    : aliased constant String := "must have the length of t_mean";
   Equal    : aliased constant String := "all dp are equal";
   Spread   : aliased constant String := "degrees have no spread";
   Overflow : aliased constant String := "overflow";
   function Bad (N, Why : Text) return Error
   is (Invalid_Input, N, Why);
   function Missing (Why : Text) return Error
   is (No_Value, Why);
   function Check (N : Text; X : Real; Logs : Boolean := False) return Error
   is (if H.Is_Finite (X) and then (not Logs or else X > 0.0)
       then (Kind => Ok)
       else Bad (N, (if Logs then Pos'Access else Fin'Access)));
   function Pair (X, Y : Real_Array; Logs : Boolean) return Error;
   function Pair (X, Y : Real_Array; Logs : Boolean) return Error is
      Xn : constant Text := (if Logs then Dp_N'Access else T_N'Access);
      Yn : constant Text := (if Logs then Q_N'Access else E_N'Access);
      E  : Error;
   begin
      if X'Length < (if Logs then 2 else 3) then
         return Bad (Xn, (if Logs then Two'Access else Three'Access));
      elsif Y'Length /= X'Length then
         return Bad (Yn, (if Logs then Dp_Len'Access else T_Len'Access));
      end if;
      for A of X loop
         E := Check (Xn, A, Logs);
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      for A of Y loop
         E := Check (Yn, A, Logs);
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      return (Kind => Ok);
   end Pair;
   function Finish (V : Real_Array) return Error
   is (if (for all X of V => H.Is_Finite (X))
       then (Kind => Ok)
       else Missing (Overflow'Access));
   function Line
     (X, Y : Real_Array; Logs : Boolean; Base : Real; Kind : Degree_Day_Kind)
      return Vec;
   function Line
     (X, Y : Real_Array; Logs : Boolean; Base : Real; Kind : Degree_Day_Kind)
      return Vec
   is
      Count, Sx, Sy, Xx, Xy, Yy : Real := 0.0;
      Mx, My, Dx, Dy, N, R2, C  : Real;
      function Point (I : Integer) return Real
      is (if Logs
          then H.Ln (X (I))
          else
            (declare
               G : constant Real :=
                 (if Kind = Heating then Base - X (I) else X (I) - Base);
             begin
               (if G > 0.0 then G else 0.0)));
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
            Missing ((if Logs then Equal'Access else Spread'Access)));
      end if;
      N := Xy / Xx;
      R2 := (if Yy = 0.0 then 1.0 else (Xy * Xy) / (Xx * Yy));
      if R2 > 1.0 then
         R2 := 1.0;
      end if;
      C := My - N * Mx;
      if Logs then
         C := H.Exp (C);
      end if;
      return ([C, N, R2, 0.0], (Kind => Ok));
   exception
      when Constraint_Error =>
         return ([others => 0.0], Missing (Overflow'Access));
   end Line;
   function Power_Law_Fit (Dp, Q : Real_Array) return Fit_Result is
      E : constant Error := Pair (Dp, Q, True);
      V : constant Vec :=
        (if E.Kind = Ok
         then Line (Dp, Q, True, 0.0, Heating)
         else ([others => 0.0], E));
   begin
      return
        ((V.Value (1), V.Value (2), V.Value (3)),
         (if V.Error.Kind = Ok then Finish (V.Value) else V.Error));
   end Power_Law_Fit;
   function Degree_Day_Regression
     (T_Mean, Energy : Real_Array; Base : Real; Kind : Degree_Day_Kind)
      return Vector_Result
   is
      E : Error := Pair (T_Mean, Energy, False);
      V : Vec;
   begin
      if E.Kind = Ok then
         E := Check (B_N'Access, Base);
      end if;
      if E.Kind /= Ok then
         return ([others => 0.0], E);
      end if;
      V := Line (T_Mean, Energy, False, Base, Kind);
      if V.Error.Kind = Ok then
         V.Error := Finish (V.Value);
      end if;
      return V;
   end Degree_Day_Regression;
   function Variable_Base_Fit
     (T_Mean, Energy   : Real_Array;
      Kind             : Degree_Day_Kind;
      Base_Lo, Base_Hi : Real;
      Steps            : Natural) return Vector_Result
   is
      Lo_N                           : aliased constant String := "base_lo";
      Hi_N                           : aliased constant String := "base_hi";
      Steps_N                        : aliased constant String := "steps";
      Hi_Why                         : aliased constant String :=
        "must be greater than base_lo";
      Steps_Why                      : aliased constant String :=
        "needs at least 2";
      No_Base                        : aliased constant String :=
        "no base has spread";
      E                              : Error := Pair (T_Mean, Energy, False);
      Count, Index, Best             : Real := 0.0;
      Top                            : Real := -1.0;
      Width, Base, A, B, C, D, Ratio : Real;
      V                              : Vec;
      function Score (At_Base : Real) return Real is
         Fit : constant Vec := Line (T_Mean, Energy, False, At_Base, Kind);
      begin
         return (if Fit.Error.Kind = Ok then Fit.Value (3) else -1.0);
      end Score;
   begin
      if E.Kind = Ok then
         E := Check (Lo_N'Access, Base_Lo);
      end if;
      if E.Kind = Ok then
         E := Check (Hi_N'Access, Base_Hi);
      end if;
      if E.Kind = Ok and then Base_Hi <= Base_Lo then
         E := Bad (Hi_N'Access, Hi_Why'Access);
      end if;
      if E.Kind = Ok and then Steps < 2 then
         E := Bad (Steps_N'Access, Steps_Why'Access);
      end if;
      if E.Kind /= Ok then
         return ([others => 0.0], E);
      end if;
      for J in 1 .. Steps loop
         Count := Count + 1.0;
      end loop;
      Width := (Base_Hi - Base_Lo) / Count;
      for J in 0 .. Steps loop
         Base := (if J = Steps then Base_Hi else Base_Lo + Index * Width);
         Index := Index + 1.0;
         V := Line (T_Mean, Energy, False, Base, Kind);
         if V.Error.Kind = Ok and then (Top = -1.0 or else V.Value (3) > Top)
         then
            Best := Base;
            Top := V.Value (3);
         end if;
      end loop;
      if Top = -1.0 then
         return ([others => 0.0], Missing (No_Base'Access));
      end if;
      A := (if Best - Width > Base_Lo then Best - Width else Base_Lo);
      B := (if Best + Width < Base_Hi then Best + Width else Base_Hi);
      Ratio := (H.Sqrt (Real (Long_Float'(5.0))) - 1.0) * 0.5;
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
      V := Line (T_Mean, Energy, False, Base, Kind);
      if V.Error.Kind = Ok then
         V.Value := [Base, V.Value (1), V.Value (2), V.Value (3)];
         V.Error := Finish (V.Value);
      end if;
      return V;
   end Variable_Base_Fit;
end Ricemath_Energy_Basic.Generic_Fit;
