# ricemath-energy-basic for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)


This package calls the ricemath-energy-basic C library from Swift 6 on Linux. It counts heating and cooling degree days, finds balance points and heating energy, and solves simple room heat models (one node, two nodes, five resistances and one capacitance, and RC networks). It also gives air flow, wind and stack pressure, and air change functions.

Each function has a `Double` form and a `Float` form. Each function that has an uncertain form also takes `Measured` inputs (a value and its standard deviation) and returns a standard deviation and a note. A call that fails throws an `EnergyBasicError`. The parts for iPhone and Mac are not in this release.

The package is not on a Swift package index. Build it from the source of this project.

## Install

1. Install Swift 6 for Linux and Rust with `cargo`.
2. Build the C library from the root folder of the project:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

This makes `target/release/libricemath_energy_basic_capi.so`.

3. Use a path dependency on the `swift/` folder in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "../ricemath-energy-basic/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathEnergyBasic", package: "swift"),
    ]),
]
```

4. Tell the linker where the C library is, and build:

```sh
swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

## Complete example

```swift
import RiceMathEnergyBasic

do {
    let dd = try hddMean(tMin: 2.0, tMax: 10.0, base: 15.5)
    print("hddMean = \(dd)")
    let u = try hddMean(
        tMin: Measured(2.0, stdDev: 0.5), tMax: Measured(10.0, stdDev: 0.5),
        base: Measured(15.5, stdDev: 0.0))
    print("uncertain: value \(u.value), std dev \(u.stdDev), note \(u.note)")
    _ = try hddMean(tMin: 10.0, tMax: 2.0, base: 15.5)
} catch let error as EnergyBasicError {
    print("error: \(error.kind), field \(error.field), code \(error.code)")
}
```

The program prints:

```text
hddMean = 9.5
uncertain: value 9.5, std dev 0.3535533905932738, note 0
error: invalidInput, field t_max, code 513
```

## Read an error

Each function that can fail has `throws`. The error is an `EnergyBasicError`. Its `kind` is one of `invalidInput`, `noValue`, `nullPointer`, `panic` and `unknownError`. Its `field` is the name of the input at fault (for example `t_max`), `argumentPosition` is the zero-based position of that input, `reason` is a short text, and `code` is the status code of the C library.

```swift
do {
    _ = try hddMean(tMin: 10.0, tMax: 2.0, base: 15.5)
} catch let error as EnergyBasicError {
    print(error.kind, error.field)
}
```

A function that takes an array with a fixed length (for example the two values of `state`) throws `invalidInput` when the length is wrong.

## Read a result with a standard deviation

A call with `Measured` inputs gives a `MeasuredOut`: `value`, `stdDev` (the standard deviation, in the unit of the value) and `note`. A `note` of 0 means nothing to report. Otherwise the kind is `note & 255`: 1 means a value is valid but an input is near a limit, and 2 means that value and standard deviation are not a number. The input position is `(note >> 8) - 1`. Call `noteText(note)` for the text.

A call with `Propagate` in its name takes arrays of values and standard deviations (and an optional correlation matrix in row-major order). It gives a `Propagated` value with `values`, `stdDevs`, `notes` and, when you ask for it with `gradient: true`, the partial derivatives.

## Function table

Each line is one function. The `Float` form and the uncertain forms have the same name and share the line. A `Measured` form takes `Measured` for each real input. A `Propagate` form has `Propagate` after the name.

