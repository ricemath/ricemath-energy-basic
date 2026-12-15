--  Degree days from many values: hourly temperatures, the sum of daily
--  degree days, and temperature bins (port of src/series.rs).
--  Temperatures and bases use one unit; results are degree days.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Series with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   type Real_Array is array (Positive range <>) of Real;

   --  One day: Day (1) is t_min and Day (2) is t_max.
   type Day is array (1 .. 2) of Real;
   type Day_Array is array (Positive range <>) of Day;

   --  A value, or an error. Value is zero when Error.Kind is not Ok.
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   --  Formula: sum of max (base - t, 0) over the temps, left to right,
   --  divided by 24. Units: temps and base in one unit, the result in
   --  degree days. Errors: Invalid_Input "temps" (empty or not finite),
   --  "base" (not finite); No_Value when the result is not finite.
   function Hdd_Hourly (Temps : Real_Array; Base : Real) return Result;

   --  Formula: sum of max (t - base, 0) over the temps, divided by 24.
   --  Units and errors: as Hdd_Hourly.
   function Cdd_Hourly (Temps : Real_Array; Base : Real) return Result;

   --  Formula: the sum over the days of the daily function of the kind and
   --  the method (Mean, Met_Office or Single_Sine). Units: degree days.
   --  Errors: Invalid_Input "days" (empty), then the error of the first
   --  failing day (its name is the daily input name); No_Value.
   function Degree_Day_Sum
     (Days   : Day_Array;
      Base   : Real;
      Kind   : Degree_Day_Kind;
      Method : Daily_Method) return Result;

   --  Formula: Hours (i) counts the temps t with lowest + i w <= t <
   --  lowest + (i + 1) w; the first bin has no lower limit and the last bin
   --  no upper limit. Hours is added to, so it holds counts of hours.
   --  Units: temps and lowest in one unit, width the same, Hours in hours.
   --  Errors: Invalid_Input "temps" (empty or not finite), "lowest" (not
   --  finite), "width" (not finite and greater than 0), "hours" (empty, or
   --  not finite and at least 0); No_Value when a bin limit overflows.
   function Temperature_Bins
     (Temps : Real_Array; Lowest, Width : Real; Hours : in out Real_Array)
      return Ricemath_Energy_Basic.Error;

   --  Formula: sum of h max (base - t, 0) (heating) or h max (t - base, 0)
   --  (cooling) over the bins, divided by 24. Units: degree days.
   --  Errors: Invalid_Input "bin_temps" (empty or not finite), "hours" (empty,
   --  not finite and at least 0, or a length other than bin_temps), "base"
   --  (not finite), in this order; No_Value when not finite.
   function Degree_Days_From_Bins
     (Bin_Temps, Hours : Real_Array; Base : Real; Kind : Degree_Day_Kind)
      return Result;

   --  Formula: sum of h ua (balance - t) / efficiency over the bins with
   --  t < balance. Units: ua in W/K, temperatures in K or degrees Celsius,
   --  hours in h, the result in Wh. Errors: as Degree_Days_From_Bins, then
   --  Invalid_Input "ua" (not finite and at least 0), "balance" (not
   --  finite), "efficiency" (not finite and greater than 0); No_Value.
   function Bin_Energy
     (Bin_Temps, Hours : Real_Array; Ua, Balance, Efficiency : Real)
      return Result;

end Ricemath_Energy_Basic.Generic_Series;
