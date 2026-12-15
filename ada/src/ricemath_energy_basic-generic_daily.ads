--  Daily temperatures use one unit; results use degree days of that unit.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Daily with
    SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;
   --  All functions check finite t_min, t_max, then t_max >= t_min.
   --  Single methods then check finite base. Double methods first check
   --  finite t_min_next <= t_max. Invalid_Input names the first bad input.
   --  No_Value means overflow. The checks precede all calculations.

   --  max(base - (0.5*t_min + 0.5*t_max), 0); degree days; errors above.
   function Hdd_Mean (T_Min, T_Max, Base : Real) return Result;
   --  max((0.5*t_min + 0.5*t_max) - base, 0); degree days; errors above.
   function Cdd_Mean (T_Min, T_Max, Base : Real) return Result;
   --  base-mean, (base-t_min)/2-(t_max-base)/4, (base-t_min)/4, or 0
   --  as t_max <= base, mean <= base, t_min < base, or else.
   --  Units: degree days. Errors: as above.
   function Hdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
   --  mean-base, (t_max-base)/2-(base-t_min)/4, (t_max-base)/4, or 0
   --  as t_min >= base, mean >= base, t_max > base, or else.
   --  Units: degree days. Errors: as above.
   function Cdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
   --  Interior: (base-t_min)^2/(2*(t_max-t_min)); outside: heating mean.
   --  Units: degree days. Errors: as above.
   function Hdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
   --  Interior: (t_max-base)^2/(2*(t_max-t_min)); outside: cooling mean.
   --  Units: degree days. Errors: as above.
   function Cdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
   --  Half the sum of heating triangles for each minimum and t_max.
   --  Units: degree days. Errors: as above, including t_min_next.
   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
   --  Half the sum of cooling triangles for each minimum and t_max.
   --  Units: degree days. Errors: as above, including t_min_next.
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
end Ricemath_Energy_Basic.Generic_Daily;
