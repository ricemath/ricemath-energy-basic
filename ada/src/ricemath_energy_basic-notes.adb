package body Ricemath_Energy_Basic.Notes
  with SPARK_Mode => Off  --  Notes hold a name text.
is

   function Image (N : Note) return String is
      Who : constant String :=
        (if N.Name = null then "" else " " & N.Name.all);
   begin
      case N.Kind is
         when None        =>
            return "";

         when Near_Limit  =>
            return
              "near_limit:"
              & Who
              & " is within two standard deviations of a limit";

         when Unavailable =>
            return
              "unavailable:"
              & Who
              & (if N.Reason = null then "" else " (" & N.Reason.all & ")");
      end case;
   end Image;

end Ricemath_Energy_Basic.Notes;
