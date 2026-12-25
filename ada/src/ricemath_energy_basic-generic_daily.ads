--  Daily temperatures use one unit; results use degree days of that unit.

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Daily with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  Checks: finite t_min and t_max, t_max >= t_min, then (double only)
   --  finite t_min_next <= t_max, then finite base. Invalid_Input names the
   --  first bad input. No_Value: overflow. Units: degree days.
   --  max(base - (0.5*t_min + 0.5*t_max), 0); degree days; errors above.
   function Hdd_Mean (T_Min, T_Max, Base : Real) return Result;
   --  max((0.5*t_min + 0.5*t_max) - base, 0); degree days; errors above.
   function Cdd_Mean (T_Min, T_Max, Base : Real) return Result;
   --  base-mean, (base-t_min)/2-(t_max-base)/4, (base-t_min)/4, or 0
   --  as t_max <= base, mean <= base, t_min < base, or else.
   function Hdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
   --  mean-base, (t_max-base)/2-(base-t_min)/4, (t_max-base)/4, or 0
   --  as t_min >= base, mean >= base, t_max > base, or else.
   function Cdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
   --  Interior: (base-t_min)^2/(2*(t_max-t_min)); outside: heating mean.
   function Hdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
   --  Interior: (t_max-base)^2/(2*(t_max-t_min)); outside: cooling mean.
   function Cdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
   --  Half the sum of heating triangles for each minimum and t_max.
   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
   --  Half the sum of cooling triangles for each minimum and t_max.
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
   --  Measured calls: the same names, one measured number for each input in
   --  plain-call order, and an optional row-major correlation matrix. The
   --  value is the bit-for-bit plain result. At a corner the larger whole-side
   --  deviation is used; a collapsed day at the base is Unavailable.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   function Hdd_Mean
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Mean
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Hdd_Met_Office
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Met_Office
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Hdd_Single_Triangle
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Single_Triangle
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
end Ricemath_Energy_Basic.Generic_Daily;
