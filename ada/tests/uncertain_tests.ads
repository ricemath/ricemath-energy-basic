--  Tests of the measured overloads of the balance functions.
package Uncertain_Tests with SPARK_Mode => Off is  --  Test code uses floats.
   --  Given the reference table, value, std_dev and gradient agree and the
   --  value equals the plain result bit for bit.
   procedure Reference;
   --  Given correlated, exact and invalid deviations, the variance is the
   --  full quadratic form and errors name std_dev.
   procedure Correlation_And_Errors;
   --  Given inputs near a limit, the result is valid with a note; an
   --  unavailable result raises on a read.
   procedure Notes;
   --  Given plain literals, the plain overload is chosen.
   procedure Plain_Literals;
   procedure Infiltration;
   procedure Infiltration_Edges;
   --  Measured infiltration calls against tests/data/uncertain_reference.tsv.

   --  Given the monthly Erbs and Hitchin rows, a correlated and a seam case,
   --  the measured calls agree with the reference table.
   procedure Monthly;

   --  Given the sine rows of the reference table, a correlated, a seam and a
   --  collapsed-day case, the measured calls agree with the table.
   procedure Sine;

end Uncertain_Tests;
