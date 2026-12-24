with Ricemath_Energy_Basic.Notes;
--  Measured numbers: a value with a standard deviation, and the first-order
--  propagation of the deviations through a complete gradient.

generic
   type Real is digits <>;
package Ricemath_Energy_Basic.Generic_Uncertain with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  A zero Std_Dev means the value is exact.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   type Real_Array is array (Positive range <>) of Real;

   --  No correlations: the identity matrix.
   No_Corr : constant Real_Array (1 .. 0) := [];

   --  The result of a measured call. Gradient holds one partial derivative
   --  for each input, in plain-call order, exact inputs included. Value and
   --  Std_Dev are meaningful when Error.Kind is Ok and Note.Kind is not
   --  Unavailable.
   type Measured_Result (N : Natural) is record
      Value    : Real := 0.0;
      Std_Dev  : Real := 0.0;
      Note     : Ricemath_Energy_Basic.Notes.Note;
      Gradient : Real_Array (1 .. N) := [others => 0.0];
      Error    : Ricemath_Energy_Basic.Error;
   end record;

   function Exact (V : Real) return Measured
   is (Value => V, Std_Dev => 0.0);

   --  The value, or Unavailable_Value when the note says unavailable.
   function Checked_Value (R : Measured_Result) return Real;

   --  The deviation, or Unavailable_Value when the note says unavailable.
   function Checked_Std_Dev (R : Measured_Result) return Real;

   --  The limit that a plain input check enforces.
   type Limit_Kind is (Unbounded, Above_Zero, At_Least_Zero);

   type Limit_Array is array (Positive range <>) of Limit_Kind;

   type Name_Array is
     array (Positive range <>) of Ricemath_Energy_Basic.Notes.Name_Access;

   --  Builds the result for N inputs. Nominal is the plain result (with its
   --  error). Grad is the complete gradient. Corr is empty or N * N values
   --  in row-major order. The deviations are checked first and an error names
   --  std_dev; the variance is the quadratic form of the gradient with the
   --  deviations and the correlation matrix.
   function Propagate
     (Nominal          : Real;
      Nominal_Error    : Error;
      Values, Std_Devs : Real_Array;
      Grad             : Real_Array;
      Corr             : Real_Array;
      Limits           : Limit_Array;
      Names            : Name_Array) return Measured_Result
   with
     Pre =>
       Values'First = 1
       and then Std_Devs'First = 1
       and then Grad'First = 1
       and then Limits'First = 1
       and then Names'First = 1
       and then Values'Length = Std_Devs'Length
       and then Values'Length = Grad'Length
       and then Values'Length = Limits'Length
       and then Values'Length = Names'Length;

end Ricemath_Energy_Basic.Generic_Uncertain;
