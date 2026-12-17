--  Tests of docs/ada.md and ada/alire.toml. They run from the repository root.
package Doc_Tests with SPARK_Mode => Off is  --  Test code reads files.
   --  Given the example program, its code and its output equal the page.
   procedure Example;
   --  Given one changed output line, the comparison fails and names the line.
   procedure Changed_Line;
   --  Given every public function of the package specifications, each has a section.
   procedure Functions;
   --  Given ada/alire.toml, it has every index field and a short description.
   procedure Alire_Fields;
end Doc_Tests;
