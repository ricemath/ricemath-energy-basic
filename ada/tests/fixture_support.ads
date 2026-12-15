with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Energy_Basic;

--  Test-only TSV reader and replay with the Rust and Go comparison rules.
package Fixture_Support with SPARK_Mode => Off is
   --  Test containers and floating-point comparisons are outside SPARK.
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Fields : Strings.Vector;
      Line : Positive;
   end record;
   package Rows is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Strings.Vector;
      Rows : Fixture_Support.Rows.Vector;
   end record;
   Fixture_Error : exception;
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;
   function Field (T : Table; R : Row; Name : String) return String;
   function Number (Text : String) return Long_Float;
   function Split (Text : String; Separator : Character) return Strings.Vector;

   generic
      type Real is digits <>;
   package Reals is
      package Numbers is new Ada.Containers.Vectors (Positive, Real);
      package Lists is new Ada.Containers.Vectors
        (Positive, Numbers.Vector, Numbers."=");
      type Result is record
         Value : Real := 0.0;
         Error : Ricemath_Energy_Basic.Error;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows : Natural := 0;
         Worst : Long_Float := 0.0;
      end record;
      function Args (Text : String) return Numbers.Vector;
      function Slices (Text : String) return Lists.Vector;
      function Replay
        (T : Table; Name : String;
         Evaluate : not null access function
           (Variant : String; A : Numbers.Vector; L : Lists.Vector) return Result)
         return Report;
   end Reals;
end Fixture_Support;
