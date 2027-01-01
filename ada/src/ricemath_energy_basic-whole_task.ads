--  Whole-building heating from balance and monthly calls.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Whole_Task with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Months is array (1 .. 12) of Real;

   type Heating_Year is record
      Base_Temperature  : Real := 0.0;
      Degree_Days       : Months := [others => 0.0];
      Degree_Days_Year  : Real := 0.0;
      Energy_Kwh_Months : Months := [others => 0.0];
      Energy_Kwh_Year   : Real := 0.0;
      Heat_Kwh_Year     : Real := 0.0;
      Mean_Power_W      : Real := 0.0;
   end record;

   type Year_Result is record
      Value : Heating_Year;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   type Energy_Result is record
      Heat_Kwh   : Real := 0.0;
      Energy_Kwh : Real := 0.0;
      Error      : Ricemath_Energy_Basic.Error;
   end record;

   --  January first; temperatures in degC, sigmas in K, gains in W,
   --  Ua in W/K, efficiency a positive fraction or heat-pump COP.
   --  Checks: means finite, sigmas positive, T_Set finite, Gains
   --  nonnegative, Ua and Efficiency positive, in this order.
   --  No_Value on overflow. Output values are zero on error.
   function Heating_Energy_Year
     (Mean_Temperatures, Daily_Sigmas : Months;
      Leap_Year                       : Boolean;
      T_Set, Gains, Ua, Efficiency    : Real) return Year_Result;

   --  Degree days in K d, Ua in W/K, both nonnegative; efficiency positive.
   --  Checks Ua, Degree_Days_Year, then Efficiency. Returns heat and
   --  consumed energy in kWh; No_Value on overflow.
   function Heating_Energy_From_Degree_Days
     (Degree_Days_Year, Ua, Efficiency : Real) return Energy_Result;
end Ricemath_Energy_Basic.Whole_Task;
