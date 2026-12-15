package body Ricemath_Energy_Basic.Generic_Daily
  with SPARK_Mode => Off --  Rounded arithmetic is outside SPARK.
is
   package H is new Generic_Float_Helpers (Real);
   Lo_Name    : aliased constant String := "t_min";
   Hi_Name    : aliased constant String := "t_max";
   Next_Name  : aliased constant String := "t_min_next";
   Base_Name  : aliased constant String := "base";
   Finite_Why : aliased constant String := "must be finite";
   Hi_Why     : aliased constant String := "must be at least t_min";
   Next_Why   : aliased constant String := "must be at most t_max";
   Overflow   : aliased constant String := "overflow";
   Quarter_64 : constant Long_Float := 0.25;
   Quarter    : constant Real := Real (Quarter_64);
   function Bad (Name, Why : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Why);
   function Inputs (Lo, Hi, Next, Base : Real; Double : Boolean) return Error;
   function Inputs (Lo, Hi, Next, Base : Real; Double : Boolean) return Error
   is
   begin
      if not H.Is_Finite (Lo) then
         return Bad (Lo_Name'Access, Finite_Why'Access);
      elsif not H.Is_Finite (Hi) then
         return Bad (Hi_Name'Access, Finite_Why'Access);
      elsif Hi < Lo then
         return Bad (Hi_Name'Access, Hi_Why'Access);
      elsif Double and then not H.Is_Finite (Next) then
         return Bad (Next_Name'Access, Finite_Why'Access);
      elsif Double and then Next > Hi then
         return Bad (Next_Name'Access, Next_Why'Access);
      elsif not H.Is_Finite (Base) then
         return Bad (Base_Name'Access, Finite_Why'Access);
      end if;
      return (Kind => Ok);
   end Inputs;
   function Finish (V : Real) return Result
   is (if H.Is_Finite (V)
       then (V, (Kind => Ok))
       else (0.0, (Kind => No_Value, No_Value_Reason => Overflow'Access)));
   function Triangle (Lo, Hi, Base : Real) return Real;
   function Triangle (Lo, Hi, Base : Real) return Real is
      Height : Real;
   begin
      if Base <= Lo then
         return 0.5 * Lo + 0.5 * Hi - Base;
      elsif Base >= Hi then
         return 0.0;
      end if;
      Height := Hi - Base;
      return Height * Height / (2.0 * (Hi - Lo));
   end Triangle;
   function Daily
     (Lo, Hi, Next, Base : Real;
      Method             : Natural;
      Heating, Double    : Boolean := False) return Result;
   function Daily
     (Lo, Hi, Next, Base : Real;
      Method             : Natural;
      Heating, Double    : Boolean := False) return Result
   is
      E       : constant Error := Inputs (Lo, Hi, Next, Base, Double);
      Mean, V : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Mean := 0.5 * Lo + 0.5 * Hi;
      if Method = 2 then
         if Double then
            V :=
              (if Heating
               then
                 0.5
                 * Triangle (-Hi, -Lo, -Base)
                 + 0.5 * Triangle (-Hi, -Next, -Base)
               else
                 0.5
                 * Triangle (Lo, Hi, Base)
                 + 0.5 * Triangle (Next, Hi, Base));
         else
            V :=
              (if Heating
               then Triangle (-Hi, -Lo, -Base)
               else Triangle (Lo, Hi, Base));
         end if;
      elsif Method = 0 then
         V := (if Heating then Base - Mean else Mean - Base);
         V := (if V > 0.0 then V else 0.0);
      elsif Heating then
         V :=
           (if Hi <= Base
            then Base - Mean
            elsif Mean <= Base
            then 0.5 * (Base - Lo) - Quarter * (Hi - Base)
            elsif Lo < Base
            then Quarter * (Base - Lo)
            else 0.0);
      else
         V :=
           (if Lo >= Base
            then Mean - Base
            elsif Mean >= Base
            then 0.5 * (Hi - Base) - Quarter * (Base - Lo)
            elsif Hi > Base
            then Quarter * (Hi - Base)
            else 0.0);
      end if;
      return Finish (V);
   end Daily;
   function Hdd_Mean (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 0, True));
   function Cdd_Mean (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 0));
   function Hdd_Met_Office (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 1, True));
   function Cdd_Met_Office (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 1));
   function Hdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 2, True));
   function Cdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min, Base, 2));
   function Hdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min_Next, Base, 2, True, True));
   function Cdd_Double_Triangle
     (T_Min, T_Max, T_Min_Next, Base : Real) return Result
   is (Daily (T_Min, T_Max, T_Min_Next, Base, 2, False, True));
end Ricemath_Energy_Basic.Generic_Daily;
