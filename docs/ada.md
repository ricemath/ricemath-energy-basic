# Ada package

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. It is a native Ada 2022 package. It has no C library and no other dependency.

An error is a value, not an exception. Each function returns a record with a `Value` and an `Error`. Look at `Error.Kind` before you use `Value`.

## Install

The package is not in the Alire index yet. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-energy-basic
```

With Alire, add the crate from the copy. The crate name is the name in `ada/alire.toml`:

```sh
alr with ricemath_energy_basic --use=<path of the copy>/ada
```

Without Alire, build the project file in `ada/` with `gprbuild`:

```sh
cd ricemath-energy-basic
gprbuild -P ada/ricemath_energy_basic.gpr
```

In your project file, add `with "ricemath_energy_basic.gpr";`. A GNAT compiler with Ada 2022 support is required.

## Choose a precision

Each calculation package is generic over a floating-point type. The ready packages are:

| Package | Float type |
|---|---|
| `Ricemath_Energy_Basic.F64_Balance` | `Long_Float` |
| `Ricemath_Energy_Basic.F64_Daily_Fit` (`Daily`, `Fit`) | `Long_Float` |
| `Ricemath_Energy_Basic.F64_Infil_Monthly` (`Infiltration`, `Monthly`) | `Long_Float` |
| `Ricemath_Energy_Basic.F64_Power_Law` (`Power_Law`) | `Long_Float` |
| `Ricemath_Energy_Basic.F64_Rc` (`One`, `Two`) | `Long_Float` |
| `Ricemath_Energy_Basic.F64_Sine_Series` (`Sine`, `Series`) | `Long_Float` |

The `F32_` packages have the same names and use `Float`. To use another type, make your own instance of a `Generic_` package.

## Errors

`Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Invalid_Input` names the first input that is wrong. `No_Value` means that the result is not a finite number. `Message (Error)` returns the text of the error.

## Example

The program `ada/examples/energy_example.adb` calls the main functions and one error case. Build it with `gprbuild -P ada/examples/energy_example.gpr`. This is the code of the package `Doc_Example`. A test keeps it equal to this page.

<!-- example-code -->
```ada
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Energy_Basic;
with Ricemath_Energy_Basic.F64_Balance;
with Ricemath_Energy_Basic.F64_Daily_Fit;
with Ricemath_Energy_Basic.F64_Infil_Monthly;

package body Doc_Example with SPARK_Mode => Off is
   use Ricemath_Energy_Basic;

   package Fio is new Ada.Text_IO.Float_IO (Long_Float);

   function Show (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Fio.Put (Buffer, V, Aft => 3, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Show;

   function Report return String is
      Balance : constant F64_Balance.Result :=
        F64_Balance.Balance_Point (T_Set => 21.0, Gains => 500.0, Ua => 250.0);
      Heating : constant F64_Daily_Fit.Daily.Result :=
        F64_Daily_Fit.Daily.Hdd_Mean (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
      Energy  : constant F64_Balance.Result :=
        F64_Balance.Degree_Day_Energy
          (Ua => 250.0, Degree_Days => Heating.Value, Efficiency => 0.9);
      Bad     : constant F64_Infil_Monthly.Infiltration.Result :=
        F64_Infil_Monthly.Infiltration.Air_Changes_Per_Hour (Flow => 0.05, Volume => 0.0);
   begin
      return
        "Balance point (degC): " & Show (Balance.Value) & LF
        & "Heating degree days: " & Show (Heating.Value) & LF
        & "Energy (Wh): " & Show (Energy.Value) & LF
        & "Error: " & Message (Bad.Error) & LF;
   end Report;
end Doc_Example;
```

This is the output of the program:

<!-- example-output -->
```text
Balance point (degC): 19.000
Heating degree days: 9.500
Energy (Wh): 63333.333
Error: invalid input volume: must be finite and greater than 0
```

## Uncertain numbers

Plain calls do not change. Their signatures, results, errors and speed are the same as before. This section is optional: it adds a second call with the same name for numbers that have a standard deviation. At present the measured calls exist for `Balance_Point`, `Degree_Day_Energy`, `Ua_From_Energy`, `Air_Changes_Per_Hour`, `Ach_From_Decay` and `Ach_From_Constant_Injection`, and for the degree-day functions of one day (mean, Met Office, single and double triangle, single and double sine, with the horizontal and vertical cutoffs) and of one month (Erbs and Hitchin).

A `Measured` has a `Value` and a `Std_Dev`. A `Std_Dev` of 0 means the number is exact. The measured call takes one `Measured` for each input, in the order of the plain call, and an optional `Corr`: a row-major correlation matrix with one row and one column for each input. Without `Corr`, the inputs are independent. The result has `Value` (the same bits as the plain result), `Std_Dev`, `Gradient` (one partial derivative for each input, exact inputs included), `Note` and `Error`.

The two calls side by side, for the same inputs:

```ada
Plain    : constant B.Result := B.Balance_Point (21.0, 600.0, 200.0);
Measured : constant B.U.Measured_Result :=
  B.Balance_Point
    ((Value => 21.0, Std_Dev => 0.0021),
     (Value => 600.0, Std_Dev => 0.06),
     (Value => 200.0, Std_Dev => 0.02));
```

An invalid deviation (negative, infinite or not a number) gives an `Invalid_Input` error that names `std_dev`. A plain input error keeps its name and reason.

`Note` tells you about a valid result. `Near_Limit` means that the interval of two standard deviations of an input crosses a limit of the plain call; the call still returns a full result. `Unavailable` means that the value is not available: `Checked_Value` and `Checked_Std_Dev` raise `Unavailable_Value` for it. `Ricemath_Energy_Basic.Notes.Image (Result.Note)` gives the text, and it names the input.

**Measured calls of the degree-day functions.** Each function below has the plain call and the measured call with the same name. The value of the measured call is the plain value. Near a seam of the formula (a base at the day minimum or maximum, or a collapsed day) the note is `Near_Limit` or `Unavailable`.

For the daily degree days:

```ada
package D renames Ricemath_Energy_Basic.F64_Daily_Fit.Daily;

Plain_Hdd_Mean    : constant D.Result := D.Hdd_Mean (2.0, 12.0, 15.0);
Measured_Hdd_Mean : constant D.U.Measured_Result :=
  D.Hdd_Mean
    ((2.0, 0.2), (12.0, 0.2), (15.0, 0.1));

Plain_Cdd_Mean    : constant D.Result := D.Cdd_Mean (2.0, 12.0, 10.0);
Measured_Cdd_Mean : constant D.U.Measured_Result :=
  D.Cdd_Mean
    ((2.0, 0.2), (12.0, 0.2), (10.0, 0.1));

Plain_Hdd_Met_Office    : constant D.Result := D.Hdd_Met_Office (2.0, 12.0, 15.0);
Measured_Hdd_Met_Office : constant D.U.Measured_Result :=
  D.Hdd_Met_Office
    ((2.0, 0.2), (12.0, 0.2), (15.0, 0.1));

Plain_Cdd_Met_Office    : constant D.Result := D.Cdd_Met_Office (2.0, 12.0, 10.0);
Measured_Cdd_Met_Office : constant D.U.Measured_Result :=
  D.Cdd_Met_Office
    ((2.0, 0.2), (12.0, 0.2), (10.0, 0.1));

Plain_Hdd_Single_Triangle    : constant D.Result := D.Hdd_Single_Triangle (2.0, 12.0, 15.0);
Measured_Hdd_Single_Triangle : constant D.U.Measured_Result :=
  D.Hdd_Single_Triangle
    ((2.0, 0.2), (12.0, 0.2), (15.0, 0.1));

Plain_Cdd_Single_Triangle    : constant D.Result := D.Cdd_Single_Triangle (2.0, 12.0, 10.0);
Measured_Cdd_Single_Triangle : constant D.U.Measured_Result :=
  D.Cdd_Single_Triangle
    ((2.0, 0.2), (12.0, 0.2), (10.0, 0.1));

Plain_Hdd_Double_Triangle    : constant D.Result := D.Hdd_Double_Triangle (2.0, 12.0, 3.0, 15.0);
Measured_Hdd_Double_Triangle : constant D.U.Measured_Result :=
  D.Hdd_Double_Triangle
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (15.0, 0.1));

Plain_Cdd_Double_Triangle    : constant D.Result := D.Cdd_Double_Triangle (2.0, 12.0, 3.0, 10.0);
Measured_Cdd_Double_Triangle : constant D.U.Measured_Result :=
  D.Cdd_Double_Triangle
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (10.0, 0.1));
```

For the sine degree days:

```ada
package S renames Ricemath_Energy_Basic.F64_Sine_Series.Sine;

Plain_Hdd_Single_Sine    : constant S.Result := S.Hdd_Single_Sine (2.0, 12.0, 8.0);
Measured_Hdd_Single_Sine : constant S.U.Measured_Result :=
  S.Hdd_Single_Sine
    ((2.0, 0.2), (12.0, 0.2), (8.0, 0.1));

Plain_Cdd_Single_Sine    : constant S.Result := S.Cdd_Single_Sine (2.0, 12.0, 8.0);
Measured_Cdd_Single_Sine : constant S.U.Measured_Result :=
  S.Cdd_Single_Sine
    ((2.0, 0.2), (12.0, 0.2), (8.0, 0.1));

Plain_Hdd_Double_Sine    : constant S.Result := S.Hdd_Double_Sine (2.0, 12.0, 3.0, 8.0);
Measured_Hdd_Double_Sine : constant S.U.Measured_Result :=
  S.Hdd_Double_Sine
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (8.0, 0.1));

