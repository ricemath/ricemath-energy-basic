--  Fits use two passes with centred sums. Arrays may have any lower bound.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Fit with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   package Kinds is new Generic_Kinds (Real);
   type Real_Array is array (Integer range <>) of Real;
   type Fit_Result is record
      Value : Kinds.Power_Law_Fit := (0.0, 0.0, 0.0);
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  Regression: [intercept, slope, r_squared, 0].
   type Vector_Result is record
      Value : Real_Array (1 .. 4) := [others => 0.0];
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  q=c*dp^n: n=Sxy/Sxx, c=exp(my-n*mx), r2=min(Sxy^2/(Sxx*Syy),1).
   --  x=ln(dp), y=ln(q); r2=1 for constant y. Units: c is flow/pressure^n;
   --  n and r2 are dimensionless. Invalid_Input: dp needs two points, q
   --  needs matching length, then all dp and all q must be finite positive.
   --  No_Value: all dp are equal, or overflow. Checks run in this order.
   function Power_Law_Fit (Dp, Q : Real_Array) return Fit_Result;
   --  energy=a+b*x, x=max(base-t,0) for heating, max(t-base,0) for cooling.
   --  b=Sxy/Sxx, a=my-b*mx; r2 as above. Units: energy, energy/degree, 1.
   --  Invalid_Input: t_mean needs three points, energy needs matching length,
   --  all t_mean, all energy, then base must be finite, in this order.
   --  No_Value: degrees have no spread, or overflow.
   function Degree_Day_Regression
     (T_Mean, Energy : Real_Array; Base : Real; Kind : Degree_Day_Kind)
      return Vector_Result;
   --  Maximize regression r2 over steps+1 grid bases, then 60 golden steps.
   --  Returns base, intercept, slope, r2; units: temperature, energy,
   --  energy/degree, 1. Checks series, finite base_lo, finite base_hi,
   --  base_hi > base_lo, steps >= 2, in order. Invalid_Input names the
   --  first failure. No_Value: no base has spread, no degrees spread,
   --  or overflow. The first best grid base wins a tie.
   function Variable_Base_Fit
     (T_Mean, Energy   : Real_Array;
      Kind             : Degree_Day_Kind;
      Base_Lo, Base_Hi : Real;
      Steps            : Natural) return Vector_Result;
end Ricemath_Energy_Basic.Generic_Fit;
