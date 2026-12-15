with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests with SPARK_Mode => Off is
   --  Test code uses strings and files.
   use AUnit.Assertions;
   use Ada.Strings.Fixed;

   LF : constant Character := Character'Val (10);

   function Read (Path : String) return String is
      use Ada.Strings.Unbounded;
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read;

   --  The text of the first fenced block after the marker line.
   function Block_After (Doc, Marker : String) return String is
      Start : constant Natural := Index (Doc, Marker);
      Open  : Natural;
      Body_First : Natural;
      Close : Natural;
   begin
      Assert (Start > 0, "marker " & Marker & " is in the page");
      Open := Index (Doc, "```", Start);
      Body_First := Index (Doc, "" & LF, Open) + 1;
      Close := Index (Doc, LF & "```", Body_First);
      return Doc (Body_First .. Close - 1);
   end Block_After;

   --  An empty text when the output equals the expected text, else the first bad line.
   function Compare (Expected, Shown : String) return String is
      E_First : Positive := Expected'First;
      S_First : Positive := Shown'First;
      Line    : Natural := 0;
   begin
      while E_First <= Expected'Last loop
         Line := Line + 1;
         declare
            E_End : constant Natural := Index (Expected, "" & LF, E_First);
            S_End : constant Natural := Index (Shown, "" & LF, S_First);
         begin
            if S_End = 0 or else Expected (E_First .. E_End - 1) /= Shown (S_First .. S_End - 1) then
               return "output line" & Line'Image & " differs from the page: " & Expected (E_First .. E_End - 1);
            end if;
            E_First := E_End + 1;
            S_First := S_End + 1;
         end;
      end loop;
      return "";
   end Compare;

   procedure Example is
      Doc  : constant String := Read ("docs/ada.md");
      Code : constant String := Block_After (Doc, "<!-- example-code -->");
      Text : constant String := Block_After (Doc, "<!-- example-output -->");
      Mismatch : constant String := Compare (Doc_Example.Report, Text & LF);
   begin
      Assert (Code & LF = Read ("ada/examples/doc_example.adb"), "the code on the page equals doc_example.adb");
      Assert (Mismatch = "", Mismatch);
   end Example;

   procedure Changed_Line is
      Doc  : constant String := Read ("docs/ada.md");
      Text : constant String := Block_After (Doc, "<!-- example-output -->");
      Cut  : constant Natural := Index (Text, "Heating");
      Bad  : constant String := Text (Text'First .. Cut - 1) & "Cooling" & Text (Cut + 7 .. Text'Last);
      Mismatch : constant String := Compare (Doc_Example.Report, Bad & LF);
   begin
      Assert (Mismatch'Length > 0, "a changed line is found");
      Assert (Index (Mismatch, "line 2") > 0, "the message names line 2: " & Mismatch);
   end Changed_Line;

   function Section_Name (File : String) return String is
      Start : constant Natural := Index (File, "generic_") + 8;
      Name  : String := File (Start .. File'Last - 4);
      Up    : Boolean := True;
   begin
      for C of Name loop
         if Up and then C in 'a' .. 'z' then
            C := Character'Val (Character'Pos (C) - 32);
         end if;
         Up := C = '_';
      end loop;
      return "Generic_" & Name;
   end Section_Name;

   procedure Check_Function (Doc, Package_Name, Name : String) is
      Call  : constant String := "**Ada call:** `" & Package_Name & "." & Name & "`";
      Start : constant Natural := Index (Doc, Call);
      Next  : Natural;
   begin
      Assert (Start > 0, Package_Name & "." & Name & " has a section on the page");
      Next := Index (Doc, "### ", Start);
      if Next = 0 then
         Next := Doc'Last;
      end if;
      Assert (Index (Doc (Start .. Next), "**Example:**") > 0, Name & " has an example");
      Assert (Index (Doc (Start .. Next), "Units") > 0 or else Index (Doc (Start .. Next), "units") > 0
              or else Index (Doc (Start .. Next), "Errors") > 0, Name & " has units or errors");
   end Check_Function;

   procedure Functions is
      Doc    : constant String := Read ("docs/ada.md");
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "ricemath_energy_basic-generic_*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Path : constant String := Ada.Directories.Full_Name (Item);
            Pkg  : constant String := Section_Name (Ada.Directories.Simple_Name (Item));
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
               begin
                  if Line'Length > 12 and then Line (Line'First .. Line'First + 11) = "   function " then
                     declare
                        Rest : constant String := Line (Line'First + 12 .. Line'Last);
                        Stop : Natural := Index (Rest, " ");
                     begin
                        if Stop = 0 then
                           Stop := Rest'Last + 1;
                        end if;
                        Check_Function (Doc, Pkg, Rest (Rest'First .. Stop - 1));
                        Count := Count + 1;
                     end;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end;
      end loop;
      Assert (Count >= 50, "the check saw the public functions");
   end Functions;

   procedure Has (Text, Field : String) is
   begin
      Assert (Index (Text, Field) > 0, "alire.toml has " & Field);
   end Has;

   procedure Alire_Fields is
      Text : constant String := Read ("ada/alire.toml");
      Line_End : constant Natural := Index (Text, "" & LF, Index (Text, "description = ") );
      Start    : constant Natural := Index (Text, "description = ") + 15;
   begin
      Has (Text, "description = ");
      Has (Text, "long-description = ");
      Has (Text, "website = ");
      Has (Text, "authors = [""Kevin J. Rice""]");
      Has (Text, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Has (Text, "maintainers-logins = [""justanyone""]");
      Has (Text, "licenses = ");
      Has (Text, "tags = ");
      Assert (Line_End - 1 - Start <= 72, "the description has at most 72 characters");
      Assert (Index (Text, "https://ricemath.com/energybasic") > 0, "the long description links the page");
   end Alire_Fields;
end Doc_Tests;
