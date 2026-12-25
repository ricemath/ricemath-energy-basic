--  Degree days of one day by the single sine and the double sine methods
--  (port of src/sine.rs). Temperatures use one unit; results are degree days
--  in that unit.

with Ricemath_Energy_Basic.Generic_Uncertain;

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Sine with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  A value, or an error. Value is zero when Error.Kind is not Ok.
   type Result is record
      Value : Real := 0.0;
      Error : Ricemath_Energy_Basic.Error;
   end record;

   --  Formula: mean = 0.5 t_min + 0.5 t_max, amp = 0.5 t_max - 0.5 t_min;
   --  base >= t_max: base - mean; base <= t_min: 0; else
   --  s = (base - mean) / amp, hdd = ((base - mean) (pi/2 + asin s) +
   --  amp sqrt ((1 - s) (1 + s))) / pi. Units: degree days.
   --  Errors: Invalid_Input "t_min", "t_max" (not finite, or below t_min),
   --  "base" (not finite), in this order; No_Value when not finite.
   function Hdd_Single_Sine (T_Min, T_Max, Base : Real) return Result;

   --  Formula: base <= t_min: mean - base; base >= t_max: 0; else
   --  cdd = ((mean - base) (pi/2 - asin s) + amp sqrt ((1 - s) (1 + s))) / pi.
   --  Units and errors: as Hdd_Single_Sine.
   function Cdd_Single_Sine (T_Min, T_Max, Base : Real) return Result;

   --  Formula: 0.5 hdd (t_min, t_max) + 0.5 hdd (t_min_next, t_max).
   --  Units: degree days. Errors: as Hdd_Single_Sine, then Invalid_Input
   --  "t_min_next" (not finite, or above t_max) before "base"; No_Value.
   function Hdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;

   --  Formula: 0.5 cdd (t_min, t_max) + 0.5 cdd (t_min_next, t_max).
   --  Units and errors: as Hdd_Double_Sine.
   function Cdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result;

   --  Formula: cdd (base) - cdd (upper), the cooling capped at upper.
   --  Units: degree days. Errors: as Cdd_Single_Sine, then Invalid_Input
   --  "upper" (not finite, or at most base); No_Value when not finite.
   function Cdd_Single_Sine_Horizontal
     (T_Min, T_Max, Base, Upper : Real) return Result;

   --  Formula: the horizontal value minus (upper - base) f, where f is 1 for
   --  upper < t_min, 0 for upper >= t_max, else (pi/2 - asin s_upper) / pi.
   --  Units and errors: as Cdd_Single_Sine_Horizontal.
   function Cdd_Single_Sine_Vertical
     (T_Min, T_Max, Base, Upper : Real) return Result;

   --  Formula: 0.5 horizontal (t_min) + 0.5 horizontal (t_min_next).
   --  Units: degree days. Errors: as Cdd_Double_Sine, then "upper".
   function Cdd_Double_Sine_Horizontal
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result;

   --  Formula: 0.5 vertical (t_min) + 0.5 vertical (t_min_next).
   --  Units and errors: as Cdd_Double_Sine_Horizontal.
   function Cdd_Double_Sine_Vertical
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result;

   --  Measured calls: the same names, one measured number for each input in
   --  plain-call order, and an optional row-major correlation matrix. The
   --  value is the plain result. Every join of the formulas is smooth, so a
   --  join within two deviations gives a near_limit note; a collapsed day at
   --  base or upper, and the vertical cutoff at upper equal to t_min or
   --  t_max, are Unavailable.
   package U is new Ricemath_Energy_Basic.Generic_Uncertain (Real);

   function Hdd_Single_Sine
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Single_Sine
     (T_Min, T_Max, Base : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Hdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : U.Measured;
      Corr                           : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Single_Sine_Horizontal
     (T_Min, T_Max, Base, Upper : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Single_Sine_Vertical
     (T_Min, T_Max, Base, Upper : U.Measured; Corr : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Double_Sine_Horizontal
     (T_Min, T_Max, T_Min_Next, Base, Upper : U.Measured;
      Corr                                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result;
   function Cdd_Double_Sine_Vertical
     (T_Min, T_Max, T_Min_Next, Base, Upper : U.Measured;
      Corr                                  : U.Real_Array := U.No_Corr)
      return U.Measured_Result;

end Ricemath_Energy_Basic.Generic_Sine;
