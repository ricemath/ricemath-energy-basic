--  Plain and measured calls side by side; docs/ada.md shows this output.
package Uncertain_Example is

   --  Plain call with unqualified literals: the balance-point temperature.
   function Plain_Text return String;

   --  The measured call of the same function and its note.
   function Measured_Text return String;

end Uncertain_Example;
