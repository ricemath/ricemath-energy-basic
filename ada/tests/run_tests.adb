with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Energy_Basic;
with Fixture_Support;
with Ada.Strings.Fixed;

procedure Run_Tests is

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   Name_T_Max : aliased constant String := "t_max";
   Why        : aliased constant String := "must be at least t_min";
   Slice      : aliased constant String := "out";

   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Ada.Strings.Fixed.Index (Version, "0.1.1") = 1, "Version is the version of Cargo.toml");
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

   procedure Test_Fixture_Rows (F : in out Fixture) is
      pragma Unreferenced (F);
      T : constant Fixture_Support.Table :=
        Fixture_Support.Read ("tests/fixtures/values.tsv");
   begin
      Assert (Natural (T.Rows.Length) > 0, "fixture rows");
   end Test_Fixture_Rows;

   procedure Test_Float_Helpers (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Float_Helpers.Sqrt (4.0) = 2.0, "square root");
      Assert (Long_Float_Helpers.Exp_M1 (0.0) = 0.0, "expm1 zero");
   end Test_Float_Helpers;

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
      return S;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Run_Tests;
