with Ada.Containers;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Energy_Basic;
with Fixture_Support;
with Ada.Strings.Fixed;
with Ada.Characters.Latin_1;
with Ada.Exceptions;

procedure Run_Tests is

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   use type Ada.Containers.Count_Type;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   Name_T_Max : aliased constant String := "t_max";
   Why        : aliased constant String := "must be at least t_min";
   Slice      : aliased constant String := "out";

   function Same_Text (Left, Right : String) return Boolean is
   begin
      return Left = Right;
   end Same_Text;

   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Same_Text (Version, "0.1.1"), "Version is the version of Cargo.toml");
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

   --  Given either fixture, reading it preserves the Go row and column counts.
   procedure Test_Fixture_Rows (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Check (Path : String) is
         T : constant Fixture_Support.Table := Fixture_Support.Read (Path);
      begin
         Assert (Natural (T.Rows.Length) = 2286, "Go reader row count");
         Assert (Natural (T.Columns.Length) = 9, "Go reader column count");
         Assert (T.Columns (1) = "function" and T.Columns (9) = "x",
                 "column names");
      end Check;
   begin
      Check ("tests/fixtures/values.tsv");
      Check ("tests/fixtures/values_f32.tsv");
   end Test_Fixture_Rows;

   --  Given Go helper inputs, both precisions agree within the fixture bound.
   generic
      type Real is digits <>;
   procedure Check_Helpers;

   procedure Check_Helpers is
      package H is new Generic_Float_Helpers (Real);
      procedure Near (Got, Want : Real) is
      begin
         Assert (abs (Got - Want) <= 16.0 * H.Epsilon * abs Want,
                 "float helper value");
      end Near;
      Tiny : constant Real := H.Epsilon * H.Epsilon;
   begin
      Near (abs Real'(-2.0), 2.0);
      Near (H.Sqrt (4.0), 2.0);
      Near (H.Cbrt (8.0), 2.0);
      Near (H.Cbrt (-8.0), -2.0);
      Near (H.Cbrt (0.0), 0.0);
      Near (H.Powf (2.0, 3.0), 8.0);
      Near (H.Exp (0.0), 1.0);
      Near (H.Exp_M1 (0.0), 0.0);
      Near (H.Ln (1.0), 0.0);
      Near (H.Ln_1p (0.0), 0.0);
      Near (H.Sin (0.0), 0.0);
      Near (H.Cos (0.0), 1.0);
      Near (H.Asin (0.0), 0.0);
      Near (H.Exp_M1 (Tiny), Tiny);
      Near (H.Exp_M1 (-Tiny), -Tiny);
      Near (H.Ln_1p (Tiny), Tiny);
      Near (H.Ln_1p (-Tiny), -Tiny);
      Near (H.Ln_1p (H.Exp_M1 (0.25)), 0.25);
      Near (H.Ln_1p (H.Exp_M1 (-0.75)), -0.75);
      Assert (H.Is_Finite (H.Max) and not H.Is_Nan (H.Max), "finite max");
      Assert (H.Min_Positive > 0.0, "minimum normal");
      Near (H.From_F64 (H.To_F64 (Real'(0.5))), 0.5);
   end Check_Helpers;

   procedure Test_Float_Helpers (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Check_Float is new Check_Helpers (Float);
      procedure Check_Long is new Check_Helpers (Long_Float);
      package H renames Long_Float_Helpers;
   begin
      Check_Float;
      Check_Long;
      Assert (Fixture_Support.Number ("1.25") = 1.25, "decimal scalar");
      Assert (Fixture_Support.Number ("-1.25") = -1.25, "negative scalar");
      Assert (H.Is_Nan (Fixture_Support.Number ("nan")), "NaN");
      Assert (not H.Is_Finite (Fixture_Support.Number ("inf")), "infinity");
      Assert (not H.Is_Finite (Fixture_Support.Number ("-inf")), "negative infinity");
   end Test_Float_Helpers;

   --  Given malformed TSV, parsing rejects it and names its physical line.
   procedure Test_Reader_Errors (F : in out Fixture) is
      pragma Unreferenced (F);
      use Ada.Characters.Latin_1;
      procedure Reject (Text, Line : String) is
      begin
         declare
            T : constant Fixture_Support.Table := Fixture_Support.Parse (Text);
         begin
            Assert (False, "bad table accepted:" & T.Columns (1));
         end;
      exception
         when E : Fixture_Support.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Line) > 0, "line absent");
      end Reject;
      T : constant Fixture_Support.Table := Fixture_Support.Parse
        ("# comment" & CR & LF & "a" & HT & "b" & CR & LF & "x" & HT);
   begin
      Assert (T.Rows (1).Fields (2) = "", "empty final field");
      Assert (T.Rows (1).Line = 3, "physical line with comment");
      Reject ("# comment" & LF & "a" & HT & "b" & LF & "x", "line 3");
      Reject ("a" & HT & "b" & LF & "x" & HT & HT & "y", "line 2");
      Reject ("# comment" & LF, "line 2");
      Reject ("", "line 1");
      Reject ("" & LF, "line 1");
   end Test_Reader_Errors;

   generic
      type Real is digits <>;
   procedure Check_Replay;

   --  Given fixture rows, replay accepts the oracle and rejects corrupt results.
   procedure Check_Replay is
      package R is new Fixture_Support.Reals (Real);
      package H is new Generic_Float_Helpers (Real);
      T : constant Fixture_Support.Table := Fixture_Support.Read
        ("tests/fixtures/" &
         (if Real'Machine_Mantissa = 24 then "values_f32.tsv" else "values.tsv"));
      Mode : Natural := 0;
      Target : Positive := 1;
      Cursor : Natural := 0;
      Count : Natural := 0;
      One : Fixture_Support.Table;
      Stats : R.Report;
      Wrong : aliased constant String := "wrong";
      function Evaluate
        (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector)
         return R.Result
      is
         pragma Unreferenced (Variant, A, L);
         Item : constant Fixture_Support.Row := T.Rows (Target);
         Want : constant String := Fixture_Support.Field (T, Item, "error");
      begin
         Cursor := Cursor + 1;
         if Mode = 2 then
            return (Value => 0.0, Error =>
              (Kind => Invalid_Input, Name => Wrong'Unrestricted_Access,
               Reason => Wrong'Unrestricted_Access));
         elsif Want'Length > 13 and then Want (Want'First .. Want'First + 12) = "InvalidInput:" then
            return (Value => 0.0, Error => (Kind => Invalid_Input,
              Name => new String'(Want (Want'First + 13 .. Want'Last)),
              Reason => Wrong'Unrestricted_Access));
         elsif Want /= "-" then
            return (Value => 0.0, Error => (Kind => No_Value,
              No_Value_Reason => Wrong'Unrestricted_Access));
         end if;
         declare
            O : constant Real := Real (Fixture_Support.Number
              (Fixture_Support.Field (T, Item, "o")));
         begin
            return (Value => (if Mode = 1 then O + 1.0 else O), Error => (Kind => Ok));
         end;
      end Evaluate;
      procedure Reject (Name : String) is
      begin
         Stats := R.Replay (T, Name, Evaluate'Access);
         Assert (False, "wrong replay accepted");
      exception
         when Fixture_Support.Fixture_Error => null;
      end Reject;
   begin
      Assert (H.Is_Nan (R.Args ("nan") (1)), "NaN in either precision");
      Assert (not H.Is_Finite (R.Args ("inf") (1)), "positive infinity");
      Assert (not H.Is_Finite (R.Args ("-inf") (1)), "negative infinity");
      Assert (R.Args ("-").Is_Empty, "absent arguments");
      Assert (R.Slices ("-").Is_Empty, "absent slices");
      Assert (R.Slices ("()|1;2") (2) (2) = 2.0, "slice separators");
      Assert (R.Slices ("()") (1).Is_Empty, "empty slice content");
      One.Columns := T.Columns;
      --  Replay each row separately, including optional X values and error names.
      for Item of T.Rows loop
         declare
            Name : constant String := Fixture_Support.Field (T, Item, "function");
         begin
            One.Rows.Clear;
            One.Rows.Append (Item);
            Stats := R.Replay (One, Name, Evaluate'Access);
            Count := Count + Stats.Rows;
            Target := Target + 1;
         end;
      end loop;
      Assert (Count = 2286, "oracle replay coverage");
      Target := 1;
      Mode := 1;
      Reject (Fixture_Support.Field (T, T.Rows (Target), "function"));
      Mode := 2;
      Reject (Fixture_Support.Field (T, T.Rows (Target), "function"));
      Reject ("absent");
      Assert (Cursor > 0, "callback was used");
   end Check_Replay;

   --  Given coarse X, replay uses its allowance; bad O and numbers fail.
   procedure Test_Replay_Guards (F : in out Fixture) is
      pragma Unreferenced (F);
      package R is new Fixture_Support.Reals (Long_Float);
      T : Fixture_Support.Table := Fixture_Support.Read ("tests/fixtures/values.tsv");
      Item : Fixture_Support.Row := T.Rows (1);
      Offset : Long_Float := 0.0;
      Stats : R.Report;
      function Evaluate
        (Variant : String; A : R.Numbers.Vector; L : R.Lists.Vector) return R.Result
      is
         pragma Unreferenced (Variant, A, L);
      begin
         return (Value => Fixture_Support.Number
           (Fixture_Support.Field (T, Item, "o")) + Offset, Error => (Kind => Ok));
      end Evaluate;
      procedure Reject (Needle : String) is
      begin
         Stats := R.Replay (T, Fixture_Support.Field (T, Item, "function"),
                            Evaluate'Access);
         Assert (Stats.Rows = 0, "corrupt replay accepted");
      exception
         when E : Fixture_Support.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Needle) > 0, "error detail");
      end Reject;
   begin
      T.Rows.Clear;
      Item.Fields.Replace_Element (9, Long_Float'Image
        (Fixture_Support.Number (Fixture_Support.Field (T, Item, "o")) + 1.0));
      T.Rows.Append (Item);
      Stats := R.Replay (T, Fixture_Support.Field (T, Item, "function"),
                         Evaluate'Access);
      Assert (Stats.Rows = 1 and Stats.X_Rows = 1, "coarse X allowance");
      Offset := 1.0;
      Reject ("failed rows:");
      Offset := 0.0;
      Item.Fields.Replace_Element (3, "bad");
      T.Rows.Replace_Element (1, Item);
      Reject ("line" & Item.Line'Image);
      Item.Fields.Replace_Element (3, "");
      T.Rows.Replace_Element (1, Item);
      Reject ("line" & Item.Line'Image);
   end Test_Replay_Guards;

   procedure Test_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Check_Float is new Check_Replay (Float);
      procedure Check_Long is new Check_Replay (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Test_Replay;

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
      S.Add_Test (Caller.Create ("Fixture rows", Test_Fixture_Rows'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Float helpers", Test_Float_Helpers'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Reader errors", Test_Reader_Errors'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Replay", Test_Replay'Unrestricted_Access));
      S.Add_Test (Caller.Create ("Replay guards", Test_Replay_Guards'Unrestricted_Access));
      return S;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Run_Tests;
