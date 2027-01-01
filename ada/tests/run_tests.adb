with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Energy_Basic;
with Fixture_Support;
with Balance_Tests;
with Daily_Fit_Tests;
with Doc_Tests;
with Infil_Monthly_Tests;
with Power_Law_Tests;
with Neutral_Level_Tests;
with Rc_Tests;
with Heating_Tests;
with Sine_Series_Tests;
with Uncertain_Tests;
with Ada.Strings.Fixed;
with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Command_Line;

procedure Run_Tests is

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   use type AUnit.Status;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   Name_T_Max : aliased constant String := "t_max";
   Why        : aliased constant String := "must be at least t_min";
   Slice      : aliased constant String := "out";

   function Same_Text (Left, Right : String) return Boolean is (Left = Right);

   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Same_Text (Version, "0.1.2"), "Version is the version of Cargo.toml");
   end Test_Version;

   procedure Test_Invalid_Input_Text (F : in out Fixture) is
      pragma Unreferenced (F);
      E : constant Error :=
        (Kind => Invalid_Input, Name => Name_T_Max'Unrestricted_Access,
         Reason => Why'Unrestricted_Access);
   begin
      Assert (Message (E) = "invalid input t_max: must be at least t_min",
              "invalid input text");
   end Test_Invalid_Input_Text;

   procedure Test_No_Value_Text (F : in out Fixture) is
      pragma Unreferenced (F);
      E : constant Error :=
        (Kind => No_Value, No_Value_Reason => Why'Unrestricted_Access);
   begin
      Assert (Message (E) = "no value: must be at least t_min",
              "no value text");
   end Test_No_Value_Text;

   procedure Test_Batch_Text (F : in out Fixture) is
      pragma Unreferenced (F);
      E : constant Batch_Error :=
        (Kind => Length_Mismatch, Slice_Name => Slice'Unrestricted_Access,
         Expected => 3, Got => 2);
   begin
      Assert (Message (E) = "slice out has length 2, expected 3",
              "batch text");
   end Test_Batch_Text;

   procedure Test_Kinds (F : in out Fixture) is
      pragma Unreferenced (F);
      A : constant Float_Kinds.Power_Law_Fit := (C => 1.0, N => 0.5, R_Squared => 1.0);
      B : constant Long_Float_Kinds.Two_Node :=
        (C_Air => 1.0, C_Mass => 2.0, G_Air_Out => 0.0, G_Air_Mass => 1.0,
         G_Mass_Out => 0.0);
   begin
      Assert (A.N = 0.5 and then B.C_Mass = 2.0, "kinds for both float types");
      Assert (Degree_Day_Kind'Pos (Cooling) = 1, "kind order");
      Assert (Daily_Method'Pos (Single_Sine) = 2, "method order");
   end Test_Kinds;

   --  Given Go helper inputs, both precisions agree within the fixture bound.
   generic
      type Real is digits <>;
   procedure Check_Helpers;
   procedure Check_Helpers is
      package H is new Generic_Float_Helpers (Real);
      Tiny : constant Real := H.Epsilon * H.Epsilon;
      Got : constant array (Positive range <>) of Real :=
        [abs Real'(-2.0), H.Sqrt (4.0), H.Cbrt (8.0), H.Cbrt (-8.0),
         H.Cbrt (0.0), H.Powf (2.0, 3.0), H.Exp (0.0), H.Exp_M1 (0.0),
         H.Ln (1.0), H.Ln_1p (0.0), H.Sin (0.0), H.Cos (0.0), H.Asin (0.0),
         H.Exp_M1 (Tiny), H.Exp_M1 (-Tiny), H.Ln_1p (Tiny), H.Ln_1p (-Tiny),
         H.Ln_1p (H.Exp_M1 (0.25)), H.Ln_1p (H.Exp_M1 (-0.75)),
         H.From_F64 (H.To_F64 (Real'(0.5)))];
      Want : constant array (Got'Range) of Real :=
        [2.0, 2.0, 2.0, -2.0, 0.0, 8.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
         Tiny, -Tiny, Tiny, -Tiny, 0.25, -0.75, 0.5];
   begin
      for I in Got'Range loop
         Assert (abs (Got (I) - Want (I)) <= 16.0 * H.Epsilon * abs Want (I),
                 "float helper value");
      end loop;
      Assert (H.Is_Finite (H.Max) and not H.Is_Nan (H.Max), "finite max");
   end Check_Helpers;
   --  Given malformed TSV, parsing rejects it and names its physical line.
   procedure Test_Reader_Errors (F : in out Fixture) is
      pragma Unreferenced (F);
      use Ada.Characters.Latin_1;
      procedure Reject (Text, Line : String) is
      begin
         Assert (Fixture_Support.Parse (Text).Columns.Is_Empty, "bad table accepted");
      exception
         when E : Fixture_Support.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Line) > 0, "line absent");
      end Reject;
      T : constant Fixture_Support.Table := Fixture_Support.Parse
        ("# comment" & CR & LF & "a" & HT & "b" & CR & LF & "x" & HT);
   begin
      Assert (T.Rows (1).Fields (2) = "" and T.Rows (1).Line = 3, "empty field, CRLF");
      Reject ("# comment" & LF & "a" & HT & "b" & LF & "x", "line 3");
      Reject ("a" & HT & "b" & LF & "x" & HT & HT & "y", "line 2");
      Reject ("# comment" & LF, "line 2");
      Reject ("", "line 1");
      Reject ("" & LF, "line 1");
   end Test_Reader_Errors;
   generic
      type Real is digits <>;
   procedure Check_Replay;
   --  Given either fixture, counts agree; replay rejects corrupt values by line.
   procedure Check_Replay is
      procedure Helpers is new Check_Helpers (Real);
      package R is new Fixture_Support.Reals (Real);
      package H is new Generic_Float_Helpers (Real);
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/" &
         (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
      One : Fixture_Support.Table;
      Item : Fixture_Support.Row;
      Stats : Natural;
      Offset : Real := 0.0;
      function Get (Name : String) return String is (Fixture_Support.Field (T, Item, Name));
      function Evaluate
        (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector) return R.Result
      is
         pragma Unreferenced (Variant, A, L);
      begin
         return (Real (Fixture_Support.Number (Get ("o"))) + Offset, (Kind => Ok));
      end Evaluate;
      procedure Reject (Name, Needle : String) is
      begin
         Stats := R.Replay (One, Name, Evaluate'Access);
         Assert (False, "corrupt replay accepted");
      exception
         when E : Fixture_Support.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Needle) > 0, "replay detail");
      end Reject;
   begin
      Helpers;
      Assert (Natural (T.Rows.Length) = 2286 and Natural (T.Columns.Length) = 9,
              "Go reader row and column counts");
      Assert (H.Is_Nan (R.Args ("nan") (1)), "NaN");
      Assert (not H.Is_Finite (R.Args ("inf") (1)) and
              not H.Is_Finite (R.Args ("-inf") (1)), "infinities");
      Assert (R.Args ("-").Is_Empty and R.Slices ("-").Is_Empty, "absent lists");
      Assert (R.Slices ("()|1;2") (1).Is_Empty and
              R.Slices ("()|1;2") (2) (2) = 2.0, "slice separators");
      One.Columns := T.Columns;
      Item := T.Rows (1);
      Item.Fields.Replace_Element (9, Long_Float'Image (Fixture_Support.Number (Get ("o")) + 1.0));
      One.Rows.Append (Item);
      Stats := R.Replay (One, Get ("function"), Evaluate'Access);
      Assert (Stats = 1, "coarse X allowance");
      Offset := 1.0;
      Reject (Get ("function"), "failed rows");
      Offset := 0.0;
      for Bad of Fixture_Support.Split ("bad;", ';') loop
         Item.Fields.Replace_Element (3, Bad);
         One.Rows.Replace_Element (1, Item);
         Reject (Get ("function"), "line" & Item.Line'Image);
      end loop;
      Reject ("absent", "no rows");
   end Check_Replay;
   procedure Test_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Replay_Float is new Check_Replay (Float);
      procedure Replay_Long is new Check_Replay (Long_Float);
   begin
      Replay_Float;
      Replay_Long;
   end Test_Replay;

   procedure Test_Balance_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Balance_Tests.Replay;
   end Test_Balance_Replay;
   procedure Test_Balance_Properties (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Balance_Tests.Properties;
      Balance_Tests.Float_Agrees_With_Long_Float;
   end Test_Balance_Properties;
   procedure Test_Balance_Invalid (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Balance_Tests.Invalid_Inputs;
   end Test_Balance_Invalid;

   procedure Test_Daily_Fit (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Daily_Fit_Tests.Replay;
      Daily_Fit_Tests.Properties;
   end Test_Daily_Fit;

   procedure Test_Infil_Monthly (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Infil_Monthly_Tests.Replay;
      Infil_Monthly_Tests.Properties;
   end Test_Infil_Monthly;

   procedure Test_Power_Law (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Power_Law_Tests.Replay;
      Power_Law_Tests.Properties;
   end Test_Power_Law;

   procedure Test_Heating (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Heating_Tests.Replay;
   end Test_Heating;

   procedure Test_Rc (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Rc_Tests.Replay;
      Rc_Tests.Properties;
   end Test_Rc;

   procedure Test_Sine_Series (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Sine_Series_Tests.Replay;
      Sine_Series_Tests.Properties;
   end Test_Sine_Series;

   procedure Test_Neutral_Level (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Neutral_Level_Tests.Replay;
      Neutral_Level_Tests.Properties;
   end Test_Neutral_Level;

   procedure Test_Uncertain (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Uncertain_Tests.Reference;
      Uncertain_Tests.Correlation_And_Errors;
      Uncertain_Tests.Notes;
      Uncertain_Tests.Infiltration;
      Uncertain_Tests.Infiltration_Edges;
      Uncertain_Tests.Monthly;
      Uncertain_Tests.Sine;
      Uncertain_Tests.Plain_Literals;
   end Test_Uncertain;

   procedure Test_Docs (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Doc_Tests.Example;
      Doc_Tests.Changed_Line;
      Doc_Tests.Functions;
      Doc_Tests.Alire_Fields;
   end Test_Docs;

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version", Test_Version'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Invalid input text", Test_Invalid_Input_Text'Unrestricted_Access));
      S.Add_Test (Caller.Create ("No value text", Test_No_Value_Text'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Batch text", Test_Batch_Text'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Kinds", Test_Kinds'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Reader errors", Test_Reader_Errors'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Replay", Test_Replay'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Balance replay", Test_Balance_Replay'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Balance properties", Test_Balance_Properties'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Balance invalid inputs", Test_Balance_Invalid'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Daily and fit", Test_Daily_Fit'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Infiltration and monthly", Test_Infil_Monthly'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Power law", Test_Power_Law'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Heating energy", Test_Heating'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Rc1 and rc2", Test_Rc'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Sine and series", Test_Sine_Series'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Ada page, example and Alire fields", Test_Docs'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Neutral level and stack flows", Test_Neutral_Level'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Measured balance functions", Test_Uncertain'Unrestricted_Access));
      return S;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Result   : AUnit.Status;
begin
   Result := Run (Reporter);
   --  A failed or crashed test gives a non-zero exit status, so the gate step fails.
   if Result /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
