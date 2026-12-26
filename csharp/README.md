# ricemath-energy-basic for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library counts degree days, estimates air leakage and steps building heat models.
Give it temperatures, air flows or heat flows. It checks the inputs and returns a result.
You can call it from C#, F# and Visual Basic. It needs .NET 10 or newer and no other package.

## Install

The package is not on NuGet yet. Until then, build it from the source.
The assembly `RiceMath.EnergyBasic` calls the C library `ricemath_energy_basic_capi`.
You need the assembly and the C library file. Work in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-energy-basic-capi`.
   The file is `target/release/libricemath_energy_basic_capi.so` (on macOS `.dylib`, on Windows `ricemath_energy_basic_capi.dll`).
2. Build the assembly: `dotnet build csharp/src/RiceMath.EnergyBasic.csproj`.
3. In your project, add a reference to the project file: `dotnet add reference csharp/src/RiceMath.EnergyBasic.csproj` (use the path of the copy).
4. Set the environment variable `RICEMATH_ENERGY_BASIC_LIB` to the full path of the C library file.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.EnergyBasic
```

The package will have the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built: the release workflows build no Windows ARM library. On it, build the C library yourself (steps above) and set the variable.

The library is found in this order: the file that the environment variable
`RICEMATH_ENERGY_BASIC_LIB` names, then the file in `runtimes/<system>/native/` or next to your program,
then the system search path. If none works, the error names the variable and the file name to look for.

## Complete example

Save this as `Program.cs` in a project that references `RiceMath.EnergyBasic.dll`:

```csharp
using RiceMath.EnergyBasic;

Console.WriteLine(EnergyBasic.BalancePoint(20.0, 500.0, 250.0));
```

Run it with the variable set to the C library file:

```sh
RICEMATH_ENERGY_BASIC_LIB=/absolute/path/libricemath_energy_basic_capi.so dotnet run
```

Output:

```text
18
```

Write numbers with a decimal point (`20.0`). The overload with `float` is the better match for a whole number such as `20`,
so a whole number calls the single precision method.

## Read an error

```csharp
try
{
    EnergyBasic.HddMean(double.NaN, 20.0, 18.0);
}
catch (EnergyBasicException error)
{
    Console.WriteLine(error.Kind);   // InvalidInput
    Console.WriteLine(error.Field);  // t_min
    Console.WriteLine(error.Reason); // must be finite
}
```

A call returns a result or throws `EnergyBasicException`. It never returns a status number.
`Kind` is an enum: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Position` is the zero-based position of the C argument, or -1 if none applies.
`Field` and `Reason` give the name of the input and the explanation.
`Set` holds presence bits for `Expected` (1), `Found` (2), `Index` (4), `ExpectedValue` (8) and `FoundValue` (16).
A slice that is too short for a C record throws `ArgumentException`. The process goes on after an error.

## Types and units

All methods are static on `RiceMath.EnergyBasic.EnergyBasic`. Names use Pascal case.
Use `double` and `ReadOnlySpan<double>` for double precision. Use the overload with `float` and
`ReadOnlySpan<float>` for single precision. The single precision record names end in `F32`.
Records are `readonly record struct` types. Their fields follow the order of the C header.
`TwoNode` has `CAir`, `CMass`, `GAirOut`, `GAirMass`, `GMassOut`.
`FitResult` has `C`, `N`, `RSquared`. `FiveROneC` has `HVe`, `HIs`, `HW`, `HMs`, `HEm`, `CM`.
`FiveROneCInput` has `TSup`, `TExt`, `PhiAir`, `PhiSurface`, `PhiMass`.
`FiveROneCState` has `MassEnd`, `MassMean`, `Surface`, `Air`.
A method with several results returns a record with one field for each result.
A method that fills a buffer takes a `Span<double>` or `Span<float>` named `output`.
The C input names in the descriptions below use underscores; the C# signatures give their camel-case names.
The C name `base` is `baseTemp` in C#.

Use one consistent set of units. For example use joules, kelvins and seconds for RC models.
A resistance is in K/W, a capacitance in J/K, a conductance in W/K and a heat flow in W.
Pressure is in Pa when density is kg/m³, height is m and speed is m/s.
Degree-day energy uses hours: W/K and kelvin days give Wh.
Absolute temperatures are required for stack pressure. Other temperature differences may use °C or K.
Coefficients for air leakage and wind are caller inputs, with matching units.

Flat spans hold day pairs `[minimum, maximum]`, month pairs `[mean, days]`,
leak triples `[height, coefficient, exponent]` and two-node pairs `[air, mass]`.
Matrices use row-major order. The length of a span gives the C length.
The network size is the length of `capacitance`; it must be 1 to 8.
All network vectors need at least that many values; `g` needs the square of that count.
For `kind` use `DegreeDayKind.Heating` or `DegreeDayKind.Cooling`. For `method` use `DegreeDayMethod.Mean`,
`MetOffice` or `SingleSine`. `steps` is a positive search count.
Calls are safe from several threads when their output spans are distinct.
The header has no callback parameter, so no delegate is needed.
Every function of the C header has a C# method; no function is excluded.

The Rust batch helpers `air_changes_per_hour_batch`, `balance_point_batch`, `batch_kernel`,
`degree_day_energy_batch` and `ua_from_energy_batch` have no C exports. Use the scalar methods in a loop.

## F#

```fsharp
open RiceMath.EnergyBasic

