with Ricemath_Energy_Basic.Generic_Balance;
with Ricemath_Energy_Basic.Generic_Monthly;

package body Ricemath_Energy_Basic.Whole_Task
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package B is new Generic_Balance (Real);
   package M is new Generic_Monthly (Real);
   package H is new Generic_Float_Helpers (Real);

   Days               : constant Months :=
     [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
   Means_Name         : aliased constant String := "mean_temperatures";
   Sigmas_Name        : aliased constant String := "daily_sigmas";
   Gains_Name         : aliased constant String := "gains";
   Ua_Name            : aliased constant String := "ua";
   Efficiency_Name    : aliased constant String := "efficiency";
   Degree_Days_Name   : aliased constant String := "degree_days_year";
   Positive_Reason    : aliased constant String :=
     "must be finite and greater than 0";
   Nonnegative_Reason : aliased constant String :=
     "must be finite and at least 0";
   Power_Reason       : aliased constant String := "mean power is not finite";
   type Reasons is array (1 .. 12) of Text;
   Finite_Reasons     : constant Reasons :=
     [new String'("month 1 must be finite"),
      new String'("month 2 must be finite"),
      new String'("month 3 must be finite"),
      new String'("month 4 must be finite"),
      new String'("month 5 must be finite"),
      new String'("month 6 must be finite"),
      new String'("month 7 must be finite"),
      new String'("month 8 must be finite"),
      new String'("month 9 must be finite"),
      new String'("month 10 must be finite"),
      new String'("month 11 must be finite"),
      new String'("month 12 must be finite")];
   Positive_Reasons   : constant Reasons :=
     [new String'("month 1 must be finite and greater than 0"),
      new String'("month 2 must be finite and greater than 0"),
      new String'("month 3 must be finite and greater than 0"),
      new String'("month 4 must be finite and greater than 0"),
      new String'("month 5 must be finite and greater than 0"),
      new String'("month 6 must be finite and greater than 0"),
      new String'("month 7 must be finite and greater than 0"),
      new String'("month 8 must be finite and greater than 0"),
      new String'("month 9 must be finite and greater than 0"),
      new String'("month 10 must be finite and greater than 0"),
      new String'("month 11 must be finite and greater than 0"),
      new String'("month 12 must be finite and greater than 0")];

   function Rename (E : Error) return Error;

   function Rename (E : Error) return Error is
   begin
      if E.Kind = Invalid_Input and then E.Name.all = "degree_days" then
         return (Invalid_Input, Degree_Days_Name'Access, E.Reason);
      end if;
      return E;
   end Rename;

   function Heating_Energy_From_Degree_Days
     (Degree_Days_Year, Ua, Efficiency : Real) return Energy_Result
   is
      Heat   : constant B.Result :=
        B.Degree_Day_Energy (Ua, Degree_Days_Year, 1.0);
      Energy : B.Result;
   begin
      if Heat.Error.Kind /= Ok then
         return (0.0, 0.0, Rename (Heat.Error));
      end if;
      Energy := B.Degree_Day_Energy (Ua, Degree_Days_Year, Efficiency);
      if Energy.Error.Kind /= Ok then
         return (0.0, 0.0, Rename (Energy.Error));
      end if;
      return (Heat.Value / 1000.0, Energy.Value / 1000.0, (Kind => Ok));
   end Heating_Energy_From_Degree_Days;

   function Heating_Energy_Year
     (Mean_Temperatures, Daily_Sigmas : Months;
      Leap_Year                       : Boolean;
      T_Set, Gains, Ua, Efficiency    : Real) return Year_Result
   is
      Y      : Heating_Year;
      E      : Error := (Kind => Ok);
      Base   : B.Result;
      Dd     : M.Result;
      Energy : B.Result;
      Totals : Energy_Result;
      Count  : Real := 0.0;
      D      : Real;
   begin
      for I in Months'Range loop
         if not H.Is_Finite (Mean_Temperatures (I)) then
            return
              (Value => <>,
               Error =>
                 (Invalid_Input, Means_Name'Access, Finite_Reasons (I)));
         end if;
      end loop;
      for I in Months'Range loop
         if not H.Is_Finite (Daily_Sigmas (I)) or else Daily_Sigmas (I) <= 0.0
         then
            return
              (Value => <>,
               Error =>
                 (Invalid_Input, Sigmas_Name'Access, Positive_Reasons (I)));
         end if;
      end loop;
      --  Balance_Point validates T_Set before the remaining scalar inputs.
      Base := B.Balance_Point (T_Set, 0.0, 1.0);
      if Base.Error.Kind /= Ok then
         E := Base.Error;
      elsif not H.Is_Finite (Gains) or else Gains < 0.0 then
         E := (Invalid_Input, Gains_Name'Access, Nonnegative_Reason'Access);
      elsif not H.Is_Finite (Ua) or else Ua <= 0.0 then
         E := (Invalid_Input, Ua_Name'Access, Positive_Reason'Access);
      elsif not H.Is_Finite (Efficiency) or else Efficiency <= 0.0 then
         E := (Invalid_Input, Efficiency_Name'Access, Positive_Reason'Access);
      end if;
      if E.Kind /= Ok then
         return (Value => <>, Error => E);
      end if;
      Base := B.Balance_Point (T_Set, Gains, Ua);
      if Base.Error.Kind /= Ok then
         return (Value => <>, Error => Base.Error);
      end if;
      Y.Base_Temperature := Base.Value;
      for I in Months'Range loop
         D := (if Leap_Year and I = 2 then 29.0 else Days (I));
         Count := Count + D;
         Dd :=
           M.Hdd_Monthly_Erbs
             (Mean_Temperatures (I), Daily_Sigmas (I), Base.Value, D);
         if Dd.Error.Kind /= Ok then
            return (Value => <>, Error => Dd.Error);
         end if;
         Energy := B.Degree_Day_Energy (Ua, Dd.Value, Efficiency);
         if Energy.Error.Kind /= Ok then
            return (Value => <>, Error => Energy.Error);
         end if;
         Y.Degree_Days (I) := Dd.Value;
         Y.Energy_Kwh_Months (I) := Energy.Value / 1000.0;
         Y.Degree_Days_Year := Y.Degree_Days_Year + Dd.Value;
      end loop;
      --  The core computes consumed energy before heat for yearly totals.
      Energy := B.Degree_Day_Energy (Ua, Y.Degree_Days_Year, Efficiency);
      if Energy.Error.Kind /= Ok then
         return (Value => <>, Error => Energy.Error);
      end if;
      Totals :=
        Heating_Energy_From_Degree_Days (Y.Degree_Days_Year, Ua, Efficiency);
      if Totals.Error.Kind /= Ok then
         return (Value => <>, Error => Totals.Error);
      end if;
      Y.Energy_Kwh_Year := Energy.Value / 1000.0;
      Y.Heat_Kwh_Year := Totals.Heat_Kwh;
      Y.Mean_Power_W := Y.Heat_Kwh_Year * 1000.0 / (Count * 24.0);
      if not H.Is_Finite (Y.Mean_Power_W) then
         return (Value => <>, Error => (No_Value, Power_Reason'Access));
      end if;
      return (Y, (Kind => Ok));
   end Heating_Energy_Year;
end Ricemath_Energy_Basic.Whole_Task;
