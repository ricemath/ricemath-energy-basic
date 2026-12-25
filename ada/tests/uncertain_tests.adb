with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Energy_Basic.F64_Balance;
with Ricemath_Energy_Basic.Generic_Infiltration;
with Ricemath_Energy_Basic.Generic_Monthly;
with Ricemath_Energy_Basic.Generic_Sine;
with Ricemath_Energy_Basic.Notes;
with Uncertain_Example;

package body Uncertain_Tests with SPARK_Mode => Off is  --  Test code uses floats.

   use AUnit.Assertions;
   use Ricemath_Energy_Basic;
   use type Ricemath_Energy_Basic.Notes.Note_Kind;

   package B renames Ricemath_Energy_Basic.F64_Balance;

   package I is new Ricemath_Energy_Basic.Generic_Infiltration (Long_Float);

   package Mo is new Ricemath_Energy_Basic.Generic_Monthly (Long_Float);

   package Si is new Ricemath_Energy_Basic.Generic_Sine (Long_Float);

   type Triple is array (1 .. 3) of Long_Float;

   --  The three numbers of a comma list.
   function Parse (Text : String) return Triple is
      Result : Triple;
      First  : Positive := Text'First;
      Comma  : Natural;
   begin
      for I in 1 .. 3 loop
         Comma := Ada.Strings.Fixed.Index (Text (First .. Text'Last), ",");
         if Comma = 0 then
            Comma := Text'Last + 1;
         end if;
         Result (I) := Long_Float'Value (Text (First .. Comma - 1));
         First := Comma + 1;
      end loop;
      return Result;
   end Parse;

   --  Field K (1 .. 5) of a tab-separated line.
   function Field (Line : String; K : Positive) return String is
      First : Positive := Line'First;
      Tab   : Natural;
   begin
      for I in 1 .. K - 1 loop
         Tab :=
           Ada.Strings.Fixed.Index
             (Line (First .. Line'Last), "" & Ada.Characters.Latin_1.HT);
         First := Tab + 1;
      end loop;
      Tab :=
        Ada.Strings.Fixed.Index
          (Line (First .. Line'Last), "" & Ada.Characters.Latin_1.HT);
      return Line (First .. (if Tab = 0 then Line'Last else Tab - 1));
   end Field;

   function Close (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0e-12 + 1.0e-9 * abs Want);

   function Measure
     (F : Positive; V, S : Triple; C : B.U.Real_Array := B.U.No_Corr)
      return B.U.Measured_Result is
   begin
      case F is
         when 1 =>
            return
              B.Balance_Point
                ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), C);

         when 2 =>
            return
              B.Degree_Day_Energy
                ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), C);

         when others =>
            return
              B.Ua_From_Energy
                ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), C);
      end case;
   end Measure;

   function Plain (F : Positive; V : Triple) return Long_Float is
   begin
      case F is
         when 1 =>
            return B.Balance_Point (V (1), V (2), V (3)).Value;

         when 2 =>
            return B.Degree_Day_Energy (V (1), V (2), V (3)).Value;

         when others =>
            return B.Ua_From_Energy (V (1), V (2), V (3)).Value;
      end case;
   end Plain;

   procedure Reference is
      File  : Ada.Text_IO.File_Type;
      Seen  : Natural := 0;
      function Name_Of (F : Positive) return String
      is (case F is
            when 1      => "balance_point",
            when 2      => "degree_day_energy",
            when others => "ua_from_energy");
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for F in 1 .. 3 loop
                  if Field (Line, 1) = Name_Of (F) then
                     declare
                        V : constant Triple := Parse (Field (Line, 2));
                        S : constant Triple := Parse (Field (Line, 3));
                        G : constant Triple := Parse (Field (Line, 4));
                        W : constant Long_Float :=
                          Long_Float'Value (Field (Line, 5));
                        R : constant B.U.Measured_Result := Measure (F, V, S);
                     begin
                        Assert (R.Error.Kind = Ok, "reference call ok");
                        Assert (R.Value = Plain (F, V), "bit-for-bit value");
                        Assert (Close (R.Std_Dev, W), "reference std_dev");
                        for I in 1 .. 3 loop
                           Assert (Close (R.Gradient (I), G (I)), "gradient");
                        end loop;
                        Seen := Seen + 1;
                     end;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 3, "all three balance rows found");
   end Reference;

   procedure Correlation_And_Errors is
      V      : constant Triple := [21.0, 600.0, 200.0];
      S      : constant Triple := [0.0021, 0.06, 0.02];
      Exact  : constant Triple := [0.0, 0.0, 0.0];
      Ident  : constant B.U.Real_Array := [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
      Full   : constant B.U.Real_Array := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
      Base   : constant B.U.Measured_Result := Measure (1, V, S);
      Id     : constant B.U.Measured_Result := Measure (1, V, S, Ident);
      Corr   : constant B.U.Measured_Result := Measure (1, V, S, Full);
      Zero   : constant B.U.Measured_Result := Measure (1, V, Exact);
      Part   : constant B.U.Measured_Result :=
        Measure (1, V, [0.0021, 0.0, 0.0]);
      Sum    : constant Long_Float :=
        Base.Gradient (1) * S (1) + Base.Gradient (2) * S (2)
        + Base.Gradient (3) * S (3);
      Bad    : constant B.U.Measured_Result := Measure (1, V, [0.0021, -1.0, 0.0]);
      Inf    : Long_Float := Long_Float'Last;
      Bad_Corr : constant B.U.Measured_Result := Measure (1, V, S, [1.0]);
   begin
      Assert (Base.Std_Dev = Id.Std_Dev, "identity is the default");
      Assert (abs (Corr.Std_Dev - abs Sum) <= 1.0e-12, "full correlation");
      Assert (Zero.Std_Dev = 0.0 and then Zero.Error.Kind = Ok, "exact inputs");
      Assert (Part.Std_Dev = 0.0021, "partly exact: only t_set contributes");
      Assert (Part.Gradient (2) /= 0.0, "gradient includes exact inputs");
      Assert (Bad.Error.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
              "negative deviation names std_dev");
      Inf := Inf * 2.0;
      Assert (Measure (1, V, [Inf, 0.0, 0.0]).Error.Name.all = "std_dev",
              "infinite deviation names std_dev");
      Assert (Measure (1, V, [Inf - Inf, 0.0, 0.0]).Error.Name.all = "std_dev",
              "NaN deviation names std_dev");
      Assert (Bad_Corr.Error.Name.all = "corr", "bad matrix names corr");
      Assert
        (Measure (1, [21.0, 600.0, 0.0], S).Error.Name.all = "ua",
         "nominal range error is kept");
   end Correlation_And_Errors;

   procedure Notes is
      V    : constant Triple := [21.0, 600.0, 200.0];
      Near : constant B.U.Measured_Result := Measure (1, V, [0.0, 0.0, 120.0]);
      Far  : constant B.U.Measured_Result := Measure (1, V, [0.0, 0.0, 1.0]);
      Gone : B.U.Measured_Result (3);
      Got  : Long_Float;
   begin
      Assert (Near.Error.Kind = Ok, "near limit is not an error");
      Assert (Near.Note.Kind = Ricemath_Energy_Basic.Notes.Near_Limit,
              "near_limit note");
      Assert (Ada.Strings.Fixed.Index (Ricemath_Energy_Basic.Notes.Image (Near.Note), "ua") > 0,
              "Image names the input");
      Assert (Far.Note.Kind = Ricemath_Energy_Basic.Notes.None
              and then Ricemath_Energy_Basic.Notes.Image (Far.Note) = "",
              "no note far from the limit");
      Gone.Note := (Kind => Ricemath_Energy_Basic.Notes.Unavailable, others => <>);
      begin
         Got := B.U.Checked_Value (Gone);
         Assert (False, "read of unavailable value " & Got'Image);
      exception
         when Ricemath_Energy_Basic.Notes.Unavailable_Value =>
            null;
      end;
   end Notes;

   procedure Plain_Literals is
   begin
      Assert (Uncertain_Example.Plain_Text'Length > 0, "plain example runs");
      Assert
        (Ada.Strings.Fixed.Index (Uncertain_Example.Measured_Text, "+/-") > 0,
         "measured example runs");
   end Plain_Literals;

   --  Up to four comma-separated numbers; missing ones are zero.
   type Quad is array (1 .. 4) of Long_Float;

   function Parse4 (Text : String) return Quad is
      Result : Quad := [others => 0.0];
      First  : Positive := Text'First;
      Comma  : Natural;
   begin
      for K in 1 .. 4 loop
         exit when First > Text'Last;
         Comma := Ada.Strings.Fixed.Index (Text (First .. Text'Last), ",");
         if Comma = 0 then
            Comma := Text'Last + 1;
         end if;
         Result (K) := Long_Float'Value (Text (First .. Comma - 1));
         First := Comma + 1;
      end loop;
      return Result;
   end Parse4;

   procedure Infiltration is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Name  : constant String :=
              (if Line'Length > 0 and then Line (Line'First) /= '#'
               then Field (Line, 1)
               else "");
         begin
            if Name = "air_changes_per_hour"
              or else Name = "ach_from_decay"
              or else Name = "ach_from_constant_injection"
            then
               declare
                  V : constant Quad := Parse4 (Field (Line, 2));
                  S : constant Quad := Parse4 (Field (Line, 3));
                  G : constant Quad := Parse4 (Field (Line, 4));
                  W : constant Long_Float := Long_Float'Value (Field (Line, 5));
                  M : constant array (1 .. 4) of I.U.Measured :=
                    [(V (1), S (1)), (V (2), S (2)), (V (3), S (3)),
                     (V (4), S (4))];
                  R : constant I.U.Measured_Result :=
                    (if Name = "air_changes_per_hour"
                     then I.Air_Changes_Per_Hour (M (1), M (2))
                     elsif Name = "ach_from_decay"
                     then I.Ach_From_Decay (M (1), M (2), M (3), M (4))
                     else I.Ach_From_Constant_Injection
                         (M (1), M (2), M (3), M (4)));
                  P : constant Long_Float :=
                    (if Name = "air_changes_per_hour"
                     then I.Air_Changes_Per_Hour (V (1), V (2)).Value
                     elsif Name = "ach_from_decay"
                     then I.Ach_From_Decay (V (1), V (2), V (3), V (4)).Value
                     else I.Ach_From_Constant_Injection
                         (V (1), V (2), V (3), V (4)).Value);
               begin
                  Assert (R.Error.Kind = Ok, Name & " ok");
                  Assert (R.Value = P, Name & " bit-for-bit value");
                  Assert (Close (R.Std_Dev, W), Name & " std_dev");
                  for K in R.Gradient'Range loop
                     Assert (Close (R.Gradient (K), G (K)), Name & " gradient");
                  end loop;
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 3, "three infiltration rows found");
      declare
         Full : constant I.U.Real_Array (1 .. 4) := [others => 1.0];
         Two  : constant I.U.Real_Array (1 .. 4) :=
           [1.0, 0.0, 0.0, 0.0];
         pragma Unreferenced (Two);
         A    : constant I.U.Measured_Result :=
           I.Air_Changes_Per_Hour ((0.05, 0.0001), (360.0, 0.036));
         B    : constant I.U.Measured_Result :=
           I.Air_Changes_Per_Hour
             ((0.05, 0.0001), (360.0, 0.036), [1.0, 1.0, 1.0, 1.0]);
         Near : constant I.U.Measured_Result :=
           I.Ach_From_Constant_Injection
             ((0.01, 0.0), (0.0005, 0.0001), (0.0004, 0.0), (360.0, 0.0));
         Bad  : constant I.U.Measured_Result :=
           I.Ach_From_Decay ((100.0, 0.0), (50.0, 0.0), (100.0, 0.0), (2.0, 0.0));
      begin
         pragma Unreferenced (Full);
         Assert
           (abs (B.Std_Dev - abs (A.Gradient (1) * 0.0001 + A.Gradient (2) * 0.036))
            <= 1.0e-12,
            "full correlation uses the full gradient");
         Assert (Near.Note.Kind = Ricemath_Energy_Basic.Notes.Near_Limit,
                 "conc near c_out gives near_limit");
         Assert (Bad.Error.Kind = Invalid_Input and then Bad.Error.Name.all = "c0",
                 "plain error kept");
      end;
   end Infiltration;

   --  Correlated and overflow cases for the infiltration forms, checked
   --  against the reference row gradient (full correlation: |sum g_i s_i|).
   procedure Infiltration_Edges is
      File  : Ada.Text_IO.File_Type;
      Seen  : Natural := 0;
      Huge  : constant Long_Float := Long_Float'Last / 2.0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Field (Line, 1) = "ach_from_decay"
            then
               declare
                  V    : constant Quad := Parse4 (Field (Line, 2));
                  S    : constant Quad := Parse4 (Field (Line, 3));
                  G    : constant Quad := Parse4 (Field (Line, 4));
                  Sum  : Long_Float := 0.0;
                  R    : constant I.U.Measured_Result :=
                    I.Ach_From_Decay
                      ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)),
                       (V (4), S (4)), [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
               begin
                  for K in 1 .. 4 loop
                     Sum := Sum + G (K) * S (K);
                  end loop;
                  Assert (R.Error.Kind = Ok, "correlated call ok");
                  Assert (Close (R.Std_Dev, abs Sum),
                          "correlated std_dev agrees with the reference gradient");
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 1, "decay reference row found");
      declare
         Over : constant I.U.Measured_Result :=
           I.Air_Changes_Per_Hour ((0.05, Huge), (360.0, 0.0));
      begin
         Assert (Over.Error.Kind = No_Value,
                 "overflowing variance gives no value, as the Rust core does");
      end;
   end Infiltration_Edges;

   --  Monthly Erbs and Hitchin rows of the reference table, with a
   --  correlated call and a seam call.
   procedure Monthly is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String :=
              (if Line'Length > 0 and then Line (Line'First) /= '#'
               then Field (Line, 1)
               else "");
         begin
            if Name in "hdd_monthly_erbs" | "cdd_monthly_erbs"
                 | "hdd_monthly_hitchin" | "cdd_monthly_hitchin"
            then
               declare
                  V : constant Quad := Parse4 (Field (Line, 2));
                  S : constant Quad := Parse4 (Field (Line, 3));
                  G : constant Quad := Parse4 (Field (Line, 4));
                  W : constant Long_Float := Long_Float'Value (Field (Line, 5));
                  M : constant array (1 .. 4) of Mo.U.Measured :=
                    [(V (1), S (1)), (V (2), S (2)), (V (3), S (3)),
                     (V (4), S (4))];
                  R : constant Mo.U.Measured_Result :=
                    (if Name = "hdd_monthly_erbs"
                     then Mo.Hdd_Monthly_Erbs (M (1), M (2), M (3), M (4))
                     elsif Name = "cdd_monthly_erbs"
                     then Mo.Cdd_Monthly_Erbs (M (1), M (2), M (3), M (4))
                     elsif Name = "hdd_monthly_hitchin"
                     then Mo.Hdd_Monthly_Hitchin (M (1), M (2), M (3), M (4))
                     else Mo.Cdd_Monthly_Hitchin (M (1), M (2), M (3), M (4)));
                  P : constant Long_Float :=
                    (if Name = "hdd_monthly_erbs"
                     then Mo.Hdd_Monthly_Erbs (V (1), V (2), V (3), V (4)).Value
                     elsif Name = "cdd_monthly_erbs"
                     then Mo.Cdd_Monthly_Erbs (V (1), V (2), V (3), V (4)).Value
                     elsif Name = "hdd_monthly_hitchin"
                     then
                       Mo.Hdd_Monthly_Hitchin (V (1), V (2), V (3), V (4)).Value
                     else
                       Mo.Cdd_Monthly_Hitchin (V (1), V (2), V (3), V (4)).Value);
               begin
                  Assert (R.Error.Kind = Ok, Name & " ok");
                  Assert (R.Value = P, Name & " bit-for-bit value");
                  Assert (Close (R.Std_Dev, W), Name & " std_dev");
                  for K in R.Gradient'Range loop
                     Assert (Close (R.Gradient (K), G (K)), Name & " gradient");
                  end loop;
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 12, "twelve monthly rows found");
      declare
         A : constant Mo.U.Measured_Result :=
           Mo.Hdd_Monthly_Hitchin
             ((14.0, 0.0014), (15.0, 0.0015), (0.4, 0.0001), (30.0, 0.003));
         B : constant Mo.U.Measured_Result :=
           Mo.Hdd_Monthly_Hitchin
             ((14.0, 0.0014), (15.0, 0.0015), (0.4, 0.0001), (30.0, 0.003),
              [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
               1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
         Sum : Long_Float := 0.0;
         Seam : constant Mo.U.Measured_Result :=
           Mo.Hdd_Monthly_Erbs
             ((15.0, 0.5), (3.0, 0.0), (15.0, 0.0), (30.0, 0.0));
         Bad : constant Mo.U.Measured_Result :=
           Mo.Hdd_Monthly_Erbs
             ((15.0, 0.0), (0.0, 0.0), (15.0, 0.0), (30.0, 0.0));
      begin
         for K in 1 .. 4 loop
            Sum := Sum + A.Gradient (K) * (case K is
                                             when 1 => 0.0014,
                                             when 2 => 0.0015,
                                             when 3 => 0.0001,
                                             when others => 0.003);
         end loop;
         Assert (Close (B.Std_Dev, abs Sum), "full correlation");
         Assert (Seam.Error.Kind = Ok
                 and then Seam.Note.Kind = Ricemath_Energy_Basic.Notes.Near_Limit,
                 "seam at h = 0 gives near_limit");
         Assert (Bad.Error.Kind = Invalid_Input, "plain error kept");
      end;
   end Monthly;

   --  Five comma-separated numbers; missing ones are zero.
   type Quint is array (1 .. 5) of Long_Float;

   function Parse5 (Text : String) return Quint is
      Result : Quint := [others => 0.0];
      First  : Positive := Text'First;
      Comma  : Natural;
   begin
      for K in 1 .. 5 loop
         exit when First > Text'Last;
         Comma := Ada.Strings.Fixed.Index (Text (First .. Text'Last), ",");
         if Comma = 0 then
            Comma := Text'Last + 1;
         end if;
         Result (K) := Long_Float'Value (Text (First .. Comma - 1));
         First := Comma + 1;
      end loop;
      return Result;
   end Parse5;

   function Sine_Measured
     (Name : String; V, S : Quint) return Si.U.Measured_Result
   is
      M : constant array (1 .. 5) of Si.U.Measured :=
        [(V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)),
         (V (5), S (5))];
   begin
      if Name = "hdd_single_sine" then
         return Si.Hdd_Single_Sine (M (1), M (2), M (3));
      elsif Name = "cdd_single_sine" then
         return Si.Cdd_Single_Sine (M (1), M (2), M (3));
      elsif Name = "hdd_double_sine" then
         return Si.Hdd_Double_Sine (M (1), M (2), M (3), M (4));
      elsif Name = "cdd_double_sine" then
         return Si.Cdd_Double_Sine (M (1), M (2), M (3), M (4));
      elsif Name = "cdd_single_sine_horizontal" then
         return Si.Cdd_Single_Sine_Horizontal (M (1), M (2), M (3), M (4));
      elsif Name = "cdd_single_sine_vertical" then
         return Si.Cdd_Single_Sine_Vertical (M (1), M (2), M (3), M (4));
      elsif Name = "cdd_double_sine_horizontal" then
         return
           Si.Cdd_Double_Sine_Horizontal (M (1), M (2), M (3), M (4), M (5));
      else
         return
           Si.Cdd_Double_Sine_Vertical (M (1), M (2), M (3), M (4), M (5));
      end if;
   end Sine_Measured;

   function Sine_Plain (Name : String; V : Quint) return Long_Float is
   begin
      if Name = "hdd_single_sine" then
         return Si.Hdd_Single_Sine (V (1), V (2), V (3)).Value;
      elsif Name = "cdd_single_sine" then
         return Si.Cdd_Single_Sine (V (1), V (2), V (3)).Value;
      elsif Name = "hdd_double_sine" then
         return Si.Hdd_Double_Sine (V (1), V (2), V (3), V (4)).Value;
      elsif Name = "cdd_double_sine" then
         return Si.Cdd_Double_Sine (V (1), V (2), V (3), V (4)).Value;
      elsif Name = "cdd_single_sine_horizontal" then
         return Si.Cdd_Single_Sine_Horizontal (V (1), V (2), V (3), V (4)).Value;
      elsif Name = "cdd_single_sine_vertical" then
         return Si.Cdd_Single_Sine_Vertical (V (1), V (2), V (3), V (4)).Value;
      elsif Name = "cdd_double_sine_horizontal" then
         return
           Si.Cdd_Double_Sine_Horizontal (V (1), V (2), V (3), V (4), V (5))
             .Value;
      else
         return
           Si.Cdd_Double_Sine_Vertical (V (1), V (2), V (3), V (4), V (5))
             .Value;
      end if;
   end Sine_Plain;

   --  The sine rows of the reference table: value, gradient and std_dev,
   --  and a full-correlation call for each row.
   procedure Sine is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String :=
              (if Line'Length > 0 and then Line (Line'First) /= '#'
               then Field (Line, 1)
               else "");
         begin
            if Name'Length > 4
              and then (Ada.Strings.Fixed.Index (Name, "_sine") > 0)
            then
               declare
                  V : constant Quint := Parse5 (Field (Line, 2));
                  S : constant Quint := Parse5 (Field (Line, 3));
                  G : constant Quint := Parse5 (Field (Line, 4));
                  W : constant Long_Float := Long_Float'Value (Field (Line, 5));
                  R : constant Si.U.Measured_Result := Sine_Measured (Name, V, S);
                  N : constant Natural := R.Gradient'Length;
                  Sum : Long_Float := 0.0;
               begin
                  Assert (R.Error.Kind = Ok, Name & " ok");
                  Assert (R.Note.Kind /= Ricemath_Energy_Basic.Notes.Unavailable,
                          Name & " available");
                  Assert (R.Value = Sine_Plain (Name, V), Name & " bit-for-bit");
                  Assert (Close (R.Std_Dev, W), Name & " std_dev");
                  for K in 1 .. N loop
                     Assert (Close (R.Gradient (K), G (K)), Name & " gradient");
                     Sum := Sum + R.Gradient (K) * S (K);
                  end loop;
                  declare
                     Ones : constant Si.U.Real_Array (1 .. N * N) :=
                       [others => 1.0];
                     M    : constant array (1 .. 5) of Si.U.Measured :=
                       [(V (1), S (1)), (V (2), S (2)), (V (3), S (3)),
                        (V (4), S (4)), (V (5), S (5))];
                     C    : constant Si.U.Measured_Result :=
                       (case N is
                          when 3 =>
                            (if Name = "hdd_single_sine"
                             then Si.Hdd_Single_Sine (M (1), M (2), M (3), Ones)
                             else Si.Cdd_Single_Sine (M (1), M (2), M (3), Ones)),
                          when 4 =>
                            (if Name = "hdd_double_sine"
                             then Si.Hdd_Double_Sine
                                    (M (1), M (2), M (3), M (4), Ones)
                             elsif Name = "cdd_double_sine"
                             then Si.Cdd_Double_Sine
                                    (M (1), M (2), M (3), M (4), Ones)
                             elsif Name = "cdd_single_sine_horizontal"
                             then Si.Cdd_Single_Sine_Horizontal
                                    (M (1), M (2), M (3), M (4), Ones)
                             else Si.Cdd_Single_Sine_Vertical
                                    (M (1), M (2), M (3), M (4), Ones)),
                          when others =>
                            (if Name = "cdd_double_sine_horizontal"
                             then Si.Cdd_Double_Sine_Horizontal
                                    (M (1), M (2), M (3), M (4), M (5), Ones)
                             else Si.Cdd_Double_Sine_Vertical
                                    (M (1), M (2), M (3), M (4), M (5), Ones)));
                  begin
                     Assert (Close (C.Std_Dev, abs Sum), Name & " correlated");
                  end;
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 28, "all sine rows found");
      declare
         Seam : constant Si.U.Measured_Result :=
           Si.Hdd_Single_Sine ((2.0, 0.0), (12.0, 0.0), (12.0, 0.1));
         Bad  : constant Si.U.Measured_Result :=
           Si.Hdd_Single_Sine ((12.0, 0.0), (2.0, 0.0), (5.0, 0.0));
         Day  : constant Si.U.Measured_Result :=
           Si.Hdd_Single_Sine ((5.0, 0.1), (5.0, 0.1), (5.0, 0.1));
      begin
         Assert (Seam.Error.Kind = Ok
                 and then Seam.Note.Kind = Ricemath_Energy_Basic.Notes.Near_Limit,
                 "base at t_max gives near_limit");
         Assert (Bad.Error.Kind = Invalid_Input, "plain error kept");
         Assert (Day.Note.Kind = Ricemath_Energy_Basic.Notes.Unavailable,
                 "collapsed day is unavailable");
      end;
   end Sine;

end Uncertain_Tests;