Plain_Cdd_Double_Sine    : constant S.Result := S.Cdd_Double_Sine (2.0, 12.0, 3.0, 8.0);
Measured_Cdd_Double_Sine : constant S.U.Measured_Result :=
  S.Cdd_Double_Sine
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (8.0, 0.1));

Plain_Cdd_Single_Sine_Horizontal    : constant S.Result := S.Cdd_Single_Sine_Horizontal (2.0, 12.0, 4.0, 9.0);
Measured_Cdd_Single_Sine_Horizontal : constant S.U.Measured_Result :=
  S.Cdd_Single_Sine_Horizontal
    ((2.0, 0.2), (12.0, 0.2), (4.0, 0.1), (9.0, 0.1));

Plain_Cdd_Single_Sine_Vertical    : constant S.Result := S.Cdd_Single_Sine_Vertical (2.0, 12.0, 4.0, 9.0);
Measured_Cdd_Single_Sine_Vertical : constant S.U.Measured_Result :=
  S.Cdd_Single_Sine_Vertical
    ((2.0, 0.2), (12.0, 0.2), (4.0, 0.1), (9.0, 0.1));

Plain_Cdd_Double_Sine_Horizontal    : constant S.Result := S.Cdd_Double_Sine_Horizontal (2.0, 12.0, 3.0, 4.0, 9.0);
Measured_Cdd_Double_Sine_Horizontal : constant S.U.Measured_Result :=
  S.Cdd_Double_Sine_Horizontal
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (4.0, 0.1), (9.0, 0.1));

Plain_Cdd_Double_Sine_Vertical    : constant S.Result := S.Cdd_Double_Sine_Vertical (2.0, 12.0, 3.0, 4.0, 9.0);
Measured_Cdd_Double_Sine_Vertical : constant S.U.Measured_Result :=
  S.Cdd_Double_Sine_Vertical
    ((2.0, 0.2), (12.0, 0.2), (3.0, 0.2), (4.0, 0.1), (9.0, 0.1));
```

For the monthly degree days:

```ada
package M renames Ricemath_Energy_Basic.F64_Infil_Monthly.Monthly;

Plain_Hdd_Monthly_Erbs    : constant M.Result := M.Hdd_Monthly_Erbs (10.0, 3.0, 15.0, 30.0);
Measured_Hdd_Monthly_Erbs : constant M.U.Measured_Result :=
  M.Hdd_Monthly_Erbs
    ((10.0, 0.1), (3.0, 0.1), (15.0, 0.1), (30.0, 0.0));

Plain_Cdd_Monthly_Erbs    : constant M.Result := M.Cdd_Monthly_Erbs (20.0, 3.0, 15.0, 30.0);
Measured_Cdd_Monthly_Erbs : constant M.U.Measured_Result :=
  M.Cdd_Monthly_Erbs
    ((20.0, 0.1), (3.0, 0.1), (15.0, 0.1), (30.0, 0.0));

Plain_Hdd_Monthly_Hitchin    : constant M.Result := M.Hdd_Monthly_Hitchin (10.0, 15.0, 0.4, 30.0);
Measured_Hdd_Monthly_Hitchin : constant M.U.Measured_Result :=
  M.Hdd_Monthly_Hitchin
    ((10.0, 0.1), (15.0, 0.1), (0.4, 0.01), (30.0, 0.0));

Plain_Cdd_Monthly_Hitchin    : constant M.Result := M.Cdd_Monthly_Hitchin (20.0, 15.0, 0.4, 30.0);
Measured_Cdd_Monthly_Hitchin : constant M.U.Measured_Result :=
  M.Cdd_Monthly_Hitchin
    ((20.0, 0.1), (15.0, 0.1), (0.4, 0.01), (30.0, 0.0));
```

### Exact

**In plain words:** Makes a `Measured` with no uncertainty from one number.

**Ada call:** `Generic_Uncertain.Exact` (use the `U` package of an `F64_` or `F32_` package; for example `F64_Balance.U`).

**Units and errors:** The units are those of the number. It cannot fail.

**Example:**

```ada
M : constant F64_Balance.U.Measured := F64_Balance.U.Exact (21.0);
```

### Checked_Value

**In plain words:** Reads the value of a measured result and raises `Unavailable_Value` when the note says the value is unavailable.

**Ada call:** `Generic_Uncertain.Checked_Value`

**Units and errors:** The unit is that of the function. Errors: raises `Ricemath_Energy_Basic.Notes.Unavailable_Value`.

**Example:**

```ada
V : constant Long_Float := F64_Balance.U.Checked_Value (R);
```

### Checked_Std_Dev

**In plain words:** Reads the standard deviation of a measured result and raises `Unavailable_Value` when the note says it is unavailable.

**Ada call:** `Generic_Uncertain.Checked_Std_Dev`

**Units and errors:** The unit is that of the function. Errors: raises `Ricemath_Energy_Basic.Notes.Unavailable_Value`.

**Example:**

```ada
S : constant Long_Float := F64_Balance.U.Checked_Std_Dev (R);
```

### Propagate

**In plain words:** The shared step of the measured calls. It takes the plain result, the complete gradient and the deviations, checks the deviations, and builds the result with the correlated variance and the near-limit note. Most users call a measured function instead.

**Ada call:** `Generic_Uncertain.Propagate`

**Units and errors:** Units are those of the function. Errors: `Invalid_Input` naming `std_dev` or `corr`; `No_Value` when the uncertainty is not finite; a plain error is passed on.

**Example:**

```ada
R : constant F64_Balance.U.Measured_Result := F64_Balance.U.Propagate
  (Nominal, Plain.Error, Values, Std_Devs, Grad, F64_Balance.U.No_Corr,
   Limits, Names);
