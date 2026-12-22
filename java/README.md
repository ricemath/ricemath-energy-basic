# ricemath-energy-basic for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library counts degree days, estimates air leakage and steps building heat models.
Give it temperatures, air flows or heat flows. It checks the inputs and returns a result.
Java 22 or newer is required. No third-party Java package is needed.

## Install

Get the Java sources and the C shared library for your system from the
[Java directory](https://github.com/ricemath/ricemath-energy-basic/tree/main/java).
Use a 64-bit JVM. The C library and JVM must have the same architecture.
The file is `libricemath_energy_basic_capi.so` on Linux,
`libricemath_energy_basic_capi.dylib` on macOS, or `ricemath_energy_basic_capi.dll` on Windows.

To compile the sources and make a jar from a checkout:

```sh
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/energybasic/*.java
jar --create --file target/energy-basic.jar -C target/java com/ricemath/energybasic
```

Put the jar on your class path. Set `ricemath.energy-basic.lib` to the shared library file.
The loader uses that property first, then `RICEMATH_ENERGY_BASIC_LIB`, then a library resource
in the jar at `/native/<platform>-<arch>/<filename>` or `/native/<filename>`, then `java.library.path`.
Platform names are `linux`, `macos` and `windows`; the architecture is Java's `os.arch` value.
An explicit file that cannot load gives an error. It does not silently select another library.
The jar command above includes Java classes only; supply the shared library separately.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.energybasic.EnergyBasic;

public class Example {
    public static void main(String[] args) {
        System.out.println(EnergyBasic.balancePoint(20.0, 500.0, 250.0));
    }
}
```

Compile and run it (use `;` instead of `:` in the class path on Windows):

```sh
javac --release 22 -cp target/energy-basic.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib=/absolute/path/libricemath_energy_basic_capi.so -cp target/energy-basic.jar:. Example
```

Output:

```text
18.0
```

## Read an error

```java
try {
    EnergyBasic.hddMean(Double.NaN, 20.0, 18.0);
} catch (EnergyBasicException error) {
    System.out.println(error.kind());   // INVALID_INPUT
    System.out.println(error.field());  // t_min
    System.out.println(error.reason()); // must be finite
}
```

Import `com.ricemath.energybasic.EnergyBasicException` for this example.
The exception is unchecked. `kind()` is an enum: `INVALID_INPUT`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `position()` is the C argument position,
starting at zero, or -1 if absent. `field()` and `reason()` give the core input name and explanation.
`set()` gives presence bits for `expected()` (1), `found()` (2), `index()` (4),
`expectedValue()` (8) and `foundValue()` (16). Counts are unsigned C values stored in Java `long`;
use `Long.toUnsignedString` to print them. `code()` is available for diagnostics.
A calculation returns a value or throws; it never returns a status number.
Java rejects arrays that cannot safely represent a C record with `IllegalArgumentException`.
Null Java references cause `NullPointerException`.

## Types and units

All methods are static on `EnergyBasic`. Names use lower camel case.
Use `double` and `double[]` for double precision; use the overload with `float`
and `float[]` for single precision. The single precision record names end in `F32`.
Records are nested in `EnergyBasic`. Their fields follow the C header order.
`TwoNode` has `cAir`, `cMass`, `gAirOut`, `gAirMass`, `gMassOut`.
`FitResult` has `c`, `n`, `rSquared`. `FiveROneC` has `hVe`, `hIs`, `hW`, `hMs`, `hEm`, `cM`.
`FiveROneCInput` has `tSup`, `tExt`, `phiAir`, `phiSurface`, `phiMass`.
`FiveROneCState` has `massEnd`, `massMean`, `surface`, `air`.
Regression and variable-base methods return records with the named scalar outputs.
Array results use caller-provided output arrays, which the method fills.
A partial result is copied back if the C method writes part of a buffer before an error.

Use one consistent set of units. For example use joules, kelvins and seconds for RC models.
A resistance is in K/W, a capacitance in J/K, a conductance in W/K and a heat flow in W.
Pressure is in Pa when density is kg/m³, height is m and speed is m/s.
Degree-day energy uses hours: W/K and kelvin days give Wh.
Absolute temperatures are required for stack pressure. Other temperature differences may use °C or K.
Coefficients for air leakage and wind are caller inputs, with matching units.

Flat arrays hold day pairs `[minimum, maximum]`, month pairs `[mean, days]`,
leak triples `[height, coefficient, exponent]` and two-node pairs `[air, mass]`.
Matrices use row-major order. Array lengths supply C lengths automatically.
Network size is inferred from `capacitance.length`; it must be 1 to 8.
All network vectors need at least that many elements; `g` needs the square of that count.
Output time constants are ordered as in the C header.
For `kind` use 0 for heating or 1 for cooling. For `method` use 0 for mean,
1 for Met Office or 2 for single sine. `steps` is a positive search count.
Each call uses its own confined arena. No argument or result points into native memory after return.
Calls are safe from several threads when their Java output arrays are distinct.
The header has no callback parameter, so no callback interface is required.
Every header function is available; there are no excluded functions.

The Rust batch helpers `air_changes_per_hour_batch`, `balance_point_batch`, `batch_kernel`,
`degree_day_energy_batch` and `ua_from_energy_batch` have no C exports. Use scalar methods in a Java loop.

Not in this language: air_changes_per_hour_batch, balance_point_batch, batch_kernel, degree_day_energy_batch, ua_from_energy_batch

## Functions

### hddMean

`hddMean(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### cddMean

`cddMean(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### hddMetOffice

`hddMetOffice(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### cddMetOffice

`cddMetOffice(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### hddSingleSine

`hddSingleSine(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is below the base over one full period.

### cddSingleSine

`cddSingleSine(double tMin, double tMax, double base)` → `double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is above the base over one full period.

### hddDoubleSine

`hddDoubleSine(double tMin, double tMax, double tMinNext, double base)` → `double`.

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### cddDoubleSine

`cddDoubleSine(double tMin, double tMax, double tMinNext, double base)` → `double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### hddHourly

`hddHourly(double[] temps, double base)` → `double`.

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is below the base and divides the total by 24.

### cddHourly

`cddHourly(double[] temps, double base)` → `double`.

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is above the base and divides the total by 24.

### degreeDaySum

`degreeDaySum(double[] days, double base, int kind, int method)` → `double`.

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.
**Method:** It calls the daily function that you chose for each day and adds the results.

### hddMonthlyErbs

`hddMonthlyErbs(double tMean, double sigma, double base, double days)` → `double`.

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### cddMonthlyErbs

`cddMonthlyErbs(double tMean, double sigma, double base, double days)` → `double`.

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### balancePoint

`balancePoint(double tSet, double gains, double ua)` → `double`.

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.
**Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### degreeDayEnergy

`degreeDayEnergy(double ua, double degreeDays, double efficiency)` → `double`.

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### uaFromEnergy

`uaFromEnergy(double energy, double degreeDays, double efficiency)` → `double`.

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### stackPressure

`stackPressure(double rhoOut, double g, double height, double tIn, double tOut)` → `double`.

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies density, gravity and height by the relative temperature difference.

### windPressure

`windPressure(double rho, double cp, double speed)` → `double`.

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.
**Method:** It takes half of the density times the coefficient times the square of the speed.

### powerLawFlow

`powerLawFlow(double c, double n, double dp)` → `double`.

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.
**Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### leakageArea

`leakageArea(double c, double n, double dpRef, double rho, double cd)` → `double`.

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.
**Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### superposeFlows

`superposeFlows(double qStack, double qWind, double n, double b)` → `double`.

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.
**Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### shermanGrimsrudFlow

`shermanGrimsrudFlow(double ela, double dt, double wind, double cStack, double cWind)` → `double`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.
**Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### enhancedFlow

`enhancedFlow(double c, double n, double dt, double wind, double cStack, double cWind, double shelter)` → `double`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.
**Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### airChangesPerHour

`airChangesPerHour(double flow, double volume)` → `double`.

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### powerLawFit

`powerLawFit(double[] dp, double[] q)` → `FitResult`.

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.
**Method:** It fits a straight line through the logarithms of the points by least squares.

### rc1TimeConstant

`rc1TimeConstant(double r, double c)` → `double`.

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.
**Method:** It multiplies the resistance by the heat capacity.

### rc1Steady

`rc1Steady(double r, double tOut, double q)` → `double`.

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.
**Method:** It adds the resistance times the heat input to the outside temperature.

### rc1Step

`rc1Step(double r, double c, double dt, double t0, double tOut, double q)` → `double`.

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.
**Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### rc1HeatForSetpoint

`rc1HeatForSetpoint(double r, double c, double dt, double t0, double tOut, double tSet)` → `double`.

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.
**Method:** It reverses the step formula to solve for the heat input.

### twoNodeSteady

`twoNodeSteady(TwoNode net, double tOut, double qAir, double qMass, double[] out)` → `void`.

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It solves the two heat balance equations of the nodes for the steady state.

### twoNodeTimeConstants

`twoNodeTimeConstants(TwoNode net, double[] out)` → `void`.

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### twoNodeStep

`twoNodeStep(TwoNode net, double dt, double[] state, double tOut, double qAir, double qMass, double[] out)` → `void`.

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It uses the exact solution of the two linked equations over the step.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### degreeDayRegression

`degreeDayRegression(double[] tMean, double[] energy, double base, int kind)` → `DegreeDayRegressionResult`.

Reads matching temperature and energy slices; writes intercept, slope and R squared.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### variableBaseFit

`variableBaseFit(double[] tMean, double[] energy, int kind, double baseLo, double baseHi, long steps)` → `VariableBaseFitResult`.

Reads matching temperature and energy slices; writes base, intercept, slope and R squared.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### achFromDecaySeries

`achFromDecaySeries(double[] times, double[] conc, double cOut)` → `double`.

Reads matching time and concentration slices; writes the decay rate per time unit.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### degreeDaysHitchinMonths

`degreeDaysHitchinMonths(double[] months, double base, double k, int kind)` → `double`.

Reads n pairs [mean temperature, days]; writes their Hitchin degree-day sum.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddSingleSineHorizontal

`cddSingleSineHorizontal(double tMin, double tMax, double base, double upper)` → `double`.

Cooling degree days with the temperature capped at `upper` (horizontal cutoff). One temperature unit throughout; the result is in degree days.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddSingleSineVertical

`cddSingleSineVertical(double tMin, double tMax, double base, double upper)` → `double`.

Cooling degree days with no contribution while temperature exceeds `upper`. One temperature unit throughout; the result is in degree days.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddDoubleSineHorizontal

`cddDoubleSineHorizontal(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddDoubleSineVertical

`cddDoubleSineVertical(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

Mean of vertical cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### hddSingleTriangle

`hddSingleTriangle(double tMin, double tMax, double base)` → `double`.

See the core `hdd_single_triangle` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### hddDoubleTriangle

`hddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

See the core `hdd_double_triangle` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddSingleTriangle

`cddSingleTriangle(double tMin, double tMax, double base)` → `double`.

See the core `cdd_single_triangle` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddDoubleTriangle

`cddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

See the core `cdd_double_triangle` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### achFromDecay

`achFromDecay(double c0, double c1, double cOut, double dt)` → `double`.

See the core `ach_from_decay` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### achFromConstantInjection

`achFromConstantInjection(double rate, double conc, double cOut, double volume)` → `double`.

See the core `ach_from_constant_injection` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### hddMonthlyHitchin

`hddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

See the core `hdd_monthly_hitchin` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### cddMonthlyHitchin

`cddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

See the core `cdd_monthly_hitchin` contract.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### iso137905r1cStepCn

`iso137905r1cStepCn(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

Returns the decoded error category or its C name.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### iso137905r1cStepExact

`iso137905r1cStepExact(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

Returns the decoded error category or its C name.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### iso137905r1cDemandCn

`iso137905r1cDemandCn(FiveROneC building, double dt, double mass, FiveROneCInput input, double setAir)` → `double`.

Returns the decoded error category or its C name.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### iso13790GainSplit

`iso13790GainSplit(double phiInt, double phiSol, double airFraction, double aM, double aT, double hW, double hSurface, double[] out)` → `void`.

Splits internal and solar gains into the air, surface and mass shares.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rcNetworkSteady

`rcNetworkSteady(double[] capacitance, double[] gOut, double[] g, double tOut, double[] heat, double[] out)` → `void`.

Steady node temperatures of an N-node network.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rcNetworkTimeConstants

`rcNetworkTimeConstants(double[] capacitance, double[] gOut, double[] g, double[] out)` → `void`.

Time constants of an N-node network.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rcNetworkStepExact

`rcNetworkStepExact(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

Exact step of an N-node network.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rcNetworkStepCn

`rcNetworkStepCn(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

Crank-Nicolson step of an N-node network.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### windSpeedPowerLaw

`windSpeedPowerLaw(double speedRef, double zRef, double z, double alpha)` → `double`.

Returns the core `wind_speed_power_law` result in caller units.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### windSpeedLogLaw

`windSpeedLogLaw(double speedRef, double zRef, double z, double z0)` → `double`.

Returns the core `wind_speed_log_law` result in caller units.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### windSpeedSite

`windSpeedSite(double speedMet, double zMet, double alphaMet, double deltaMet, double z, double alpha, double delta)` → `double`.

Returns the core `wind_speed_site` result in caller units.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### windPressureAtHeight

`windPressureAtHeight(double rho, double cp, double speedRef, double zRef, double z, double alpha)` → `double`.

Returns the core `wind_pressure_at_height` result in caller units.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### neutralLevel

`neutralLevel(double[] leaks, double rhoOut, double g, double tIn, double tOut)` → `double`.

Returns the core `neutral_level` result; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### degreeDaysFromBins

`degreeDaysFromBins(double[] binTemps, double[] hours, double base, int kind)` → `double`.

Returns the core `degree_days_from_bins` result; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### binEnergy

`binEnergy(double[] binTemps, double[] hours, double ua, double balance, double efficiency)` → `double`.

Returns the core `bin_energy` result; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rc1Simulate

`rc1Simulate(double r, double c, double dt, double t0, double[] tOut, double[] q, double[] out)` → `void`.

Calls core `rc1_simulate`; output buffers follow core write semantics; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### rc1HeatForSetpoints

`rc1HeatForSetpoints(double r, double c, double dt, double t0, double[] tOut, double[] tSet, double[] out)` → `void`.

Calls core `rc1_heat_for_setpoints`; output buffers follow core write semantics; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### temperatureBins

`temperatureBins(double[] temps, double lowest, double width, double[] out)` → `void`.

Calls core `temperature_bins`; output buffers follow core write semantics; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### stackFlows

`stackFlows(double[] leaks, double rhoOut, double g, double tIn, double tOut, double[] out)` → `double`.

Calls core `stack_flows`; output buffers follow core write semantics; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### twoNodeSimulate

`twoNodeSimulate(TwoNode net, double dt, double[] state, double[] tOut, double[] qAir, double[] qMass, double[] out)` → `void`.

Calls core `two_node_simulate`; output buffers follow core write semantics; lengths count records.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### version

`version()` → `String`.

Returns the library version text.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### errorKind

`errorKind(int code)` → `EnergyBasicException.Kind`.

Returns the decoded error category or its C name.

Inputs use the units and flat array order described above. The result is in the same consistent units.

### errorKindName

`errorKindName(int code)` → `String`.

Returns the decoded error category or its C name.

Inputs use the units and flat array order described above. The result is in the same consistent units.

## Release notes

0.1.0: Java 22 bindings for all C header functions, with double and single precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
