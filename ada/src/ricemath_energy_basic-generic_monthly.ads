--  Monthly degree days from monthly statistics. Temperatures, sigma and
--  results use one temperature unit; results are degree days of the month.

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Monthly with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   type Month is record
      T_Mean : Real;
      Days   : Real;
   end record;
   type Month_Array is array (Positive range <>) of Month;
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  sigma*days*sqrt(days)*(h+x or x), h=(base-t_mean)/(sigma*sqrt(days)),
   --  x=ln_1p(exp(-3.396|h|))/3.396. Invalid_Input: t_mean, sigma, base,
   --  days in order. No_Value: overflow.
   function Hdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result;
   --  Same form with h=(t_mean-base)/(sigma*sqrt(days)); errors as above.
   function Cdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result;
   --  days*x/(1-exp(-k*x)), x=base-t_mean; days/k at zero.
   --  Invalid_Input: t_mean, base, k, days in order. No_Value: overflow.
   function Hdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result;
   --  Same with x=t_mean-base; errors as above.
   function Cdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result;
   --  Left to right sum of Hitchin values. Invalid_Input: months (not
   --  empty), then monthly arguments in order. No_Value: overflow.
   function Degree_Days_Hitchin_Months
     (Months : Month_Array; Base, K : Real; Kind : Degree_Day_Kind)
      return Result;
   --  Measured calls: the same names, one measured number for each input in
   --  plain-call order, and an optional row-major correlation matrix. The
   --  value is the plain result. The two sides of the seam at zero have one
   --  slope, so a seam within two deviations gives only a near_limit note.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   function Hdd_Monthly_Erbs
     (T_Mean, Sigma, Base, Days : U.Measured;
      Corr                      : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Monthly_Erbs
     (T_Mean, Sigma, Base, Days : U.Measured;
      Corr                      : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Hdd_Monthly_Hitchin
     (T_Mean, Base, K, Days : U.Measured;
      Corr                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Monthly_Hitchin
     (T_Mean, Base, K, Days : U.Measured;
      Corr                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
end Ricemath_Energy_Basic.Generic_Monthly;