printfn "%f" (EnergyBasic.BalancePoint(20.0, 500.0, 250.0))
```

Output: `18.000000`.

## Visual Basic

```vb
Imports RiceMath.EnergyBasic

Module Example
    Sub Main()
        Console.WriteLine(EnergyBasic.BalancePoint(20.0, 500.0, 250.0))
    End Sub
End Module
```

Output: `18`.

## Numbers with an uncertainty

Plain calls do not change: same signature, same result bits, no new argument and no new package.

To go from the plain call to the uncertain call, give each input as one `Measured` (value, `StdDev`) in the order of the plain call. `Measured.Exact(x)` is an exact input. The `Value` of the result has the same bits as the plain result.

```csharp
double plain = EnergyBasic.HddMean(5.0, 15.0, 18.0);
MeasuredResult result = EnergyBasic.HddMean(new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5));
Console.WriteLine(result);           // value +/- std_dev, then any warnings
double[] gradient = result.Gradient.ToArray(); // one partial derivative for each input
```

When an input plus or minus two standard deviations leaves its range, or the call is near a corner, you get the full result and a warning that names the input. A warning is in `Warnings` and in `ToString`. An output that is unavailable has `IsAvailable` false and a `UnavailableReason`, and to read its `Value` throws `EnergyBasicException`. A `StdDev` that is negative, infinite or NaN throws `EnergyBasicException` with the kind `InvalidStdDev` and the field `std_dev`.

For correlated inputs call the method with the ending `Propagate`, for example `HddMeanPropagate(values, stdDevs, correlation)`. It takes spans and a row-major correlation matrix.

<!-- output of the example -->
```text
plain: 8
uncertain: 8 +/- 0.6123724356957945
near a corner: 0 +/- 0.6123724356957945 (warning: near_limit: base)
error: InvalidStdDev (std_dev)
```

The gate runs these calls and compares the output with the block above.

## Release notes

- 0.1.2: the first C# binding. It has a method for each function of the C library, in double and single precision.

Source and issues: https://github.com/ricemath/ricemath-energy-basic/tree/main/csharp

Not in this language: air_changes_per_hour_batch, balance_point_batch, batch_kernel, degree_day_energy_batch, ua_from_energy_batch balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

## Functions

### HddMean

`double HddMean(double tMin, double tMax, double baseTemp)`. Single precision: `float HddMean(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### CddMean

`double CddMean(double tMin, double tMax, double baseTemp)`. Single precision: `float CddMean(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### HddMetOffice

`double HddMetOffice(double tMin, double tMax, double baseTemp)`. Single precision: `float HddMetOffice(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### CddMetOffice

`double CddMetOffice(double tMin, double tMax, double baseTemp)`. Single precision: `float CddMetOffice(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### HddSingleSine

`double HddSingleSine(double tMin, double tMax, double baseTemp)`. Single precision: `float HddSingleSine(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is below the base over one full period.

### CddSingleSine

`double CddSingleSine(double tMin, double tMax, double baseTemp)`. Single precision: `float CddSingleSine(float tMin, float tMax, float baseTemp)`.

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is above the base over one full period.

### HddDoubleSine

`double HddDoubleSine(double tMin, double tMax, double tMinNext, double baseTemp)`. Single precision: `float HddDoubleSine(float tMin, float tMax, float tMinNext, float baseTemp)`.

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### CddDoubleSine

`double CddDoubleSine(double tMin, double tMax, double tMinNext, double baseTemp)`. Single precision: `float CddDoubleSine(float tMin, float tMax, float tMinNext, float baseTemp)`.

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### HddHourly

`double HddHourly(ReadOnlySpan<double> temps, double baseTemp)`. Single precision: `float HddHourly(ReadOnlySpan<float> temps, float baseTemp)`.

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is below the base and divides the total by 24.

### CddHourly

`double CddHourly(ReadOnlySpan<double> temps, double baseTemp)`. Single precision: `float CddHourly(ReadOnlySpan<float> temps, float baseTemp)`.

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is above the base and divides the total by 24.

### DegreeDaySum

`double DegreeDaySum(ReadOnlySpan<double> days, double baseTemp, DegreeDayKind kind, DegreeDayMethod method)`. Single precision: `float DegreeDaySum(ReadOnlySpan<float> days, float baseTemp, DegreeDayKind kind, DegreeDayMethod method)`.

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.
**Method:** It calls the daily function that you chose for each day and adds the results.

### HddMonthlyErbs

`double HddMonthlyErbs(double tMean, double sigma, double baseTemp, double days)`. Single precision: `float HddMonthlyErbs(float tMean, float sigma, float baseTemp, float days)`.

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### CddMonthlyErbs

`double CddMonthlyErbs(double tMean, double sigma, double baseTemp, double days)`. Single precision: `float CddMonthlyErbs(float tMean, float sigma, float baseTemp, float days)`.

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### BalancePoint

`double BalancePoint(double tSet, double gains, double ua)`. Single precision: `float BalancePoint(float tSet, float gains, float ua)`.

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.
**Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### DegreeDayEnergy

`double DegreeDayEnergy(double ua, double degreeDays, double efficiency)`. Single precision: `float DegreeDayEnergy(float ua, float degreeDays, float efficiency)`.

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### UaFromEnergy

`double UaFromEnergy(double energy, double degreeDays, double efficiency)`. Single precision: `float UaFromEnergy(float energy, float degreeDays, float efficiency)`.

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### StackPressure

`double StackPressure(double rhoOut, double g, double height, double tIn, double tOut)`. Single precision: `float StackPressure(float rhoOut, float g, float height, float tIn, float tOut)`.

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies density, gravity and height by the relative temperature difference.

### WindPressure

`double WindPressure(double rho, double cp, double speed)`. Single precision: `float WindPressure(float rho, float cp, float speed)`.

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.
**Method:** It takes half of the density times the coefficient times the square of the speed.

### PowerLawFlow

`double PowerLawFlow(double c, double n, double dp)`. Single precision: `float PowerLawFlow(float c, float n, float dp)`.

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.
**Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### LeakageArea

`double LeakageArea(double c, double n, double dpRef, double rho, double cd)`. Single precision: `float LeakageArea(float c, float n, float dpRef, float rho, float cd)`.

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.
**Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### SuperposeFlows

`double SuperposeFlows(double qStack, double qWind, double n, double b)`. Single precision: `float SuperposeFlows(float qStack, float qWind, float n, float b)`.

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.
**Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### ShermanGrimsrudFlow

`double ShermanGrimsrudFlow(double ela, double dt, double wind, double cStack, double cWind)`. Single precision: `float ShermanGrimsrudFlow(float ela, float dt, float wind, float cStack, float cWind)`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.
**Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### EnhancedFlow

`double EnhancedFlow(double c, double n, double dt, double wind, double cStack, double cWind, double shelter)`. Single precision: `float EnhancedFlow(float c, float n, float dt, float wind, float cStack, float cWind, float shelter)`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.
**Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### AirChangesPerHour

`double AirChangesPerHour(double flow, double volume)`. Single precision: `float AirChangesPerHour(float flow, float volume)`.

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### PowerLawFit

`FitResult PowerLawFit(ReadOnlySpan<double> dp, ReadOnlySpan<double> q)`. Single precision: `FitResultF32 PowerLawFit(ReadOnlySpan<float> dp, ReadOnlySpan<float> q)`.

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.
**Method:** It fits a straight line through the logarithms of the points by least squares.

### Rc1TimeConstant

`double Rc1TimeConstant(double r, double c)`. Single precision: `float Rc1TimeConstant(float r, float c)`.

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.
**Method:** It multiplies the resistance by the heat capacity.

### Rc1Steady

`double Rc1Steady(double r, double tOut, double q)`. Single precision: `float Rc1Steady(float r, float tOut, float q)`.

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.
**Method:** It adds the resistance times the heat input to the outside temperature.

### Rc1Step

`double Rc1Step(double r, double c, double dt, double t0, double tOut, double q)`. Single precision: `float Rc1Step(float r, float c, float dt, float t0, float tOut, float q)`.

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.
**Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### Rc1HeatForSetpoint

`double Rc1HeatForSetpoint(double r, double c, double dt, double t0, double tOut, double tSet)`. Single precision: `float Rc1HeatForSetpoint(float r, float c, float dt, float t0, float tOut, float tSet)`.

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.
**Method:** It reverses the step formula to solve for the heat input.

### TwoNodeSteady

`double[] TwoNodeSteady(TwoNode net, double tOut, double qAir, double qMass)`. Single precision: `float[] TwoNodeSteady(TwoNodeF32 net, float tOut, float qAir, float qMass)`.

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It solves the two heat balance equations of the nodes for the steady state.

### TwoNodeTimeConstants

`double[] TwoNodeTimeConstants(TwoNode net)`. Single precision: `float[] TwoNodeTimeConstants(TwoNodeF32 net)`.

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### TwoNodeStep

`double[] TwoNodeStep(TwoNode net, double dt, ReadOnlySpan<double> state, double tOut, double qAir, double qMass)`. Single precision: `float[] TwoNodeStep(TwoNodeF32 net, float dt, ReadOnlySpan<float> state, float tOut, float qAir, float qMass)`.

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It uses the exact solution of the two linked equations over the step.

---
## Functions not in C#

It gives a record of several results; the single functions that it joins are in this language.

Not callable from C#: heating_energy_year, heating_energy_year_f32, heating_energy_from_degree_days, heating_energy_from_degree_days_f32

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### degreeDayRegression

`degreeDayRegression(double[] tMean, double[] energy, double base, int kind)` → `DegreeDayRegressionResult`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `energy`: energy for each matching temperature, in one energy unit. `base`: base temperature in the same temperature unit. `kind`: 0 for heating or 1 for cooling.

**Result:** A record with intercept (energy), slope (energy per degree day), and dimensionless rSquared.

### variableBaseFit

`variableBaseFit(double[] tMean, double[] energy, int kind, double baseLo, double baseHi, long steps)` → `VariableBaseFitResult`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `energy`: energy for each matching temperature, in one energy unit. `kind`: 0 for heating or 1 for cooling. `baseLo`: lower base temperature for the search. `baseHi`: upper base temperature for the search. `steps`: positive number of search intervals.

**Result:** A record with baseOut (temperature), intercept (energy), slope (energy per degree day), and dimensionless rSquared.

### achFromDecaySeries

`achFromDecaySeries(double[] times, double[] conc, double cOut)` → `double`.

**Inputs:** `times`: measurement times in one time unit. `conc`: concentrations at those times, in one concentration unit. `cOut`: background concentration in that same unit.

**Result:** The decay rate per input time unit, from a concentration series.

### degreeDaysHitchinMonths

`degreeDaysHitchinMonths(double[] months, double base, double k, int kind)` → `double`.

**Inputs:** `months`: flat pairs of mean temperature and number of days. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `kind`: 0 for heating or 1 for cooling.

**Result:** The sum of the monthly degree days, in temperature days.

### cddSingleSineHorizontal

`cddSingleSineHorizontal(double tMin, double tMax, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddSingleSineVertical

`cddSingleSineVertical(double tMin, double tMax, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleSineHorizontal

`cddDoubleSineHorizontal(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleSineVertical

`cddDoubleSineVertical(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### hddSingleTriangle

`hddSingleTriangle(double tMin, double tMax, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### hddDoubleTriangle

`hddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### cddSingleTriangle

`cddSingleTriangle(double tMin, double tMax, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleTriangle

`cddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### achFromDecay

`achFromDecay(double c0, double c1, double cOut, double dt)` → `double`.

**Inputs:** `c0`: initial concentration. `c1`: final concentration, in the same units as the initial concentration. `cOut`: background concentration in that same unit. `dt`: elapsed time in the time unit used for the model.

**Result:** The decay rate per input time unit. Multiply by 3600 for a rate per hour if dt is in seconds.

### achFromConstantInjection

`achFromConstantInjection(double rate, double conc, double cOut, double volume)` → `double`.

**Inputs:** `rate`: tracer injection rate, in concentration times volume per time. `conc`: concentrations at those times, in one concentration unit. `cOut`: background concentration in that same unit. `volume`: space volume in the injection rate's volume unit.

**Result:** The air replacement rate per input time unit.

### hddMonthlyHitchin

`hddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `days`: number of days in the month.

**Result:** Heating degree days for the month, in temperature days.

### cddMonthlyHitchin

`cddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `days`: number of days in the month.

**Result:** Cooling degree days for the month, in temperature days.

### iso137905r1cStepCn

`iso137905r1cStepCn(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example).

**Result:** A FiveROneCState record with end and mean mass temperatures, surface temperature and air temperature.

### iso137905r1cStepExact

`iso137905r1cStepExact(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example).

**Result:** A FiveROneCState record with end and mean mass temperatures, surface temperature and air temperature.

### iso137905r1cDemandCn

`iso137905r1cDemandCn(FiveROneC building, double dt, double mass, FiveROneCInput input, double setAir)` → `double`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example). `setAir`: wanted air temperature.

**Result:** The extra heat flow needed for the wanted air temperature, in power units.

### iso13790GainSplit

`iso13790GainSplit(double phiInt, double phiSol, double airFraction, double aM, double aT, double hW, double hSurface, double[] out)` → `void`.

**Inputs:** `phiInt`: internal heat gains in power units. `phiSol`: solar heat gains in the same power unit. `airFraction`: dimensionless share of internal gains sent to air. `aM`: effective mass area in one area unit. `aT`: total internal area in the same area unit. `hW`: window conductance in power per temperature unit. `hSurface`: surface heat-transfer coefficient in power per area per temperature unit. `out`: writable output array; see the result description below.

**Result:** Writes air, surface and mass gain shares into out[0], out[1] and out[2], in power units.

### rcNetworkSteady

`rcNetworkSteady(double[] capacitance, double[] gOut, double[] g, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes steady node temperatures into the first n elements of out.

### rcNetworkTimeConstants

`rcNetworkTimeConstants(double[] capacitance, double[] gOut, double[] g, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `out`: writable output array; see the result description below.

**Result:** Writes n time constants into out, in the model's time unit.

### rcNetworkStepExact

`rcNetworkStepExact(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes node temperatures after dt into the first n elements of out.

### rcNetworkStepCn

`rcNetworkStepCn(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes Crank-Nicolson node temperatures after dt into the first n elements of out.

### windSpeedPowerLaw

`windSpeedPowerLaw(double speedRef, double zRef, double z, double alpha)` → `double`.

**Inputs:** `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent.

**Result:** The wind speed at z, in the reference speed unit.

### windSpeedLogLaw

`windSpeedLogLaw(double speedRef, double zRef, double z, double z0)` → `double`.

**Inputs:** `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `z0`: roughness length in the same length unit as the heights.

**Result:** The wind speed at z, in the reference speed unit.

### windSpeedSite

`windSpeedSite(double speedMet, double zMet, double alphaMet, double deltaMet, double z, double alpha, double delta)` → `double`.

**Inputs:** `speedMet`: wind speed at the weather station. `zMet`: measurement height at the weather station. `alphaMet`: dimensionless wind exponent at the weather station. `deltaMet`: boundary-layer height at the weather station. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent. `delta`: boundary-layer height at the site, in the same length unit as all heights.

**Result:** The site wind speed at z, in the weather station speed unit.

### windPressureAtHeight

`windPressureAtHeight(double rho, double cp, double speedRef, double zRef, double z, double alpha)` → `double`.

**Inputs:** `rho`: air density, for example kg/m³. `cp`: dimensionless wind pressure coefficient. `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent.

**Result:** Wind pressure at z; kg/m³ and m/s give Pa.

### neutralLevel

`neutralLevel(double[] leaks, double rhoOut, double g, double tIn, double tOut)` → `double`.

**Inputs:** `leaks`: flat triples of height, nonnegative flow coefficient and flow exponent. `rhoOut`: outside air density, for example kg/m³. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tIn`: absolute inside temperature, in the same unit as tOut. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature.

**Result:** The neutral pressure height, in the leak height unit.

### degreeDaysFromBins

`degreeDaysFromBins(double[] binTemps, double[] hours, double base, int kind)` → `double`.

**Inputs:** `binTemps`: temperature represented by each bin. `hours`: number of hours in each matching bin, nonnegative. `base`: base temperature in the same temperature unit. `kind`: 0 for heating or 1 for cooling.

**Result:** Degree days from bin temperatures and hours, in temperature days.

### binEnergy

`binEnergy(double[] binTemps, double[] hours, double ua, double balance, double efficiency)` → `double`.

**Inputs:** `binTemps`: temperature represented by each bin. `hours`: number of hours in each matching bin, nonnegative. `ua`: heat-loss coefficient, in power per temperature unit. `balance`: balance temperature in the bin temperature unit. `efficiency`: positive dimensionless efficiency.

**Result:** Energy over the bins; W/K and temperature hours give Wh.

### rc1Simulate

`rc1Simulate(double r, double c, double dt, double t0, double[] tOut, double[] q, double[] out)` → `void`.

**Inputs:** `r`: positive thermal resistance, in temperature per power unit. `c`: positive heat capacity, in energy per temperature unit. `dt`: elapsed time in the time unit used for the model. `t0`: initial node temperature. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `q`: time-ordered heat input, in power units. `out`: writable output array; see the result description below.

**Result:** Writes one end temperature per input step into out. All input and output series must have matching lengths.

### rc1HeatForSetpoints

`rc1HeatForSetpoints(double r, double c, double dt, double t0, double[] tOut, double[] tSet, double[] out)` → `void`.

**Inputs:** `r`: positive thermal resistance, in temperature per power unit. `c`: positive heat capacity, in energy per temperature unit. `dt`: elapsed time in the time unit used for the model. `t0`: initial node temperature. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `tSet`: wanted temperatures at the end of each time step. `out`: writable output array; see the result description below.

**Result:** Writes one heat flow per step into out, in power units. All series must have matching lengths.

### temperatureBins

`temperatureBins(double[] temps, double lowest, double width, double[] out)` → `void`.

**Inputs:** `temps`: hourly temperatures in one temperature unit. `lowest`: lower edge of the first temperature bin. `width`: positive temperature width of each bin. `out`: writable output array; see the result description below.

**Result:** Adds one hour per temperature to the appropriate bin in out. Initialize out to nonnegative hours; use zeros for a new count.

### stackFlows

`stackFlows(double[] leaks, double rhoOut, double g, double tIn, double tOut, double[] out)` → `double`.

**Inputs:** `leaks`: flat triples of height, nonnegative flow coefficient and flow exponent. `rhoOut`: outside air density, for example kg/m³. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tIn`: absolute inside temperature, in the same unit as tOut. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `out`: writable output array; see the result description below.

**Result:** Returns total inflow in volume per time and writes each signed leak flow into out. The output needs one element per leak.

### twoNodeSimulate

`twoNodeSimulate(TwoNode net, double dt, double[] state, double[] tOut, double[] qAir, double[] qMass, double[] out)` → `void`.

**Inputs:** `net`: TwoNode record of two heat capacities and three conductances. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `qAir`: time-ordered heat input to the air node, in power units. `qMass`: time-ordered heat input to the mass node, in power units. `out`: writable output array; see the result description below.

**Result:** Writes end temperatures as flat air/mass pairs in out. The output needs twice the number of time steps; all input series must match.

### version

`version()` → `String`.

**Inputs:** None.

**Result:** The C library version string. It has no inputs and no physical units.

### errorKind

`errorKind(int code)` → `EnergyBasicException.Kind`.

**Inputs:** `code`: C error-detail code, dimensionless.

**Result:** The Kind enum for the C detail code; zero gives OK. No physical units apply.

### errorKindName

`errorKindName(int code)` → `String`.

**Inputs:** `code`: C error-detail code, dimensionless.

**Result:** The C error-category name string, such as invalid_input. No physical units apply.

## Release notes

0.1.0: Java 22 bindings for all C header functions, with double and single precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