<!-- BEGIN functions (generated by tools/gen_swift.py) -->
| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `degreeDayRegression(tMean: [Double], energy: [Double], base: Double, kind: Int32) throws -> (intercept: Double, slope: Double, rSquared: Double)` | See the call. | See the call. | Double, Float |
| `variableBaseFit(tMean: [Double], energy: [Double], kind: Int32, baseLo: Double, baseHi: Double, steps: Int) throws -> (baseOut: Double, intercept: Double, slope: Double, rSquared: Double)` | See the call. | See the call. | Double, Float |
| `achFromDecaySeries(times: [Double], conc: [Double], cOut: Double) throws -> Double` | See the call. | See the call. | Double, Float |
| `degreeDaysHitchinMonths(months: [Double], base: Double, k: Double, kind: Int32) throws -> Double` | See the call. | See the call. | Double, Float |
| `twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double) throws -> [Double]` | `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite. | A pair `[air, mass]` of temperatures, in the unit of `t_out`. | Double, Float |
| `twoNodeTimeConstants(net: TwoNode) throws -> [Double]` | `net` (the `TwoNode` value, all fields finite). | A pair `[long, short]` of times, in seconds when you use J/K and W/K. | Double, Float |
| `twoNodeStep(net: TwoNode, dt: Double, state: [Double], tOut: Double, qAir: Double, qMass: Double) throws -> [Double]` | `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite. | A pair `[air, mass]` of temperatures at the end of the step. | Double, Float |
| `powerLawFit(dp: [Double], q: [Double]) throws -> FitResult` | `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0). | A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit). | Double, Float |
| `hddHourly(temps: [Double], base: Double) throws -> Double` | `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit. | Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24. | Double, Float |
| `cddHourly(temps: [Double], base: Double) throws -> Double` | `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit. | Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24. | Double, Float |
| `degreeDaySum(days: [Double], base: Double, kind: Int32, method: Int32) throws -> Double` | `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit. | The sum of the degree days of all days, in the unit of the inputs. | Double, Float |
| `hddMean(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. | Double, Float, measured, propagate |
| `cddMean(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. | Double, Float, measured, propagate |
| `hddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. | Double, Float, measured, propagate |
| `cddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. | Double, Float, measured, propagate |
| `hddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. | Double, Float, measured, propagate |
| `cddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. | Double, Float, measured, propagate |
| `hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. | Double, Float, measured, propagate |
| `cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double` | `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. | Degree days, in the unit of the inputs. | Double, Float, measured, propagate |
| `cddSingleSineHorizontal(tMin: Double, tMax: Double, base: Double, upper: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddSingleSineVertical(tMin: Double, tMax: Double, base: Double, upper: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddDoubleSineHorizontal(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddDoubleSineVertical(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double` | `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit. | Degree days for the whole month, in the unit of the temperatures. | Double, Float, measured, propagate |
| `cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double` | `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit. | Degree days for the whole month, in the unit of the temperatures. | Double, Float, measured, propagate |
| `balancePoint(tSet: Double, gains: Double, ua: Double) throws -> Double` | `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). | The balance point, in the temperature unit of `t_set`. | Double, Float, measured, propagate |
| `degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double) throws -> Double` | `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). | Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). | Double, Float, measured, propagate |
| `uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double) throws -> Double` | `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). | The heat loss coefficient. Wh and kelvin days give W/K. | Double, Float, measured, propagate |
| `rc1TimeConstant(r: Double, c: Double) throws -> Double` | `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K). | A time, in seconds when you use the units above. | Double, Float, measured, propagate |
| `rc1Steady(r: Double, tOut: Double, q: Double) throws -> Double` | `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling). | A temperature, in the unit of `t_out`. | Double, Float, measured, propagate |
| `rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double) throws -> Double` | `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite. | The temperature at the end of the step, in the unit of `t0`. | Double, Float, measured, propagate |
| `rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double) throws -> Double` | `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite. | A constant heat input, for example in W. A negative value means cooling. | Double, Float, measured, propagate |
| `shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double) throws -> Double` | `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. | An air flow, in the flow unit of your coefficients. | Double, Float, measured, propagate |
| `enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double) throws -> Double` | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. | An air flow, in the flow unit of `c`. | Double, Float, measured, propagate |
| `airChangesPerHour(flow: Double, volume: Double) throws -> Double` | `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). | Air changes per hour. | Double, Float, measured, propagate |
| `stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double) throws -> Double` | `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin). | A pressure difference, in pascals when you use the units above. | Double, Float, measured, propagate |
| `windPressure(rho: Double, cp: Double, speed: Double) throws -> Double` | `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s). | A pressure difference, in pascals when you use the units above. | Double, Float, measured, propagate |
| `powerLawFlow(c: Double, n: Double, dp: Double) throws -> Double` | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa). | The air flow. It has the sign of `dp` and it is 0 when `dp` is 0. | Double, Float, measured, propagate |
| `leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double) throws -> Double` | `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area). | An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3. | Double, Float, measured, propagate |
| `superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double) throws -> Double` | `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice). | The combined flow, in the unit of the inputs. With no wind it equals `q_stack`. | Double, Float, measured, propagate |
| `hddSingleTriangle(tMin: Double, tMax: Double, base: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `hddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddSingleTriangle(tMin: Double, tMax: Double, base: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `achFromDecay(c0: Double, c1: Double, cOut: Double, dt: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `achFromConstantInjection(rate: Double, conc: Double, cOut: Double, volume: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `hddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `cddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `iso137905r1cStepCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput) throws -> FiveROneCState` | The same as `iso13790_5r1c_step_exact`. | The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C. | Double, Float |
| `iso137905r1cStepExact(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput) throws -> FiveROneCState` | `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W). | A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`. | Double, Float |
| `iso137905r1cDemandCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput, setAir: Double) throws -> Double` | The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C). | The power in W. A positive value is heating. A negative value is cooling. | Double, Float |
| `heatingEnergyYear(meanTemperatures: [Double], dailySigmas: [Double], leapYear: Bool, tSet: Double, gains: Double, ua: Double, efficiency: Double) throws -> HeatingYear` | twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump). | A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`. | Double, Float |
| `heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double) throws -> HeatingDegreeDays` | `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0). | `(heat_kwh, energy_kwh)`. | Double, Float |
| `iso13790GainSplit(phiInt: Double, phiSol: Double, airFraction: Double, aM: Double, aT: Double, hW: Double, hSurface: Double) throws -> [Double]` | `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them. | `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node. | Double, Float, measured, propagate |
| `rcNetworkSteady(capacitance: [Double], gOut: [Double], g: [Double], tOut: Double, heat: [Double]) throws -> [Double]` | `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node). | `out` holds the steady temperature of each node in deg C. | Double, Float |
| `rcNetworkTimeConstants(capacitance: [Double], gOut: [Double], g: [Double]) throws -> [Double]` | `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`. | `out` holds `n` time constants in seconds, from the largest to the smallest. | Double, Float |
| `rcNetworkStepExact(capacitance: [Double], gOut: [Double], g: [Double], dt: Double, state: [Double], tOut: Double, heat: [Double]) throws -> [Double]` | `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node). | `out` holds the node temperatures after `dt`, in deg C. | Double, Float |
| `rcNetworkStepCn(capacitance: [Double], gOut: [Double], g: [Double], dt: Double, state: [Double], tOut: Double, heat: [Double]) throws -> [Double]` | The same as `rc_network_step_exact`. | `out` holds the node temperatures after `dt`, in deg C. | Double, Float |
| `windSpeedPowerLaw(speedRef: Double, zRef: Double, z: Double, alpha: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `windSpeedLogLaw(speedRef: Double, zRef: Double, z: Double, z0: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `windSpeedSite(speedMet: Double, zMet: Double, alphaMet: Double, deltaMet: Double, z: Double, alpha: Double, delta: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `windPressureAtHeight(rho: Double, cp: Double, speedRef: Double, zRef: Double, z: Double, alpha: Double) throws -> Double` | See the call. | See the call. | Double, Float, measured, propagate |
| `neutralLevel(leaks: [Double], rhoOut: Double, g: Double, tIn: Double, tOut: Double) throws -> Double` | See the call. | See the call. | Double, Float |
| `degreeDaysFromBins(binTemps: [Double], hours: [Double], base: Double, kind: Int32) throws -> Double` | See the call. | See the call. | Double, Float |
| `binEnergy(binTemps: [Double], hours: [Double], ua: Double, balance: Double, efficiency: Double) throws -> Double` | See the call. | See the call. | Double, Float |
| `rc1Simulate(r: Double, c: Double, dt: Double, t0: Double, tOut: [Double], q: [Double], out: inout [Double]) throws` | See the call. | See the call. | Double, Float |
| `rc1HeatForSetpoints(r: Double, c: Double, dt: Double, t0: Double, tOut: [Double], tSet: [Double], out: inout [Double]) throws` | See the call. | See the call. | Double, Float |
| `temperatureBins(temps: [Double], lowest: Double, width: Double, out: inout [Double]) throws` | See the call. | See the call. | Double, Float |
| `stackFlows(leaks: [Double], rhoOut: Double, g: Double, tIn: Double, tOut: Double, out: inout [Double]) throws -> Double` | See the call. | See the call. | Double, Float |
| `twoNodeSimulate(net: TwoNode, dt: Double, state: [Double], tOut: [Double], qAir: [Double], qMass: [Double], out: inout [Double]) throws` | See the call. | See the call. | Double, Float |

## Functions

### airChangesPerHour

`airChangesPerHour(flow: Double, volume: Double) throws -> Double`

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### balancePoint

`balancePoint(tSet: Double, gains: Double, ua: Double) throws -> Double`

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.
**Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### cddDoubleSine

`cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### cddHourly

`cddHourly(temps: [Double], base: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is above the base and divides the total by 24.

### cddMean

`cddMean(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### cddMetOffice

`cddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### cddMonthlyErbs

`cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### cddSingleSine

`cddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is above the base over one full period.

### degreeDayEnergy

`degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double) throws -> Double`

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### degreeDaySum

`degreeDaySum(days: [Double], base: Double, kind: Int32, method: Int32) throws -> Double`

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.
**Method:** It calls the daily function that you chose for each day and adds the results.

### enhancedFlow

`enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double) throws -> Double`

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.
**Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### hddDoubleSine

`hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### hddHourly

`hddHourly(temps: [Double], base: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is below the base and divides the total by 24.

### hddMean

`hddMean(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### hddMetOffice

`hddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### hddMonthlyErbs

`hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### hddSingleSine

`hddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double`

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is below the base over one full period.

### leakageArea

`leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double) throws -> Double`

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.
**Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### powerLawFit

`powerLawFit(dp: [Double], q: [Double]) throws -> FitResult`

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.
**Method:** It fits a straight line through the logarithms of the points by least squares.

### powerLawFlow

`powerLawFlow(c: Double, n: Double, dp: Double) throws -> Double`

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.
**Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### rc1HeatForSetpoint

`rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double) throws -> Double`

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.
**Method:** It reverses the step formula to solve for the heat input.

### rc1Steady

`rc1Steady(r: Double, tOut: Double, q: Double) throws -> Double`

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.
**Method:** It adds the resistance times the heat input to the outside temperature.

### rc1Step

`rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double) throws -> Double`

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.
**Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### rc1TimeConstant

`rc1TimeConstant(r: Double, c: Double) throws -> Double`

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.
**Method:** It multiplies the resistance by the heat capacity.

### shermanGrimsrudFlow

`shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double) throws -> Double`

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.
**Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### stackPressure

`stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double) throws -> Double`

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies density, gravity and height by the relative temperature difference.

### superposeFlows

`superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double) throws -> Double`

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.
**Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### twoNodeSteady

`twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double) throws -> [Double]`

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It solves the two heat balance equations of the nodes for the steady state.

### twoNodeStep

`twoNodeStep(net: TwoNode, dt: Double, state: [Double], tOut: Double, qAir: Double, qMass: Double) throws -> [Double]`

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It uses the exact solution of the two linked equations over the step.

### twoNodeTimeConstants

`twoNodeTimeConstants(net: TwoNode) throws -> [Double]`

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### uaFromEnergy

`uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double) throws -> Double`

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### windPressure

`windPressure(rho: Double, cp: Double, speed: Double) throws -> Double`

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.
**Method:** It takes half of the density times the coefficient times the square of the speed.

Not in this language: ach_from_constant_injection_propagate, ach_from_constant_injection_u, ach_from_decay_propagate, ach_from_decay_u, air_changes_per_hour_batch, air_changes_per_hour_propagate, air_changes_per_hour_u, balance_point_batch, balance_point_propagate, balance_point_u, batch_kernel, cdd_double_triangle_propagate, cdd_double_triangle_u, cdd_mean_propagate, cdd_mean_u, cdd_met_office_propagate, cdd_met_office_u, cdd_single_triangle_propagate, cdd_single_triangle_u, degree_day_energy_batch, degree_day_energy_propagate, degree_day_energy_u, enhanced_flow_propagate, enhanced_flow_u, hdd_double_triangle_propagate, hdd_double_triangle_u, hdd_mean_propagate, hdd_mean_u, hdd_met_office_propagate, hdd_met_office_u, hdd_single_triangle_propagate, hdd_single_triangle_u, sherman_grimsrud_flow_propagate, sherman_grimsrud_flow_u, ua_from_energy_batch, ua_from_energy_propagate, ua_from_energy_u
<!-- END functions (generated by tools/gen_swift.py) -->


## Release notes

Version 0.1.2 is the first version of this package. It is built from source.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
