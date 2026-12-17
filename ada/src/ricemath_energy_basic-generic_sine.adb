package body Ricemath_Energy_Basic.Generic_Sine
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   package H is new Generic_Float_Helpers (Real);

   Name_T_Min   : aliased constant String := "t_min";
   Name_T_Max   : aliased constant String := "t_max";
   Name_Next    : aliased constant String := "t_min_next";
   Name_Base    : aliased constant String := "base";
   Name_Upper   : aliased constant String := "upper";
   Why_Finite   : aliased constant String := "must be finite";
   Why_Max      : aliased constant String := "must be at least t_min";
   Why_Next     : aliased constant String := "must be at most t_max";
   Why_Upper    : aliased constant String := "must be greater than base";
   Why_Overflow : aliased constant String := "overflow";

   function Bad (Name, Why : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Why);

   --  check_day, then (double) t_min_next, then base, as in src/sine.rs.
   function Day_Inputs
     (Lo, Hi, Next, Base : Real; Double : Boolean) return Error
   is (if not H.Is_Finite (Lo)
       then Bad (Name_T_Min'Access, Why_Finite'Access)
       elsif not H.Is_Finite (Hi)
       then Bad (Name_T_Max'Access, Why_Finite'Access)
       elsif Hi < Lo
       then Bad (Name_T_Max'Access, Why_Max'Access)
       elsif Double and then not H.Is_Finite (Next)
       then Bad (Name_Next'Access, Why_Finite'Access)
       elsif Double and then Next > Hi
       then Bad (Name_Next'Access, Why_Next'Access)
       elsif not H.Is_Finite (Base)
       then Bad (Name_Base'Access, Why_Finite'Access)
       else (Kind => Ok));

   --  The upper cutoff check, after the ordinary arguments.
   function Upper_Input (Base, Upper : Real) return Error
   is (if not H.Is_Finite (Upper)
       then Bad (Name_Upper'Access, Why_Finite'Access)
       elsif Upper <= Base
       then Bad (Name_Upper'Access, Why_Upper'Access)
       else (Kind => Ok));

   --  The finite check of src/error.rs: No_Value when V is not finite.
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (V, (Kind => Ok))
       else (0.0, (Kind => No_Value, No_Value_Reason => Why_Overflow'Access)));

   function Not_Finite return Real;
   function Heating (Lo, Hi, Base : Real) return Real;
   function Cooling (Lo, Hi, Base : Real) return Real;
   function Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Real;
   function Single_Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Result;
   function Double_Cutoff
     (Lo, Hi, Next, Base, Upper : Real; Vertical : Boolean) return Result;

   --  A value that is not finite, the stand-in for asin outside [-1, 1].
   function Not_Finite return Real is
      V : Real := H.Max;
   begin
      V := V * V;
      return V;
   end Not_Finite;

   function Asin (S : Real) return Real
   is (if abs S > 1.0 then Not_Finite else H.Asin (S));

   function Heating (Lo, Hi, Base : Real) return Real is
      Mean : constant Real := H.Half * Lo + H.Half * Hi;
      Amp  : constant Real := H.Half * Hi - H.Half * Lo;
   begin
      if Base >= Hi then
         return Base - Mean;
      elsif Base <= Lo then
         return 0.0;
      end if;
      declare
         S       : constant Real := (Base - Mean) / Amp;
         Th      : constant Real := Asin (S);
         Cs      : constant Real := H.Sqrt ((1.0 - S) * (1.0 + S));
         Half_Pi : constant Real := H.Pi * H.Half;
      begin
         return ((Base - Mean) * (Half_Pi + Th) + Amp * Cs) / H.Pi;
      end;
   end Heating;

   function Cooling (Lo, Hi, Base : Real) return Real is
      Mean : constant Real := H.Half * Lo + H.Half * Hi;
      Amp  : constant Real := H.Half * Hi - H.Half * Lo;
   begin
      if Base <= Lo then
         return Mean - Base;
      elsif Base >= Hi then
         return 0.0;
      end if;
      declare
         S       : constant Real := (Base - Mean) / Amp;
         Th      : constant Real := Asin (S);
         Cs      : constant Real := H.Sqrt ((1.0 - S) * (1.0 + S));
         Half_Pi : constant Real := H.Pi * H.Half;
      begin
         return ((Mean - Base) * (Half_Pi - Th) + Amp * Cs) / H.Pi;
      end;
   end Cooling;

   --  Cutoff cooling after the checks; Vertical removes the capped part.
   function Cutoff (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Real
   is
      Horizontal : constant Real :=
        Cooling (Lo, Hi, Base) - Cooling (Lo, Hi, Upper);
      Mean       : constant Real := H.Half * Lo + H.Half * Hi;
      Amp        : constant Real := H.Half * Hi - H.Half * Lo;
      Fraction   : Real;
   begin
      if not Vertical or else Upper >= Hi then
         return Horizontal;
      end if;
      if Upper < Lo then
         Fraction := 1.0;
      else
         Fraction := (H.Pi * H.Half - Asin ((Upper - Mean) / Amp)) / H.Pi;
      end if;
      return Horizontal - (Upper - Base) * Fraction;
   end Cutoff;

   function Hdd_Single_Sine (T_Min, T_Max, Base : Real) return Result is
      E : constant Error := Day_Inputs (T_Min, T_Max, 0.0, Base, False);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Heating (T_Min, T_Max, Base));
   end Hdd_Single_Sine;

   function Cdd_Single_Sine (T_Min, T_Max, Base : Real) return Result is
      E : constant Error := Day_Inputs (T_Min, T_Max, 0.0, Base, False);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Cooling (T_Min, T_Max, Base));
   end Cdd_Single_Sine;

   function Hdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is
      E : constant Error := Day_Inputs (T_Min, T_Max, T_Min_Next, Base, True);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Heating (T_Min, T_Max, Base)
           + H.Half * Heating (T_Min_Next, T_Max, Base));
   end Hdd_Double_Sine;

   function Cdd_Double_Sine
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is
      E : constant Error := Day_Inputs (T_Min, T_Max, T_Min_Next, Base, True);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Cooling (T_Min, T_Max, Base)
           + H.Half * Cooling (T_Min_Next, T_Max, Base));
   end Cdd_Double_Sine;

   function Single_Cutoff
     (Lo, Hi, Base, Upper : Real; Vertical : Boolean) return Result
   is
      E : Error := Day_Inputs (Lo, Hi, 0.0, Base, False);
   begin
      if E.Kind = Ok then
         E := Upper_Input (Base, Upper);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Finish (Cutoff (Lo, Hi, Base, Upper, Vertical));
   end Single_Cutoff;

   function Double_Cutoff
     (Lo, Hi, Next, Base, Upper : Real; Vertical : Boolean) return Result
   is
      E : Error := Day_Inputs (Lo, Hi, Next, Base, True);
   begin
      if E.Kind = Ok then
         E := Upper_Input (Base, Upper);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Finish
          (H.Half
           * Cutoff (Lo, Hi, Base, Upper, Vertical)
           + H.Half * Cutoff (Next, Hi, Base, Upper, Vertical));
   end Double_Cutoff;

   function Cdd_Single_Sine_Horizontal
     (T_Min, T_Max, Base, Upper : Real) return Result
   is (Single_Cutoff (T_Min, T_Max, Base, Upper, False));

   function Cdd_Single_Sine_Vertical
     (T_Min, T_Max, Base, Upper : Real) return Result
   is (Single_Cutoff (T_Min, T_Max, Base, Upper, True));

   function Cdd_Double_Sine_Horizontal
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result
   is (Double_Cutoff (T_Min, T_Max, T_Min_Next, Base, Upper, False));

   function Cdd_Double_Sine_Vertical
     (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result
   is (Double_Cutoff (T_Min, T_Max, T_Min_Next, Base, Upper, True));

end Ricemath_Energy_Basic.Generic_Sine;
