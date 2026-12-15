with Ricemath_Energy_Basic.Generic_Daily;
with Ricemath_Energy_Basic.Generic_Sine;

package body Ricemath_Energy_Basic.Generic_Series
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);
   package D is new Generic_Daily (Real);
   package S is new Generic_Sine (Real);

   Name_Temps    : aliased constant String := "temps";
   Name_Base     : aliased constant String := "base";
   Name_Days     : aliased constant String := "days";
   Name_Bin      : aliased constant String := "bin_temps";
   Name_Hours    : aliased constant String := "hours";
   Name_Lowest   : aliased constant String := "lowest";
   Name_Width    : aliased constant String := "width";
   Name_Ua       : aliased constant String := "ua";
   Name_Balance  : aliased constant String := "balance";
   Name_Eff      : aliased constant String := "efficiency";
   Why_Finite    : aliased constant String := "must be finite";
   Why_Positive  : aliased constant String :=
     "must be finite and greater than 0";
   Why_Non_Neg   : aliased constant String := "must be finite and at least 0";
   Why_Empty     : aliased constant String := "must not be empty";
   Why_Match     : aliased constant String := "must match bin_temps length";
   Why_Overflow  : aliased constant String := "overflow";

   type Rule is (Finite, Positive, Non_Negative);

   --  The check of src/error.rs: Ok, or Invalid_Input with name and reason.
   function Check (Name : Text; V : Real; R : Rule) return Error
   is (if (case R is
             when Finite       => H.Is_Finite (V),
             when Positive     => H.Is_Finite (V) and then V > 0.0,
             when Non_Negative => H.Is_Finite (V) and then V >= 0.0)
       then (Kind => Ok)
       else
         (Kind   => Invalid_Input,
          Name   => Name,
          Reason =>
            (case R is
               when Finite       => Why_Finite'Access,
               when Positive     => Why_Positive'Access,
               when Non_Negative => Why_Non_Neg'Access)));

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (V, (Kind => Ok))
       else (0.0, (Kind => No_Value, No_Value_Reason => Why_Overflow'Access)));

   function Bin_Slice (Name : Text; V : Real_Array; R : Rule) return Error;
   function Bin_Inputs (Bin_Temps, Hours : Real_Array) return Error;
   function Hourly
     (Temps : Real_Array; Base : Real; Heating : Boolean) return Result;
   function Daily
     (Lo, Hi, Base : Real; Kind : Degree_Day_Kind; Method : Daily_Method)
      return Result;

   --  bin_slice of src/series.rs: not empty, then each value in order.
   function Bin_Slice (Name : Text; V : Real_Array; R : Rule) return Error is
      E : Error := (Kind => Ok);
   begin
      if V'Length = 0 then
         return
           (Kind => Invalid_Input, Name => Name, Reason => Why_Empty'Access);
      end if;
      for X of V loop
         E := Check (Name, X, R);
         exit when E.Kind /= Ok;
      end loop;
      return E;
   end Bin_Slice;

   function Bin_Inputs (Bin_Temps, Hours : Real_Array) return Error is
      E : Error := Bin_Slice (Name_Bin'Access, Bin_Temps, Finite);
   begin
      if E.Kind = Ok then
         E := Bin_Slice (Name_Hours'Access, Hours, Non_Negative);
      end if;
      if E.Kind = Ok and then Bin_Temps'Length /= Hours'Length then
         E :=
           (Kind   => Invalid_Input,
            Name   => Name_Hours'Access,
            Reason => Why_Match'Access);
      end if;
      return E;
   end Bin_Inputs;

   function Hourly
     (Temps : Real_Array; Base : Real; Heating : Boolean) return Result
   is
      E   : Error := Bin_Slice (Name_Temps'Access, Temps, Finite);
      Acc : Real := 0.0;
      Dif : Real;
   begin
      if E.Kind = Ok then
         E := Check (Name_Base'Access, Base, Finite);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      for T of Temps loop
         Dif := (if Heating then Base - T else T - Base);
         if Dif > 0.0 then
            Acc := Acc + Dif;
         end if;
      end loop;
      return Finish (Acc / 24.0);
   end Hourly;

   function Hdd_Hourly (Temps : Real_Array; Base : Real) return Result
   is (Hourly (Temps, Base, True));

   function Cdd_Hourly (Temps : Real_Array; Base : Real) return Result
   is (Hourly (Temps, Base, False));

   --  The daily function that the kind and the method select.
   function Daily
     (Lo, Hi, Base : Real; Kind : Degree_Day_Kind; Method : Daily_Method)
      return Result
   is
      function Convert (R : D.Result) return Result
      is (R.Value, R.Error);
      function Sine (R : S.Result) return Result
      is (R.Value, R.Error);
   begin
      case Method is
         when Mean        =>
            return
              Convert
                (if Kind = Heating
                 then D.Hdd_Mean (Lo, Hi, Base)
                 else D.Cdd_Mean (Lo, Hi, Base));

         when Met_Office  =>
            return
              Convert
                (if Kind = Heating
                 then D.Hdd_Met_Office (Lo, Hi, Base)
                 else D.Cdd_Met_Office (Lo, Hi, Base));

         when Single_Sine =>
            return
              Sine
                (if Kind = Heating
                 then S.Hdd_Single_Sine (Lo, Hi, Base)
                 else S.Cdd_Single_Sine (Lo, Hi, Base));
      end case;
   end Daily;

   function Degree_Day_Sum
     (Days   : Day_Array;
      Base   : Real;
      Kind   : Degree_Day_Kind;
      Method : Daily_Method) return Result
   is
      Acc : Real := 0.0;
      R   : Result;
   begin
      if Days'Length = 0 then
         return
           (0.0,
            (Kind   => Invalid_Input,
             Name   => Name_Days'Access,
             Reason => Why_Empty'Access));
      end if;
      for X of Days loop
         R := Daily (X (1), X (2), Base, Kind, Method);
         if R.Error.Kind /= Ok then
            return (0.0, R.Error);
         end if;
         Acc := Acc + R.Value;
      end loop;
      return Finish (Acc);
   end Degree_Day_Sum;

   function Temperature_Bins
     (Temps : Real_Array; Lowest, Width : Real; Hours : in out Real_Array)
      return Error
   is
      E     : Error := Bin_Slice (Name_Temps'Access, Temps, Finite);
      J     : Real := 1.0;
      Lower : Real;
      Upper : Real;
      First : constant Integer := Hours'First;
      Last  : constant Integer := Hours'Last;
   begin
      if E.Kind = Ok then
         E := Check (Name_Lowest'Access, Lowest, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Width'Access, Width, Positive);
      end if;
      if E.Kind = Ok then
         E := Bin_Slice (Name_Hours'Access, Hours, Non_Negative);
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for I in First + 1 .. Last loop
         if Finish (Lowest + J * Width).Error.Kind /= Ok then
            return (Kind => No_Value, No_Value_Reason => Why_Overflow'Access);
         end if;
         J := J + 1.0;
      end loop;
      J := 0.0;
      for I in First .. Last loop
         Lower := Lowest + J * Width;
         J := J + 1.0;
         Upper := Lowest + J * Width;
         for T of Temps loop
            if (I = First or else T >= Lower)
              and then (I = Last or else T < Upper)
            then
               Hours (I) := Hours (I) + 1.0;
            end if;
         end loop;
      end loop;
      return (Kind => Ok);
   end Temperature_Bins;

   function Degree_Days_From_Bins
     (Bin_Temps, Hours : Real_Array; Base : Real; Kind : Degree_Day_Kind)
      return Result
   is
      E   : Error := Bin_Inputs (Bin_Temps, Hours);
      Sum : Real := 0.0;
      Dif : Real;
   begin
      if E.Kind = Ok then
         E := Check (Name_Base'Access, Base, Finite);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      for K in 0 .. Bin_Temps'Length - 1 loop
         declare
            T : constant Real := Bin_Temps (Bin_Temps'First + K);
            W : constant Real := Hours (Hours'First + K);
         begin
            Dif := (if Kind = Heating then Base - T else T - Base);
            if Dif > 0.0 then
               Sum := Sum + W * Dif;
            end if;
         end;
      end loop;
      return Finish (Sum / 24.0);
   end Degree_Days_From_Bins;

   function Bin_Energy
     (Bin_Temps, Hours : Real_Array; Ua, Balance, Efficiency : Real)
      return Result
   is
      E   : Error := Bin_Inputs (Bin_Temps, Hours);
      Sum : Real := 0.0;
   begin
      if E.Kind = Ok then
         E := Check (Name_Ua'Access, Ua, Non_Negative);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Balance'Access, Balance, Finite);
      end if;
      if E.Kind = Ok then
         E := Check (Name_Eff'Access, Efficiency, Positive);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      for K in 0 .. Bin_Temps'Length - 1 loop
         declare
            T : constant Real := Bin_Temps (Bin_Temps'First + K);
            W : constant Real := Hours (Hours'First + K);
         begin
            if Balance > T then
               Sum := Sum + W * Ua * (Balance - T) / Efficiency;
            end if;
         end;
      end loop;
      return Finish (Sum);
   end Bin_Energy;

end Ricemath_Energy_Basic.Generic_Series;