```

## Functions

Each section has the plain words of the function, the Ada call, the types, the units, the limits, the result, the errors and an example. The example shows the call. Its numbers are only samples.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

### Balance_Point

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.

**Ada call:** `Generic_Balance.Balance_Point` (use `F64_Balance.Balance_Point` for Long_Float; use the `F32_` package for Float).

```ada
function Balance_Point (T_Set, Gains, Ua : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: t_set - gains / ua. Units: t_set and the result in one temperature unit, gains in W, ua in W/K. Errors: Invalid_Input "t_set" or "gains" (not finite), "ua" (not finite and greater than 0), in argument order; No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Balance.Result := F64_Balance.Balance_Point
  (T_Set => 21.0, Gains => 500.0, Ua => 250.0);
```

### Degree_Day_Energy

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.

**Ada call:** `Generic_Balance.Degree_Day_Energy` (use `F64_Balance.Degree_Day_Energy` for Long_Float; use the `F32_` package for Float).

```ada
function Degree_Day_Energy (Ua, Degree_Days, Efficiency : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: 24 * ua * degree_days / efficiency. Units: ua in W/K, degree_days in kelvin days, the result in Wh. Errors: Invalid_Input "ua" or "degree_days" (not finite and at least 0), "efficiency" (not finite and greater than 0), in argument order; No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Balance.Result := F64_Balance.Degree_Day_Energy
  (Ua => 250.0, Degree_Days => 9.5, Efficiency => 0.9);
```

### Ua_From_Energy

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.

**Ada call:** `Generic_Balance.Ua_From_Energy` (use `F64_Balance.Ua_From_Energy` for Long_Float; use the `F32_` package for Float).

```ada
function Ua_From_Energy (Energy, Degree_Days, Efficiency : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: energy * efficiency / (24 * degree_days). Units: energy in Wh, degree_days in kelvin days, the result in W/K. Errors: Invalid_Input "energy" (not finite and at least 0), "degree_days" or "efficiency" (not finite and greater than 0), in argument order; No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Balance.Result := F64_Balance.Ua_From_Energy
  (Energy => 63000.0, Degree_Days => 9.5, Efficiency => 0.9);
```

### Hdd_Mean

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Ada call:** `Generic_Daily.Hdd_Mean` (use `F64_Daily_Fit.Daily.Hdd_Mean` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Mean (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Checks: finite t_min and t_max, t_max >= t_min, then (double only) finite t_min_next <= t_max, then finite base. Invalid_Input names the first bad input. No_Value: overflow. Units: degree days. max(base - (0.5*t_min + 0.5*t_max), 0); degree days; errors above.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Hdd_Mean
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Cdd_Mean

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Ada call:** `Generic_Daily.Cdd_Mean` (use `F64_Daily_Fit.Daily.Cdd_Mean` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Mean (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> max((0.5*t_min + 0.5*t_max) - base, 0); degree days; errors above.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Cdd_Mean
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Hdd_Met_Office

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Ada call:** `Generic_Daily.Hdd_Met_Office` (use `F64_Daily_Fit.Daily.Hdd_Met_Office` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> base-mean, (base-t_min)/2-(t_max-base)/4, (base-t_min)/4, or 0 as t_max <= base, mean <= base, t_min < base, or else.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Hdd_Met_Office
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Cdd_Met_Office

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Ada call:** `Generic_Daily.Cdd_Met_Office` (use `F64_Daily_Fit.Daily.Cdd_Met_Office` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Met_Office (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> mean-base, (t_max-base)/2-(base-t_min)/4, (t_max-base)/4, or 0 as t_min >= base, mean >= base, t_max > base, or else.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Cdd_Met_Office
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Hdd_Single_Triangle

**Ada call:** `Generic_Daily.Hdd_Single_Triangle` (use `F64_Daily_Fit.Daily.Hdd_Single_Triangle` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Interior: (base-t_min)^2/(2*(t_max-t_min)); outside: heating mean.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Hdd_Single_Triangle
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Cdd_Single_Triangle

**Ada call:** `Generic_Daily.Cdd_Single_Triangle` (use `F64_Daily_Fit.Daily.Cdd_Single_Triangle` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Single_Triangle (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Interior: (t_max-base)^2/(2*(t_max-t_min)); outside: cooling mean.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Cdd_Single_Triangle
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Hdd_Double_Triangle

**Ada call:** `Generic_Daily.Hdd_Double_Triangle` (use `F64_Daily_Fit.Daily.Hdd_Double_Triangle` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Double_Triangle (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Half the sum of heating triangles for each minimum and t_max.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Hdd_Double_Triangle
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5);
```

### Cdd_Double_Triangle

**Ada call:** `Generic_Daily.Cdd_Double_Triangle` (use `F64_Daily_Fit.Daily.Cdd_Double_Triangle` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Double_Triangle (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Half the sum of cooling triangles for each minimum and t_max.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Daily.Result := F64_Daily_Fit.Daily.Cdd_Double_Triangle
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5);
```

### Power_Law_Fit

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.

**Ada call:** `Generic_Fit.Power_Law_Fit` (use `F64_Daily_Fit.Fit.Power_Law_Fit` for Long_Float; use the `F32_` package for Float).

```ada
function Power_Law_Fit (Dp, Q : Real_Array) return Fit_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> q=c*dp^n: n=Sxy/Sxx, c=exp(my-n*mx), r2=min(Sxy^2/(Sxx*Syy),1). x=ln(dp), y=ln(q); r2=1 for constant y. Units: c is flow/pressure^n; n and r2 are dimensionless. Invalid_Input: dp needs two points, q needs matching length, then all dp and all q must be finite positive. No_Value: all dp are equal, or overflow. Checks run in this order.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Fit.Fit_Result := F64_Daily_Fit.Fit.Power_Law_Fit
  (Dp => [1.0, 2.0, 4.0, 8.0], Q => [0.02, 0.03, 0.05, 0.08]);
```

### Degree_Day_Regression

**Ada call:** `Generic_Fit.Degree_Day_Regression` (use `F64_Daily_Fit.Fit.Degree_Day_Regression` for Long_Float; use the `F32_` package for Float).

```ada
function Degree_Day_Regression (T_Mean, Energy : Real_Array; Base : Real; Kind : Degree_Day_Kind) return Vector_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> energy=a+b*x, x=max(base-t,0) for heating, max(t-base,0) for cooling. b=Sxy/Sxx, a=my-b*mx; r2 as above. Units: energy, energy/degree, 1. Invalid_Input: t_mean needs three points, energy needs matching length, all t_mean, all energy, then base must be finite, in this order. No_Value: degrees have no spread, or overflow.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Fit.Vector_Result := F64_Daily_Fit.Fit.Degree_Day_Regression
  (T_Mean => [0.0, 5.0, 10.0, 15.0], Energy => [9000.0, 6500.0, 4200.0, 1800.0], Base => 15.5, Kind => Heating);
```

### Variable_Base_Fit

**Ada call:** `Generic_Fit.Variable_Base_Fit` (use `F64_Daily_Fit.Fit.Variable_Base_Fit` for Long_Float; use the `F32_` package for Float).

```ada
function Variable_Base_Fit (T_Mean, Energy : Real_Array; Kind : Degree_Day_Kind; Base_Lo, Base_Hi : Real; Steps : Natural) return Vector_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Maximize regression r2 over steps+1 grid bases, then 60 golden steps. Returns base, intercept, slope, r2; units: temperature, energy, energy/degree, 1. Checks series, finite base_lo, finite base_hi, base_hi > base_lo, steps >= 2, in order. Invalid_Input names the first failure. No_Value: no base has spread, no degrees spread, or overflow. The first best grid base wins a tie.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Daily_Fit.Fit.Vector_Result := F64_Daily_Fit.Fit.Variable_Base_Fit
  (T_Mean => [0.0, 5.0, 10.0, 15.0], Energy => [9000.0, 6500.0, 4200.0, 1800.0], Kind => Heating, Base_Lo => 10.0, Base_Hi => 20.0, Steps => 20);
```

### Sherman_Grimsrud_Flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.

**Ada call:** `Generic_Infiltration.Sherman_Grimsrud_Flow` (use `F64_Infil_Monthly.Infiltration.Sherman_Grimsrud_Flow` for Long_Float; use the `F32_` package for Float).

```ada
function Sherman_Grimsrud_Flow (Ela, Dt, Wind, C_Stack, C_Wind : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> ela*sqrt(c_stack*|dt| + c_wind*wind^2); flow units follow ela. Invalid_Input: ela, dt, wind, c_stack, c_wind in order. No_Value: the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Sherman_Grimsrud_Flow
  (Ela => 0.05, Dt => 20.0, Wind => 4.0, C_Stack => 0.0002, C_Wind => 0.0003);
```

### Enhanced_Flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.

**Ada call:** `Generic_Infiltration.Enhanced_Flow` (use `F64_Infil_Monthly.Infiltration.Enhanced_Flow` for Long_Float; use the `F32_` package for Float).

```ada
function Enhanced_Flow (C, N, Dt, Wind, C_Stack, C_Wind, Shelter : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> sqrt(qs^2 + qw^2), qs = c*c_stack*|dt|^n, qw = c*c_wind*(shelter*wind)^(2n). Invalid_Input: c, n (0 < n <= 1), dt, wind, c_stack, c_wind, shelter. No_Value: not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Enhanced_Flow
  (C => 0.02, N => 0.65, Dt => 20.0, Wind => 4.0, C_Stack => 0.0002, C_Wind => 0.0003, Shelter => 0.8);
```

### Air_Changes_Per_Hour

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.

**Ada call:** `Generic_Infiltration.Air_Changes_Per_Hour` (use `F64_Infil_Monthly.Infiltration.Air_Changes_Per_Hour` for Long_Float; use the `F32_` package for Float).

```ada
function Air_Changes_Per_Hour (Flow, Volume : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> 3600*flow/volume; 1/h for flow in m3/s and volume in m3. Invalid_Input: flow, volume. No_Value: not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Air_Changes_Per_Hour
  (Flow => 0.05, Volume => 300.0);
```

### Ach_From_Decay

**Ada call:** `Generic_Infiltration.Ach_From_Decay` (use `F64_Infil_Monthly.Infiltration.Ach_From_Decay` for Long_Float; use the `F32_` package for Float).

```ada
function Ach_From_Decay (C0, C1, C_Out, Dt : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> ln_1p((c0-c1)/(c1-c_out))/dt; 1/time unit of dt. Invalid_Input: c0, c1, c_out, dt, then c0 and c1 must exceed c_out. No_Value: not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Ach_From_Decay
  (C0 => 1200.0, C1 => 800.0, C_Out => 420.0, Dt => 20.0);
```

### Ach_From_Decay_Series

**Ada call:** `Generic_Infiltration.Ach_From_Decay_Series` (use `F64_Infil_Monthly.Infiltration.Ach_From_Decay_Series` for Long_Float; use the `F32_` package for Float).

```ada
function Ach_From_Decay_Series (Times, Conc : Real_Array; C_Out : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Minus the slope of ln(conc-c_out) against time (centred sums). Invalid_Input: times (2 points), conc (same length), finite times, conc, c_out, conc > c_out, times not all equal. No_Value: not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Ach_From_Decay_Series
  (Times => [0.0, 1800.0, 3600.0], Conc => [1200.0, 900.0, 700.0], C_Out => 420.0);
```

### Ach_From_Constant_Injection

**Ada call:** `Generic_Infiltration.Ach_From_Constant_Injection` (use `F64_Infil_Monthly.Infiltration.Ach_From_Constant_Injection` for Long_Float; use the `F32_` package for Float).

```ada
function Ach_From_Constant_Injection (Rate, Conc, C_Out, Volume : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> rate/((conc-c_out)*volume). Invalid_Input: rate, conc, c_out, volume, then conc must exceed c_out. No_Value: not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Infiltration.Result := F64_Infil_Monthly.Infiltration.Ach_From_Constant_Injection
  (Rate => 0.001, Conc => 800.0, C_Out => 420.0, Volume => 300.0);
```

### Hdd_Monthly_Erbs

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**Ada call:** `Generic_Monthly.Hdd_Monthly_Erbs` (use `F64_Infil_Monthly.Monthly.Hdd_Monthly_Erbs` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> sigma*days*sqrt(days)*(h+x or x), h=(base-t_mean)/(sigma*sqrt(days)), x=ln_1p(exp(-3.396|h|))/3.396. Invalid_Input: t_mean, sigma, base, days in order. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Monthly.Result := F64_Infil_Monthly.Monthly.Hdd_Monthly_Erbs
  (T_Mean => 5.0, Sigma => 3.0, Base => 15.5, Days => 31.0);
```

### Cdd_Monthly_Erbs

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**Ada call:** `Generic_Monthly.Cdd_Monthly_Erbs` (use `F64_Infil_Monthly.Monthly.Cdd_Monthly_Erbs` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Monthly_Erbs (T_Mean, Sigma, Base, Days : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Same form with h=(t_mean-base)/(sigma*sqrt(days)); errors as above.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Monthly.Result := F64_Infil_Monthly.Monthly.Cdd_Monthly_Erbs
  (T_Mean => 5.0, Sigma => 3.0, Base => 15.5, Days => 31.0);
```

### Hdd_Monthly_Hitchin

**Ada call:** `Generic_Monthly.Hdd_Monthly_Hitchin` (use `F64_Infil_Monthly.Monthly.Hdd_Monthly_Hitchin` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> days*x/(1-exp(-k*x)), x=base-t_mean; days/k at zero. Invalid_Input: t_mean, base, k, days in order. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Monthly.Result := F64_Infil_Monthly.Monthly.Hdd_Monthly_Hitchin
  (T_Mean => 5.0, Base => 15.5, K => 0.2, Days => 31.0);
```

### Cdd_Monthly_Hitchin

**Ada call:** `Generic_Monthly.Cdd_Monthly_Hitchin` (use `F64_Infil_Monthly.Monthly.Cdd_Monthly_Hitchin` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Monthly_Hitchin (T_Mean, Base, K, Days : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Same with x=t_mean-base; errors as above.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Monthly.Result := F64_Infil_Monthly.Monthly.Cdd_Monthly_Hitchin
  (T_Mean => 5.0, Base => 15.5, K => 0.2, Days => 31.0);
```

### Degree_Days_Hitchin_Months

**Ada call:** `Generic_Monthly.Degree_Days_Hitchin_Months` (use `F64_Infil_Monthly.Monthly.Degree_Days_Hitchin_Months` for Long_Float; use the `F32_` package for Float).

```ada
function Degree_Days_Hitchin_Months (Months : Month_Array; Base, K : Real; Kind : Degree_Day_Kind) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Left to right sum of Hitchin values. Invalid_Input: months (not empty), then monthly arguments in order. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Infil_Monthly.Monthly.Result := F64_Infil_Monthly.Monthly.Degree_Days_Hitchin_Months
  (Months => [(T_Mean => 2.0, Days => 31.0), (T_Mean => 4.0, Days => 28.0)], Base => 15.5, K => 0.2, Kind => Heating);
```

### Stack_Pressure

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.

**Ada call:** `Generic_Power_Law.Stack_Pressure` (use `F64_Power_Law.Power_Law.Stack_Pressure` for Long_Float; use the `F32_` package for Float).

```ada
function Stack_Pressure (Rho_Out, G, Height, T_In, T_Out : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> rho_out*g*height*((t_in-t_out)/t_in); Pa for kg/m3, m/s2, m, K. Invalid_Input: rho_out, g, height, t_in, t_out. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Stack_Pressure
  (Rho_Out => 1.3, G => 9.81, Height => 6.0, T_In => 21.0, T_Out => 0.0);
```

### Wind_Pressure

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.

**Ada call:** `Generic_Power_Law.Wind_Pressure` (use `F64_Power_Law.Power_Law.Wind_Pressure` for Long_Float; use the `F32_` package for Float).

```ada
function Wind_Pressure (Rho, Cp, Speed : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> 0.5*rho*cp*speed^2; Pa for kg/m3 and m/s. Invalid_Input: rho, cp, speed. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Wind_Pressure
  (Rho => 1.2, Cp => 0.6, Speed => 5.0);
```

### Wind_Speed_Power_Law

**Ada call:** `Generic_Power_Law.Wind_Speed_Power_Law` (use `F64_Power_Law.Power_Law.Wind_Speed_Power_Law` for Long_Float; use the `F32_` package for Float).

```ada
function Wind_Speed_Power_Law (Speed_Ref, Z_Ref, Z, Alpha : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> speed_ref*(z/z_ref)^alpha; units of speed_ref. Invalid_Input: speed_ref, z_ref, z, alpha. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Wind_Speed_Power_Law
  (Speed_Ref => 5.0, Z_Ref => 10.0, Z => 20.0, Alpha => 0.22);
```

### Wind_Speed_Log_Law

**Ada call:** `Generic_Power_Law.Wind_Speed_Log_Law` (use `F64_Power_Law.Power_Law.Wind_Speed_Log_Law` for Long_Float; use the `F32_` package for Float).

```ada
function Wind_Speed_Log_Law (Speed_Ref, Z_Ref, Z, Z0 : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> speed_ref*ln(z/z0)/ln(z_ref/z0); units of speed_ref. Invalid_Input: speed_ref, z_ref, z, z0, then z0 below z and z_ref. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Wind_Speed_Log_Law
  (Speed_Ref => 5.0, Z_Ref => 10.0, Z => 20.0, Z0 => 0.1);
```

### Wind_Speed_Site

**Ada call:** `Generic_Power_Law.Wind_Speed_Site` (use `F64_Power_Law.Power_Law.Wind_Speed_Site` for Long_Float; use the `F32_` package for Float).

```ada
function Wind_Speed_Site (Speed_Met, Z_Met, Alpha_Met, Delta_Met, Z, Alpha, Delta_Site : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> speed_met*(delta_met/z_met)^alpha_met*(z/delta)^alpha. Invalid_Input: speed_met, z_met, alpha_met, delta_met, z, alpha, delta. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Wind_Speed_Site
  (Speed_Met => 5.0, Z_Met => 10.0, Alpha_Met => 0.14, Delta_Met => 270.0, Z => 20.0, Alpha => 0.22, Delta_Site => 370.0);
```

### Wind_Pressure_At_Height

**Ada call:** `Generic_Power_Law.Wind_Pressure_At_Height` (use `F64_Power_Law.Power_Law.Wind_Pressure_At_Height` for Long_Float; use the `F32_` package for Float).

```ada
function Wind_Pressure_At_Height (Rho, Cp, Speed_Ref, Z_Ref, Z, Alpha : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> 0.5*rho*cp*speed^2 with the power-law speed at z; Pa for SI. Invalid_Input: rho, cp, speed_ref, z_ref, z, alpha. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Wind_Pressure_At_Height
  (Rho => 1.2, Cp => 0.6, Speed_Ref => 5.0, Z_Ref => 10.0, Z => 20.0, Alpha => 0.22);
```

### Power_Law_Flow

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.

**Ada call:** `Generic_Power_Law.Power_Law_Flow` (use `F64_Power_Law.Power_Law.Power_Law_Flow` for Long_Float; use the `F32_` package for Float).

```ada
function Power_Law_Flow (C, N, Dp : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> sign(dp)*c*|dp|^n; units of c times pressure^n. Invalid_Input: c, n (0 < n <= 1), dp. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Power_Law_Flow
  (C => 0.02, N => 0.65, Dp => 4.0);
```

### Neutral_Level

**In plain words:** Finds the height where the pressure inside equals the pressure outside. Give it the heights and flow laws of the openings in one zone.

**Ada call:** `Generic_Power_Law.Neutral_Level` (use `F64_Power_Law.Power_Law.Neutral_Level` for Long_Float; use `F32_Power_Law.Power_Law.Neutral_Level` for Float).

```ada
function Neutral_Level
  (Leaks : Leak_Array; Rho_Out, G, T_In, T_Out : Real) return Result;
```

**Inputs:** `Leaks` is a nonempty `Leak_Array` of records `(Z, C, N)`. `Z` is a finite height in m. `C` is a finite flow coefficient, at least 0, in m³/s/Paⁿ. `N` is finite, greater than 0 and at most 1. `Rho_Out` is density in kg/m³, `G` is gravity in m/s², and `T_In` and `T_Out` are absolute temperatures in K. These four inputs must be finite and greater than 0. Use one density for the volume balance.

**Errors:** `Invalid_Input` names `leaks` if empty, then `z`, `c`, or `n` in opening order, then `rho_out`, `g`, `t_in`, or `t_out`. `No_Value` means equal temperatures, equal heights, no active opening, or arithmetic overflow.

**Result:** The neutral height in m, in `Result.Value`. Check `Result.Error.Kind` before using it. The method bisects between the lowest and highest opening for at most 200 steps. It stops at a width of `4 * epsilon * (abs lowest + abs highest)` and returns the midpoint.

**Example:** Two equal openings at 0 m and 4 m give a neutral height of 2 m. The tests check this example for both float types.

```ada
package P renames Ricemath_Energy_Basic.F64_Power_Law.Power_Law;
Leaks : constant P.Leak_Array := [(0.0, 1.0, 1.0), (4.0, 1.0, 1.0)];
R : constant P.Result := P.Neutral_Level (Leaks, 1.0, 1.0, 2.0, 1.0);
--  R.Error.Kind = Ok; R.Value = 2.0 within rounding error.
```

### Stack_Flows

**In plain words:** Finds the air flow through each opening from the stack effect. It also gives the total air flow into the zone.

**Ada call:** `Generic_Power_Law.Stack_Flows` (use `F64_Power_Law.Power_Law.Stack_Flows` for Long_Float; use `F32_Power_Law.Power_Law.Stack_Flows` for Float).

```ada
function Stack_Flows
  (Leaks : Leak_Array; Rho_Out, G, T_In, T_Out : Real;
   Out_Flows : in out Real_Array) return Result;
```

**Inputs:** `Leaks` is a nonempty `Leak_Array` of records `(Z, C, N)`. `Z` is a finite height in m. `C` is a finite flow coefficient, at least 0, in m³/s/Paⁿ. `N` is finite, greater than 0 and at most 1. `Rho_Out` is density in kg/m³, `G` is gravity in m/s², and `T_In` and `T_Out` are absolute temperatures in K. These four inputs must be finite and greater than 0. Use one density for the volume balance.

**Errors:** `Invalid_Input` names `leaks` if empty, then `z`, `c`, or `n` in opening order, then `rho_out`, `g`, `t_in`, or `t_out`. `No_Value` means equal temperatures, equal heights, no active opening, or arithmetic overflow.

`Out_Flows` is caller storage with at least one slot per opening. Inputs are checked before its length. A short array gives `Invalid_Input` named `out`. Invalid inputs and a failed neutral-height solve write no flows. An arithmetic failure while writing may leave a written prefix.

**Result:** `Result.Value` is total inflow in m³/s as a positive magnitude. The first `Leaks'Length` slots of `Out_Flows` hold flows in opening order, positive outward and negative inward. Extra slots keep their values. Both arrays may start at any positive index.

**Example:** The same two openings give flows of -1 and 1 m³/s, and total inflow of 1 m³/s. The tests check these outputs for both float types.

```ada
package P renames Ricemath_Energy_Basic.F64_Power_Law.Power_Law;
Leaks : constant P.Leak_Array := [(0.0, 1.0, 1.0), (4.0, 1.0, 1.0)];
Flows : P.Real_Array (1 .. 2) := [others => 0.0];
R : constant P.Result := P.Stack_Flows (Leaks, 1.0, 1.0, 2.0, 1.0, Flows);
--  R.Error.Kind = Ok; R.Value = 1.0; Flows = [-1.0, 1.0], within rounding error.
```

### Leakage_Area

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.

**Ada call:** `Generic_Power_Law.Leakage_Area` (use `F64_Power_Law.Power_Law.Leakage_Area` for Long_Float; use the `F32_` package for Float).

```ada
function Leakage_Area (C, N, Dp_Ref, Rho, Cd : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> c*dp_ref^n*sqrt(rho/(2*dp_ref))/cd; m2 for SI. Invalid_Input: c, n, dp_ref, rho, cd. No_Value: overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Leakage_Area
  (C => 0.02, N => 0.65, Dp_Ref => 4.0, Rho => 1.2, Cd => 0.61);
```

### Superpose_Flows

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.

**Ada call:** `Generic_Power_Law.Superpose_Flows` (use `F64_Power_Law.Power_Law.Superpose_Flows` for Long_Float; use the `F32_` package for Float).

```ada
function Superpose_Flows (Q_Stack, Q_Wind, N, B : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> (qs^(1/n)+qw^(1/n)+b*(qs*qw)^(1/(2n)))^n; units of the flows. Invalid_Input: q_stack, q_wind, n, b. No_Value: negative sum, overflow.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Power_Law.Power_Law.Result := F64_Power_Law.Power_Law.Superpose_Flows
  (Q_Stack => 0.03, Q_Wind => 0.04, N => 0.65, B => 0.0);
```

### Rc1_Time_Constant

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.

**Ada call:** `Generic_Rc1.Time_Constant` (use `F64_Rc.One.Time_Constant` for Long_Float; use the `F32_` package for Float).

```ada
function Time_Constant (R, C : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: r * c. Units: r in K/W, c in J/K, the result in s. Errors: Invalid_Input "r" or "c" (not finite and greater than 0); No_Value when the product is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Rc.One.Result := F64_Rc.One.Time_Constant
  (R => 0.005, C => 0.02);
```

### Rc1_Steady

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.

**Ada call:** `Generic_Rc1.Steady` (use `F64_Rc.One.Steady` for Long_Float; use the `F32_` package for Float).

```ada
function Steady (R, T_Out, Q : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: t_out + r * q. Units: r in K/W, t_out in degrees Celsius, q in W, the result in degrees Celsius. Errors: Invalid_Input "r" (not finite and greater than 0), "t_out" or "q" (not finite), in argument order; No_Value when not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Rc.One.Result := F64_Rc.One.Steady
  (R => 0.005, T_Out => 0.0, Q => 1000.0);
```

### Rc1_Step

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.

**Ada call:** `Generic_Rc1.Step` (use `F64_Rc.One.Step` for Long_Float; use the `F32_` package for Float).

```ada
function Step (R, C, Dt, T0, T_Out, Q : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: t0 + (t_ss - t0) * (-exp_m1 (-dt / (r c))) with t_ss = t_out + r q. Units: dt in s, others as in Steady. Errors: Invalid_Input "r", "c" (not finite and greater than 0), "dt" (not finite and at least 0), "t0", "t_out", "q" (not finite), in argument order; No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Rc.One.Result := F64_Rc.One.Step
  (R => 0.005, C => 0.02, Dt => 20.0, T0 => 18.0, T_Out => 0.0, Q => 1000.0);
```

### Rc1_Heat_For_Setpoint

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.

**Ada call:** `Generic_Rc1.Heat_For_Setpoint` (use `F64_Rc.One.Heat_For_Setpoint` for Long_Float; use the `F32_` package for Float).

```ada
function Heat_For_Setpoint (R, C, Dt, T0, T_Out, T_Set : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: q = (t_ss - t_out) / r with t_ss = t0 + (t_set - t0) / (-exp_m1 (-dt / (r c))). Units: q in W. Errors: as Step, but "dt" must be greater than 0 and "t_set" replaces "q"; No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Rc.One.Result := F64_Rc.One.Heat_For_Setpoint
  (R => 0.005, C => 0.02, Dt => 20.0, T0 => 18.0, T_Out => 0.0, T_Set => 21.0);
```

### Two_Node_Steady

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Ada call:** `Generic_Rc2.Steady` (use `F64_Rc.Two.Steady` for Long_Float; use the `F32_` package for Float).

```ada
function Steady (Net : K.Two_Node; T_Out, Q_Air, Q_Mass : Real) return Pair_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: t_out + (A q) / det with det = g_ao g_am + g_ao g_mo + g_am g_mo. Units: c in J/K, g in W/K, t_out in degrees Celsius, q in W. Values (1) is air, Values (2) is mass. Errors: Invalid_Input "c_air", "c_mass" (not finite and greater than 0), "g_air_out", "g_air_mass", "g_mass_out" (not finite and at least 0), "t_out", "q_air", "q_mass" (not finite), in this order; No_Value when det is not above 0 or a result is not finite.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
Net : constant F64_Rc.Two.K.Two_Node :=
  (C_Air => 2.0e5, C_Mass => 3.0e6, G_Air_Out => 50.0, G_Air_Mass => 400.0, G_Mass_Out => 20.0);
R : constant F64_Rc.Two.Pair_Result := F64_Rc.Two.Steady
  (Net => Net, T_Out => 0.0, Q_Air => 500.0, Q_Mass => 200.0);
```

### Two_Node_Time_Constants

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Ada call:** `Generic_Rc2.Time_Constants` (use `F64_Rc.Two.Time_Constants` for Long_Float; use the `F32_` package for Float).

```ada
function Time_Constants (Net : K.Two_Node) return Pair_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: long = -fast c_air c_mass / det; short = -1 / fast, where fast is the faster eigenvalue of the rate matrix. Units: s. Values (1) is long, Values (2) is short. Errors: as Steady for the network; No_Value when det is not above 0 or a result is not finite.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
Net : constant F64_Rc.Two.K.Two_Node :=
  (C_Air => 2.0e5, C_Mass => 3.0e6, G_Air_Out => 50.0, G_Air_Mass => 400.0, G_Mass_Out => 20.0);
R : constant F64_Rc.Two.Pair_Result := F64_Rc.Two.Time_Constants
  (Net => Net);
```

### Two_Node_Step

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Ada call:** `Generic_Rc2.Step` (use `F64_Rc.Two.Step` for Long_Float; use the `F32_` package for Float).

```ada
function Step (Net : K.Two_Node; Dt : Real; State : Pair; T_Out, Q_Air, Q_Mass : Real) return Pair_Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: the exact step of the two-node model over dt with constant inputs, from the steady temperatures and two exponentials. Units: dt in s, State (1) air and State (2) mass in degrees Celsius. Errors: as Steady for the network, then "dt" (not finite and at least 0), "state" (not finite, air then mass), "t_out", "q_air", "q_mass"; No_Value when det is not above 0 or a result is not finite.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
Net : constant F64_Rc.Two.K.Two_Node :=
  (C_Air => 2.0e5, C_Mass => 3.0e6, G_Air_Out => 50.0, G_Air_Mass => 400.0, G_Mass_Out => 20.0);
R : constant F64_Rc.Two.Pair_Result := F64_Rc.Two.Step
  (Net => Net, Dt => 20.0, State => [18.0, 17.0], T_Out => 0.0, Q_Air => 500.0, Q_Mass => 200.0);
```

### Hdd_Hourly

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**Ada call:** `Generic_Series.Hdd_Hourly` (use `F64_Sine_Series.Series.Hdd_Hourly` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Hourly (Temps : Real_Array; Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: sum of max (base - t, 0) over the temps, left to right, divided by 24. Units: temps and base in one unit, the result in degree days. Errors: Invalid_Input "temps" (empty or not finite), "base" (not finite); No_Value when the result is not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Series.Result := F64_Sine_Series.Series.Hdd_Hourly
  (Temps => [3.0, 5.0, 8.0, 12.0], Base => 15.5);
```

### Cdd_Hourly

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**Ada call:** `Generic_Series.Cdd_Hourly` (use `F64_Sine_Series.Series.Cdd_Hourly` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Hourly (Temps : Real_Array; Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: sum of max (t - base, 0) over the temps, divided by 24. Units and errors: as Hdd_Hourly.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Series.Result := F64_Sine_Series.Series.Cdd_Hourly
  (Temps => [3.0, 5.0, 8.0, 12.0], Base => 15.5);
```

### Degree_Day_Sum

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.

**Ada call:** `Generic_Series.Degree_Day_Sum` (use `F64_Sine_Series.Series.Degree_Day_Sum` for Long_Float; use the `F32_` package for Float).

```ada
function Degree_Day_Sum (Days : Day_Array; Base : Real; Kind : Degree_Day_Kind; Method : Daily_Method) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: the sum over the days of the daily function of the kind and the method (Mean, Met_Office or Single_Sine). Units: degree days. Errors: Invalid_Input "days" (empty), then the error of the first failing day (its name is the daily input name); No_Value.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Series.Result := F64_Sine_Series.Series.Degree_Day_Sum
  (Days => [[2.0, 10.0], [3.0, 9.0]], Base => 15.5, Kind => Heating, Method => Mean);
```

### Temperature_Bins

**Ada call:** `Generic_Series.Temperature_Bins` (use `F64_Sine_Series.Series.Temperature_Bins` for Long_Float; use the `F32_` package for Float).

```ada
function Temperature_Bins (Temps : Real_Array; Lowest, Width : Real; Hours : in out Real_Array) return Ricemath_Energy_Basic.Error;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: Hours (i) counts the temps t with lowest + i w <= t < lowest + (i + 1) w; the first bin has no lower limit and the last bin no upper limit. Hours is added to, so it holds counts of hours. Units: temps and lowest in one unit, width the same, Hours in hours. Errors: Invalid_Input "temps" (empty or not finite), "lowest" (not finite), "width" (not finite and greater than 0), "hours" (empty, or not finite and at least 0); No_Value when a bin limit overflows.

**Result:** the record type named above. Test `Error.Kind` first; `Message (Error)` gives the text.

**Example:**

```ada
Hours : F64_Sine_Series.Series.Real_Array (1 .. 3) := [others => 0.0];
E : constant Error := F64_Sine_Series.Series.Temperature_Bins
  (Temps => [3.0, 5.0, 8.0, 12.0], Lowest => -5.0, Width => 2.0, Hours => Hours);
```

### Degree_Days_From_Bins

**Ada call:** `Generic_Series.Degree_Days_From_Bins` (use `F64_Sine_Series.Series.Degree_Days_From_Bins` for Long_Float; use the `F32_` package for Float).

```ada
function Degree_Days_From_Bins (Bin_Temps, Hours : Real_Array; Base : Real; Kind : Degree_Day_Kind) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: sum of h max (base - t, 0) (heating) or h max (t - base, 0) (cooling) over the bins, divided by 24. Units: degree days. Errors: Invalid_Input "bin_temps" (empty or not finite), "hours" (empty, not finite and at least 0, or a length other than bin_temps), "base" (not finite), in this order; No_Value when not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Series.Result := F64_Sine_Series.Series.Degree_Days_From_Bins
  (Bin_Temps => [-2.0, 2.0, 6.0], Hours => [100.0, 200.0, 300.0], Base => 15.5, Kind => Heating);
```

### Bin_Energy

**Ada call:** `Generic_Series.Bin_Energy` (use `F64_Sine_Series.Series.Bin_Energy` for Long_Float; use the `F32_` package for Float).

```ada
function Bin_Energy (Bin_Temps, Hours : Real_Array; Ua, Balance, Efficiency : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: sum of h ua (balance - t) / efficiency over the bins with t < balance. Units: ua in W/K, temperatures in K or degrees Celsius, hours in h, the result in Wh. Errors: as Degree_Days_From_Bins, then Invalid_Input "ua" (not finite and at least 0), "balance" (not finite), "efficiency" (not finite and greater than 0); No_Value.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Series.Result := F64_Sine_Series.Series.Bin_Energy
  (Bin_Temps => [-2.0, 2.0, 6.0], Hours => [100.0, 200.0, 300.0], Ua => 250.0, Balance => 16.0, Efficiency => 0.9);
```

### Hdd_Single_Sine

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**Ada call:** `Generic_Sine.Hdd_Single_Sine` (use `F64_Sine_Series.Sine.Hdd_Single_Sine` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Single_Sine (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: mean = 0.5 t_min + 0.5 t_max, amp = 0.5 t_max - 0.5 t_min; base >= t_max: base - mean; base <= t_min: 0; else s = (base - mean) / amp, hdd = ((base - mean) (pi/2 + asin s) + amp sqrt ((1 - s) (1 + s))) / pi. Units: degree days. Errors: Invalid_Input "t_min", "t_max" (not finite, or below t_min), "base" (not finite), in this order; No_Value when not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Hdd_Single_Sine
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Cdd_Single_Sine

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**Ada call:** `Generic_Sine.Cdd_Single_Sine` (use `F64_Sine_Series.Sine.Cdd_Single_Sine` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Single_Sine (T_Min, T_Max, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: base <= t_min: mean - base; base >= t_max: 0; else cdd = ((mean - base) (pi/2 - asin s) + amp sqrt ((1 - s) (1 + s))) / pi. Units and errors: as Hdd_Single_Sine.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Single_Sine
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5);
```

### Hdd_Double_Sine

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**Ada call:** `Generic_Sine.Hdd_Double_Sine` (use `F64_Sine_Series.Sine.Hdd_Double_Sine` for Long_Float; use the `F32_` package for Float).

```ada
function Hdd_Double_Sine (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: 0.5 hdd (t_min, t_max) + 0.5 hdd (t_min_next, t_max). Units: degree days. Errors: as Hdd_Single_Sine, then Invalid_Input "t_min_next" (not finite, or above t_max) before "base"; No_Value.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Hdd_Double_Sine
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5);
```

### Cdd_Double_Sine

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**Ada call:** `Generic_Sine.Cdd_Double_Sine` (use `F64_Sine_Series.Sine.Cdd_Double_Sine` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Double_Sine (T_Min, T_Max, T_Min_Next, Base : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: 0.5 cdd (t_min, t_max) + 0.5 cdd (t_min_next, t_max). Units and errors: as Hdd_Double_Sine.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Double_Sine
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5);
```

### Cdd_Single_Sine_Horizontal

**Ada call:** `Generic_Sine.Cdd_Single_Sine_Horizontal` (use `F64_Sine_Series.Sine.Cdd_Single_Sine_Horizontal` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Single_Sine_Horizontal (T_Min, T_Max, Base, Upper : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: cdd (base) - cdd (upper), the cooling capped at upper. Units: degree days. Errors: as Cdd_Single_Sine, then Invalid_Input "upper" (not finite, or at most base); No_Value when not finite.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Single_Sine_Horizontal
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5, Upper => 25.0);
```

### Cdd_Single_Sine_Vertical

**Ada call:** `Generic_Sine.Cdd_Single_Sine_Vertical` (use `F64_Sine_Series.Sine.Cdd_Single_Sine_Vertical` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Single_Sine_Vertical (T_Min, T_Max, Base, Upper : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: the horizontal value minus (upper - base) f, where f is 1 for upper < t_min, 0 for upper >= t_max, else (pi/2 - asin s_upper) / pi. Units and errors: as Cdd_Single_Sine_Horizontal.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Single_Sine_Vertical
  (T_Min => 2.0, T_Max => 10.0, Base => 15.5, Upper => 25.0);
```

### Cdd_Double_Sine_Horizontal

**Ada call:** `Generic_Sine.Cdd_Double_Sine_Horizontal` (use `F64_Sine_Series.Sine.Cdd_Double_Sine_Horizontal` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Double_Sine_Horizontal (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: 0.5 horizontal (t_min) + 0.5 horizontal (t_min_next). Units: degree days. Errors: as Cdd_Double_Sine, then "upper".

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Double_Sine_Horizontal
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5, Upper => 25.0);
```

### Cdd_Double_Sine_Vertical

**Ada call:** `Generic_Sine.Cdd_Double_Sine_Vertical` (use `F64_Sine_Series.Sine.Cdd_Double_Sine_Vertical` for Long_Float; use the `F32_` package for Float).

```ada
function Cdd_Double_Sine_Vertical (T_Min, T_Max, T_Min_Next, Base, Upper : Real) return Result;
```

**Parameter types, units, limits and errors** (from the package specification):

> Formula: 0.5 vertical (t_min) + 0.5 vertical (t_min_next). Units and errors: as Cdd_Double_Sine_Horizontal.

**Result:** the record type named above. `Value` holds the number. `Error.Kind` is `Ok`, `Invalid_Input` or `No_Value`. `Message (Error)` gives the text.

**Example:**

```ada
R : constant F64_Sine_Series.Sine.Result := F64_Sine_Series.Sine.Cdd_Double_Sine_Vertical
  (T_Min => 2.0, T_Max => 10.0, T_Min_Next => 4.0, Base => 15.5, Upper => 25.0);
```

## RC network functions

Use `F64_Rc_Network.Net` for `Long_Float` or `F32_Rc_Network.Net` for `Float`.
`Network` holds up to eight nodes. Capacitances are in J/K and conductances are in W/K.
`Vector_Result` holds `Count`, `Values` and `Error`; check `Error.Kind` before using the values.
The examples below use this one-node network:

```ada
package N renames F64_Rc_Network.Net;
Net : constant N.Network :=
  (Count => 1, Capacitance => [1 => 1000.0, others => 0.0],
   G_Out => [1 => 10.0, others => 0.0], G => [others => [others => 0.0]]);
Heat : constant N.Vector := [1 => 100.0, others => 0.0];
State : constant N.Vector := [others => 20.0];
```

### Network_Steady

**Ada call:** `Generic_Rc_Network.Steady` gives steady node temperatures.
Units: `T_Out` and the result are temperatures; `Heat` is in W.
A node without a path outside gives `No_Value`.

**Example:**

```ada
R : constant N.Vector_Result := N.Steady (Net, 10.0, Heat);
```

### Network_Time_Constants

**Ada call:** `Generic_Rc_Network.Time_Constants` gives the time constants, longest first.
Units: the result values are in s.

**Example:**

```ada
R : constant N.Vector_Result := N.Time_Constants (Net);
```

### Network_Step_Exact

**Ada call:** `Generic_Rc_Network.Step_Exact` advances the node temperatures exactly.
Units: `Dt` is a nonnegative time in s, `State` and `T_Out` are temperatures, and `Heat` is in W.
A node may have no path outside.

**Example:**

```ada
R : constant N.Vector_Result := N.Step_Exact (Net, 60.0, State, 10.0, Heat);
```

### Network_Step_Cn

**Ada call:** `Generic_Rc_Network.Step_Cn` advances the node temperatures with Crank-Nicolson.
Units and inputs are the same as `Step_Exact`.

**Example:**

```ada
R : constant N.Vector_Result := N.Step_Cn (Net, 60.0, State, 10.0, Heat);
```

## Five-resistance thermal model

Use `F64_Iso13790.Model` for `Long_Float` or `F32_Iso13790.Model` for `Float`.
Building conductances are in W/K and `C_M` is in J/K. Input heat flows are in W.
Check the result's `Error.Kind` before using its values.
The step examples use these caller-supplied coefficients and inputs:

```ada
package M renames F64_Iso13790.Model;
B : constant M.Building :=
  (H_Ve => 10.0, H_Is => 20.0, H_W => 10.0,
   H_Ms => 30.0, H_Em => 10.0, C_M => 10000.0);
Item : constant M.Input :=
  (T_Sup => 10.0, T_Ext => 10.0, Phi_Air => 100.0,
   Phi_Surface => 0.0, Phi_Mass => 0.0);
```

### Model_Step_Cn

**Ada call:** `Generic_Iso13790.Step_Cn` takes one Crank-Nicolson step.
Units: `Dt` is a nonnegative time in s and `Mass` is the starting mass temperature.
The result gives the end and mean mass temperatures, surface temperature and air temperature.
`Invalid_Input` names the first bad field; overflow gives `No_Value`.

**Example:**

```ada
R : constant M.State_Result := M.Step_Cn (B, 60.0, 20.0, Item);
```

### Model_Step_Exact

**Ada call:** `Generic_Iso13790.Step_Exact` solves the mass-node equation exactly.
Units, inputs and errors are the same as `Step_Cn`.

**Example:**

```ada
R : constant M.State_Result := M.Step_Exact (B, 60.0, 20.0, Item);
```

### Model_Demand_Cn

**Ada call:** `Generic_Iso13790.Demand_Cn` gives the extra air-node heat that reaches `Set_Air` in one Crank-Nicolson step.
Units: the result is in W; `Set_Air` is a temperature in the same unit as `Mass`.

**Example:**

```ada
R : constant M.Result := M.Demand_Cn (B, 60.0, 20.0, Item, 21.0);
```

### Model_Gain_Split

**Ada call:** `Generic_Iso13790.Gain_Split` splits gains between air, surface and mass.
Units: `Phi_Int`, `Phi_Sol` and the result values are in W; `Air_Fraction` is dimensionless,
`A_M` and `A_T` are areas in m², and `H_W` and `H_Surface` are in W/K.
The three result values are ordered air, surface and mass.

**Example:**

```ada
R : constant M.Triple_Result := M.Gain_Split (100.0, 200.0, 0.5, 50.0, 100.0, 10.0, 20.0);
```

## Release notes

- 0.1.1: the first Ada release. It has every scalar function of the Rust crate, the one-node and two-node thermal models, and the degree-day series functions. It does not have the batch functions.

## Licence

MIT or Apache Licence 2.0, at your option.

## Technical notes

This section is for people who build or maintain the library. A user does not need it.

### Tests

The AUnit tests are in `ada/tests/`. They need AUnit on `GPR_PROJECT_PATH`; the gate adds `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` to it. Run them from the repository root, because the test data are read by relative path:

```sh
gprbuild -P ada/tests/ricemath_energy_basic_tests.gpr
target/ada/bin/run_tests
```

`tools/gate.sh` builds the tests in a clean folder and runs them. A missing `gprbuild` or AUnit fails the gate and names the tool; a failed test gives a non-zero exit status and fails the gate.

### Coverage check

The gate runs `tests/ada_uncertain_coverage.rs`: each function with an uncertainty form in the C header must have a measured call in `ada/src`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
