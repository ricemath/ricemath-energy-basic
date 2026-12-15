--  The example of docs/ada.md. Report builds the lines that the page shows.

package Doc_Example with SPARK_Mode => Off is  --  The text uses floats.
   LF : constant Character := Character'Val (10);

   --  The output of the example, one line per result, each with an LF at its end.
   function Report return String;
end Doc_Example;
