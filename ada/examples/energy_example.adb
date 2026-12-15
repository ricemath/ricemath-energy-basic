with Ada.Text_IO;
with Doc_Example;

--  Prints the output that docs/ada.md shows.
procedure Energy_Example is
begin
   Ada.Text_IO.Put (Doc_Example.Report);
end Energy_Example;
