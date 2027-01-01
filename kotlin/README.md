# ricemath-energy-basic for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This package lets a Kotlin program call the energy functions of this library. It is a thin layer over the Java package: the Kotlin functions make no calculation and make no native call. They pass each call to the Java classes, which call the C library. Each function has named arguments, and a result has field names.

It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

You build the package from the source folder with `javac` and `kotlinc`. You need Java 22 or later, Kotlin, and the shared library of the C package (`libricemath_energy_basic_capi.so` on Linux).

```sh
cargo build --release -p ricemath-energy-basic-capi
mkdir -p build/java build/kotlin
javac --release 22 -parameters -d build/java java/src/main/java/com/ricemath/energybasic/*.java
kotlinc -jvm-target 22 -java-parameters -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/energybasic/kotlin/*.kt
```

Put `build/kotlin`, `build/java` and `kotlin-stdlib.jar` of your Kotlin install on the class path. Set `ricemath.energy-basic.lib` to the shared library file.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.energybasic.kotlin.balancePoint

fun main() {
    println(balancePoint(tSet = 20.0, gains = 500.0, ua = 250.0))
}
```

Compile it and run it:

```sh
kotlinc -jvm-target 22 -cp build/kotlin:build/java -d build/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib=/absolute/path/libricemath_energy_basic_capi.so -cp build/example:build/kotlin:build/java:/path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
18.0
```

## Read an error

```kotlin
try {
    hddMean(Double.NaN, 20.0, 18.0)
} catch (error: EnergyBasicException) {
    println(error.kind())   // INVALID_INPUT
    println(error.field())  // t_min
    println(error.reason()) // must be finite
}
```

Import `com.ricemath.energybasic.kotlin.EnergyBasicException` for this example. The error is unchecked. `kind()` tells the kind of the error, `field()` tells the name of the input that the library refused, and `reason()` tells why. `position()` is the position of the input in the C call, from zero. A calculation gives a value or throws this error. It never gives a status number.

## Read a result with a standard deviation

Each function that takes plain numbers also has a form that takes `Measured` inputs. Make an input with `measured(value, stdDev)`. The standard deviation is 0.0 when you leave it out, so the input is exact. The form gives a `MeasuredResult`.

```kotlin
val result = balancePoint(measured(20.0), measured(500.0), measured(250.0, stdDev = 0.5))
println(result.value())     // the value
println(result.stdDev())    // the standard deviation of the value
println(result.warnings())  // empty, or one near_limit warning that names the input
```

A result has a note. The note is `none`, `near_limit` or `unavailable`. A `near_limit` note means that an input is close to a limit of the method: the value is there, and `warnings()` names the input. An `unavailable` result has no value, and `value()` and `stdDev()` throw an error with the reason. Call `isAvailable()` first when you do not want an error. The `Propagate` form of a function takes arrays of values and standard deviations, and an optional correlation matrix `corr`, and gives one `MeasuredResult` for each output.

## Types and units

Use `Double` and `DoubleArray` for double precision, and `Float` and `FloatArray` for single precision. Use one consistent set of units in each call. The table gives the unit of each input and of the result. A name that ends in `F32` is a single precision record. Array results use an array that you pass in; the call fills it.

## Functions

Each line of the table is one function. The `float` form and the `Measured` form are on the same line as the double form.

<!-- functions:start -->

| Call and forms | Inputs with units | Result with unit |
| --- | --- | --- |
| `achFromConstantInjection(rate: Double, conc: Double, cOut: Double, volume: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `achFromConstantInjectionPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `rate`, `conc`, `cOut`, `volume` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `achFromDecay(c0: Double, c1: Double, cOut: Double, dt: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `achFromDecayPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `c0`, `c1`, `cOut`, `dt` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `achFromDecaySeries(times: DoubleArray, conc: DoubleArray, cOut: Double)` returns `Double`. Forms: Double, Float. | `times`, `conc`, `cOut` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `airChangesPerHour(flow: Double, volume: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `airChangesPerHourPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). | Air changes per hour. |
| `balancePoint(tSet: Double, gains: Double, ua: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `balancePointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). | The balance point, in the temperature unit of `t_set`. |
| `binEnergy(binTemps: DoubleArray, hours: DoubleArray, ua: Double, balance: Double, efficiency: Double)` returns `Double`. Forms: Double, Float. | `binTemps`, `hours`, `ua`, `balance`, `efficiency` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddDoubleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. |
| `cddDoubleSineHorizontal(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddDoubleSineHorizontalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `tMinNext`, `base`, `upper` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddDoubleSineVertical(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddDoubleSineVerticalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `tMinNext`, `base`, `upper` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `tMinNext`, `base` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddHourly(temps: DoubleArray, base: Double)` returns `Double`. Forms: Double, Float. | `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit. | Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24. |
| `cddMean(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. |
| `cddMetOffice(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. |
| `cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddMonthlyErbsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit. | Degree days for the whole month, in the unit of the temperatures. |
| `cddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddMonthlyHitchinPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMean`, `base`, `k`, `days` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddSingleSine(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddSingleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. |
| `cddSingleSineHorizontal(tMin: Double, tMax: Double, base: Double, upper: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddSingleSineHorizontalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `base`, `upper` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddSingleSineVertical(tMin: Double, tMax: Double, base: Double, upper: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddSingleSineVerticalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `base`, `upper` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `cddSingleTriangle(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `cddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `base` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `degreeDayEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). | Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). |
| `degreeDayRegression(tMean: DoubleArray, energy: DoubleArray, base: Double, kind: Int)` returns `DegreeDayRegressionResult`. Forms: Double, Float. | `tMean`, `energy`, `base`, `kind` (in the units that you use for the call) | `DegreeDayRegressionResult`, in the unit of the inputs |
| `degreeDaySum(days: DoubleArray, base: Double, kind: Int, method: Int)` returns `Double`. Forms: Double, Float. | `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit. | The sum of the degree days of all days, in the unit of the inputs. |
| `degreeDaysFromBins(binTemps: DoubleArray, hours: DoubleArray, base: Double, kind: Int)` returns `Double`. Forms: Double, Float. | `binTemps`, `hours`, `base`, `kind` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `degreeDaysHitchinMonths(months: DoubleArray, base: Double, k: Double, kind: Int)` returns `Double`. Forms: Double, Float. | `months`, `base`, `k`, `kind` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `enhancedFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. | An air flow, in the flow unit of `c`. |
| `errorKind(code: Int)` returns `ErrorKind`. Forms: Double. | `code` (in the units that you use for the call) | `ErrorKind`, in the unit of the inputs |
| `errorKindName(code: Int)` returns `String`. Forms: Double. | `code` (in the units that you use for the call) | `String`, in the unit of the inputs |
| `hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddDoubleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. |
| `hddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `tMinNext`, `base` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `hddHourly(temps: DoubleArray, base: Double)` returns `Double`. Forms: Double, Float. | `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit. | Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24. |
| `hddMean(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. |
| `hddMetOffice(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. |
| `hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddMonthlyErbsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit. | Degree days for the whole month, in the unit of the temperatures. |
| `hddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddMonthlyHitchinPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMean`, `base`, `k`, `days` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `hddSingleSine(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddSingleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. |
| `hddSingleTriangle(tMin: Double, tMax: Double, base: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `hddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `tMin`, `tMax`, `base` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0). | `(heat_kwh, energy_kwh)`. |
| `heatingEnergyYear(meanTemperatures: DoubleArray, dailySigmas: DoubleArray, leapYear: Boolean, tSet: Double, gains: Double, ua: Double, efficiency: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump). | A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`. |
| `iso137905r1cDemandCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput, setAir: Double)` returns `Double`. Forms: Double, Float. | The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C). | The power in W. A positive value is heating. A negative value is cooling. |
| `iso137905r1cStepCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput)` returns `FiveROneCState`. Forms: Double, Float. | The same as `iso13790_5r1c_step_exact`. | The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C. |
| `iso137905r1cStepExact(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput)` returns `FiveROneCState`. Forms: Double, Float. | `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W). | A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`. |
| `iso13790GainSplit(phiInt: Double, phiSol: Double, airFraction: Double, aM: Double, aT: Double, hW: Double, hSurface: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float, Measured, Propagate. Propagate call: `iso13790GainSplitPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them. | `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node. |
| `leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `leakageAreaPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area). | An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3. |
| `neutralLevel(leaks: DoubleArray, rhoOut: Double, g: Double, tIn: Double, tOut: Double)` returns `Double`. Forms: Double, Float. | `leaks`, `rhoOut`, `g`, `tIn`, `tOut` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `powerLawFit(dp: DoubleArray, q: DoubleArray)` returns `FitResult`. Forms: Double, Float. | `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0). | A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit). |
| `powerLawFlow(c: Double, n: Double, dp: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `powerLawFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa). | The air flow. It has the sign of `dp` and it is 0 when `dp` is 0. |
| `rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `rc1HeatForSetpointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite. | A constant heat input, for example in W. A negative value means cooling. |
| `rc1HeatForSetpoints(r: Double, c: Double, dt: Double, t0: Double, tOut: DoubleArray, tSet: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `r`, `c`, `dt`, `t0`, `tOut`, `tSet`, `out` (in the units that you use for the call) | `Unit`, in the unit of the inputs |
| `rc1Simulate(r: Double, c: Double, dt: Double, t0: Double, tOut: DoubleArray, q: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `r`, `c`, `dt`, `t0`, `tOut`, `q`, `out` (in the units that you use for the call) | `Unit`, in the unit of the inputs |
| `rc1Steady(r: Double, tOut: Double, q: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `rc1SteadyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling). | A temperature, in the unit of `t_out`. |
| `rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `rc1StepPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite. | The temperature at the end of the step, in the unit of `t0`. |
| `rc1TimeConstant(r: Double, c: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `rc1TimeConstantPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K). | A time, in seconds when you use the units above. |
| `rcNetworkSteady(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node). | `out` holds the steady temperature of each node in deg C. |
| `rcNetworkStepCn(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | The same as `rc_network_step_exact`. | `out` holds the node temperatures after `dt`, in deg C. |
| `rcNetworkStepExact(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node). | `out` holds the node temperatures after `dt`, in deg C. |
| `rcNetworkTimeConstants(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`. | `out` holds `n` time constants in seconds, from the largest to the smallest. |
| `shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `shermanGrimsrudFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. | An air flow, in the flow unit of your coefficients. |
| `stackFlows(leaks: DoubleArray, rhoOut: Double, g: Double, tIn: Double, tOut: Double, out: DoubleArray)` returns `Double`. Forms: Double, Float. | `leaks`, `rhoOut`, `g`, `tIn`, `tOut`, `out` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `stackPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin). | A pressure difference, in pascals when you use the units above. |
| `superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `superposeFlowsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice). | The combined flow, in the unit of the inputs. With no wind it equals `q_stack`. |
| `temperatureBins(temps: DoubleArray, lowest: Double, width: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `temps`, `lowest`, `width`, `out` (in the units that you use for the call) | `Unit`, in the unit of the inputs |
| `twoNodeSimulate(net: TwoNode, dt: Double, state: DoubleArray, tOut: DoubleArray, qAir: DoubleArray, qMass: DoubleArray, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `net`, `dt`, `state`, `tOut`, `qAir`, `qMass`, `out` (in the units that you use for the call) | `Unit`, in the unit of the inputs |
| `twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite. | A pair `[air, mass]` of temperatures, in the unit of `t_out`. |
| `twoNodeStep(net: TwoNode, dt: Double, state: DoubleArray, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite. | A pair `[air, mass]` of temperatures at the end of the step. |
| `twoNodeTimeConstants(net: TwoNode, out: DoubleArray)` returns `Unit`. Forms: Double, Float. | `net` (the `TwoNode` value, all fields finite). | A pair `[long, short]` of times, in seconds when you use J/K and W/K. |
| `uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `uaFromEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). | The heat loss coefficient. Wh and kelvin days give W/K. |
| `variableBaseFit(tMean: DoubleArray, energy: DoubleArray, kind: Int, baseLo: Double, baseHi: Double, steps: Long)` returns `VariableBaseFitResult`. Forms: Double, Float. | `tMean`, `energy`, `kind`, `baseLo`, `baseHi`, `steps` (in the units that you use for the call) | `VariableBaseFitResult`, in the unit of the inputs |
| `version()` returns `String`. Forms: Double. | none (in the units that you use for the call) | `String`, in the unit of the inputs |
| `windPressure(rho: Double, cp: Double, speed: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `windPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s). | A pressure difference, in pascals when you use the units above. |
| `windPressureAtHeight(rho: Double, cp: Double, speedRef: Double, zRef: Double, z: Double, alpha: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `windPressureAtHeightPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `rho`, `cp`, `speedRef`, `zRef`, `z`, `alpha` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `windSpeedLogLaw(speedRef: Double, zRef: Double, z: Double, z0: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `windSpeedLogLawPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `speedRef`, `zRef`, `z`, `z0` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `windSpeedPowerLaw(speedRef: Double, zRef: Double, z: Double, alpha: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `windSpeedPowerLawPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `speedRef`, `zRef`, `z`, `alpha` (in the units that you use for the call) | `Double`, in the unit of the inputs |
| `windSpeedSite(speedMet: Double, zMet: Double, alphaMet: Double, deltaMet: Double, z: Double, alpha: Double, delta: Double)` returns `Double`. Forms: Double, Float, Measured, Propagate. Propagate call: `windSpeedSitePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`. | `speedMet`, `zMet`, `alphaMet`, `deltaMet`, `z`, `alpha`, `delta` (in the units that you use for the call) | `Double`, in the unit of the inputs |

### hddMean

`hddMean(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### cddMean

`cddMean(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### hddMetOffice

`hddMetOffice(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### cddMetOffice

`cddMetOffice(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### hddSingleSine

`hddSingleSine(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

### cddSingleSine

`cddSingleSine(tMin: Double, tMax: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

### hddDoubleSine

`hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

### cddDoubleSine

`cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

### hddHourly

`hddHourly(temps: DoubleArray, base: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

### cddHourly

`cddHourly(temps: DoubleArray, base: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

### degreeDaySum

`degreeDaySum(days: DoubleArray, base: Double, kind: Int, method: Int)` returns `Double`.

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.

### hddMonthlyErbs

`hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double)` returns `Double`.

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

### cddMonthlyErbs

`cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double)` returns `Double`.

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

### balancePoint

`balancePoint(tSet: Double, gains: Double, ua: Double)` returns `Double`.

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.

### degreeDayEnergy

`degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double)` returns `Double`.

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.

### uaFromEnergy

`uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double)` returns `Double`.

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.

### heatingEnergyYear

`heatingEnergyYear(meanTemperatures: DoubleArray, dailySigmas: DoubleArray, leapYear: Boolean, tSet: Double, gains: Double, ua: Double, efficiency: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the heating energy of a building for a whole year, when you know the mean outside temperature of each month. Use it to get the complete answer in one call.
**Inputs:** twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump).
**Result:** A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.
**It fails when:** An input is not finite or outside its range. The error names the argument; for the arrays it names the month number. Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.

### heatingEnergyFromDegreeDays

`heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the heat and the energy of a year, when you know its degree days already.
**Inputs:** `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0).
**Result:** `(heat_kwh, energy_kwh)`.
**It fails when:** An input is not finite or outside its range, or the result is not finite.

### stackPressure

`stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double)` returns `Double`.

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.

### windPressure

`windPressure(rho: Double, cp: Double, speed: Double)` returns `Double`.

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.

### powerLawFlow

`powerLawFlow(c: Double, n: Double, dp: Double)` returns `Double`.

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.

### leakageArea

`leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double)` returns `Double`.

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.

### superposeFlows

`superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double)` returns `Double`.

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.

### shermanGrimsrudFlow

`shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double)` returns `Double`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.

### enhancedFlow

`enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double)` returns `Double`.

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.

### airChangesPerHour

`airChangesPerHour(flow: Double, volume: Double)` returns `Double`.

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.

### powerLawFit

`powerLawFit(dp: DoubleArray, q: DoubleArray)` returns `FitResult`.

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.

### rc1TimeConstant

`rc1TimeConstant(r: Double, c: Double)` returns `Double`.

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.

### rc1Steady

`rc1Steady(r: Double, tOut: Double, q: Double)` returns `Double`.

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.

### rc1Step

`rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double)` returns `Double`.

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.

### rc1HeatForSetpoint

`rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double)` returns `Double`.

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.

### twoNodeSteady

`twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### twoNodeTimeConstants

`twoNodeTimeConstants(net: TwoNode, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### twoNodeStep

`twoNodeStep(net: TwoNode, dt: Double, state: DoubleArray, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### balancePointU

`balancePoint(tSet: Measured, gains: Measured, ua: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `balance_point`.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** The balance point, in the temperature unit of `t_set`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### balancePointPropagate

`balancePointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** The balance point, in the temperature unit of `t_set`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### degreeDayEnergyU

`degreeDayEnergy(ua: Measured, degreeDays: Measured, efficiency: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `degree_day_energy`.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### degreeDayEnergyPropagate

`degreeDayEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### uaFromEnergyU

`uaFromEnergy(energy: Measured, degreeDays: Measured, efficiency: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `ua_from_energy`.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** The heat loss coefficient. Wh and kelvin days give W/K. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### uaFromEnergyPropagate

`uaFromEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** The heat loss coefficient. Wh and kelvin days give W/K. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddSingleTriangleU

`hddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `hdd_single_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddSingleTrianglePropagate

`hddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddSingleTriangleU

`cddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `cdd_single_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddSingleTrianglePropagate

`cddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddDoubleTriangleU

`hddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `hdd_double_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddDoubleTrianglePropagate

`hddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddDoubleTriangleU

`cddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `cdd_double_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddDoubleTrianglePropagate

`cddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddMeanU

`hddMean(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `hdd_mean`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddMeanPropagate

`hddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddMeanU

`cddMean(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `cdd_mean`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddMeanPropagate

`cddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddMetOfficeU

`hddMetOffice(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `hdd_met_office`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### hddMetOfficePropagate

`hddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddMetOfficeU

`cddMetOffice(tMin: Measured, tMax: Measured, base: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `cdd_met_office`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### cddMetOfficePropagate

`cddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### shermanGrimsrudFlowU

`shermanGrimsrudFlow(ela: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** An air flow, in the flow unit of your coefficients. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### shermanGrimsrudFlowPropagate

`shermanGrimsrudFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** An air flow, in the flow unit of your coefficients. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### enhancedFlowU

`enhancedFlow(c: Measured, n: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured, shelter: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `enhanced_flow`.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** An air flow, in the flow unit of `c`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### enhancedFlowPropagate

`enhancedFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** An air flow, in the flow unit of `c`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### airChangesPerHourU

`airChangesPerHour(flow: Measured, volume: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `air_changes_per_hour`.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### airChangesPerHourPropagate

`airChangesPerHourPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### achFromDecayU

`achFromDecay(c0: Measured, c1: Measured, cOut: Measured, dt: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `ach_from_decay`.
**Inputs:** `c0` and `c1` (start and end tracer concentrations), `c_out` (outdoor concentration, in the same unit) and `dt` (elapsed time in hours, greater than 0). Both indoor concentrations must exceed `c_out`. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### achFromDecayPropagate

`achFromDecayPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.
**Inputs:** `c0` and `c1` (start and end tracer concentrations), `c_out` (outdoor concentration, in the same unit) and `dt` (elapsed time in hours, greater than 0). Both indoor concentrations must exceed `c_out`. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### achFromConstantInjectionU

`achFromConstantInjection(rate: Measured, conc: Measured, cOut: Measured, volume: Measured)` returns `MeasuredResult`.

This form takes `Measured` inputs and returns a `MeasuredResult`.

**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.
**Inputs:** `rate` (tracer amount per hour, greater than 0), `conc` and `c_out` (indoor and outdoor tracer amount per volume, with `conc` greater than `c_out`) and `volume` (room volume, greater than 0). Use matching tracer and volume units. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### achFromConstantInjectionPropagate

`achFromConstantInjectionPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null)` returns `Array<MeasuredResult>`.

**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.
**Inputs:** `rate` (tracer amount per hour, greater than 0), `conc` and `c_out` (indoor and outdoor tracer amount per volume, with `conc` greater than `c_out`) and `volume` (room volume, greater than 0). Use matching tracer and volume units. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.

### rcNetworkSteady

`rcNetworkSteady(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.
**Inputs:** `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node).
**Result:** `out` holds the steady temperature of each node in deg C.
**It fails when:** `n` is 0 or above 8, an input is not finite, a conductance or capacitance is negative, or no steady state exists (No Value).

### rcNetworkTimeConstants

`rcNetworkTimeConstants(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Gives the time constants of the network: how fast each mode of the network settles.
**Inputs:** `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`.
**Result:** `out` holds `n` time constants in seconds, from the largest to the smallest.
**It fails when:** Same as `rc_network_steady`.

### rcNetworkStepExact

`rcNetworkStepExact(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.
**Inputs:** `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node).
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** `dt` is negative, or as for `rc_network_steady`.

### rcNetworkStepCn

`rcNetworkStepCn(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray)` returns `Unit`.

**In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.
**Inputs:** The same as `rc_network_step_exact`.
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** Same as `rc_network_step_exact`.

### iso137905r1cStepExact

`iso137905r1cStepExact(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput)` returns `FiveROneCState`.

**In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.
**Inputs:** `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W).
**Result:** A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`.
**It fails when:** `dt` is negative, a conductance or the capacity is not positive, or an input is not finite.

### iso137905r1cStepCn

`iso137905r1cStepCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput)` returns `FiveROneCState`.

**In plain words:** The same step with the Crank-Nicolson method.
**Inputs:** The same as `iso13790_5r1c_step_exact`.
**Result:** The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C.
**It fails when:** Same as `iso13790_5r1c_step_exact`.

### iso137905r1cDemandCn

`iso137905r1cDemandCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput, setAir: Double)` returns `Double`.

**In plain words:** Gives the heat power that keeps the air at a set temperature over one step.
**Inputs:** The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C).
**Result:** The power in W. A positive value is heating. A negative value is cooling.
**It fails when:** Same as `iso13790_5r1c_step_exact`.

### iso13790GainSplit

`iso13790GainSplit(phiInt: Double, phiSol: Double, airFraction: Double, aM: Double, aT: Double, hW: Double, hSurface: Double, out: DoubleArray)` returns `Unit`.

**In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.
**Inputs:** `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them.
**Result:** `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node.
**It fails when:** An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not positive, `a_m` is more than `a_t`, `h_w` is negative or `h_surface` is not positive. The call gives a status other than 0 and names the first bad input.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel

<!-- functions:end -->

## Release notes

Build the package from this source folder with the steps above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
