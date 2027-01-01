# ricemath-energy-basic for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This library counts degree days, estimates air leakage and steps building heat models.
Give it temperatures, air flows or heat flows. It checks the inputs and returns a result.
The PHP package calls the C library of this project with the FFI extension of PHP.
It needs PHP 8.2 or later with `ext-ffi`. It needs no other PHP package.

## Install

The package is not on Packagist. Build it from the source. Work in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-energy-basic-capi`.
   The file is `target/release/libricemath_energy_basic_capi.so` (on macOS `.dylib`, on Windows `ricemath_energy_basic_capi.dll`).
2. Copy the folder `php/` to a place that your project can reach. Put the C library file in `php/lib/`, or set the variable `RICEMATH_ENERGY_BASIC_LIB` to its full path.
3. In the `composer.json` of your project, add a Composer path repository and the package:

```json
{
    "repositories": [{ "type": "path", "url": "/path/to/php" }],
    "require": { "ricemath/energy-basic": "@dev" }
}
```

Then run `composer update`. Without Composer, use `require '/path/to/php/src/autoload.php';`.

The loader looks for the C library in this order:

1. The file that `RICEMATH_ENERGY_BASIC_LIB` names. If this file cannot load, the loader stops with an error. It does not use another file.
2. The folder `php/lib/`.
3. The system search of the operating system (the library file name only).

When no place works, `EnergyBasicException` has the kind `LibraryNotFound`. Its message names each place that the loader tried.

### FFI settings

PHP blocks FFI by default. The setting `ffi.enable` has three values: `0` (off), `1` (on) and `preload` (the default).
With `preload`, only a script that `opcache.preload` loads can call `FFI::cdef`. The loader of this package runs `FFI::cdef` when your code first calls a function. So the default does not work in a web server (PHP-FPM, Apache).

- For a command line program, run `php -d ffi.enable=1 your_script.php`.
- For a web server, set `ffi.enable=1` in `php.ini` (or in the pool file of PHP-FPM with `php_admin_value[ffi.enable] = 1`). Then restart the server.
- `ffi.enable` cannot be changed with `ini_set()` at run time.

## Complete example

Save this as `example.php` in a project that has `vendor/autoload.php`:

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\EnergyBasic\EnergyBasic;
use RiceMath\EnergyBasic\EnergyBasicException;
use RiceMath\EnergyBasic\Measured;

$base = EnergyBasic::balancePoint(20.0, 500.0, 250.0);
echo "balance point: $base\n";
echo 'degree days: ', EnergyBasic::hddMean(5.0, 15.0, $base), "\n";

try {
    EnergyBasic::hddMean(NAN, 20.0, 18.0);
} catch (EnergyBasicException $error) {
    echo $error->kind->name, ' ', $error->field, ' ', $error->reason, "\n";
}

$result = EnergyBasic::hddMeanU(new Measured(5.0, 0.1), new Measured(15.0, 0.1), new Measured($base, 0.2));
printf("%.4f +- %.4f (%s)\n", $result->value, $result->stdDev, $result->noteText());
```

Run it:

```sh
php -d ffi.enable=1 example.php
```

Output:

```text
balance point: 18
degree days: 8
InvalidInput t_min must be finite
8.0000 +- 0.2121 (no note)
```

## Read an error

A call returns a value or throws `RiceMath\EnergyBasic\EnergyBasicException`. It never returns a status number.
The exception has these fields:

- `kind` is the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
  Two more kinds come from PHP: `LibraryNotFound` (no C library could load) and `BadArgument` (a PHP array is too short for the call).
- `field` is the name of the input that is wrong, for example `t_min`. `reason` says why.
- `position` is the position of the C argument, counted from zero, or -1 when there is none.
- `cCode` is the number of the C library: kind + 256 × (position + 1).
- `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue` are the other fields of the C error detail. `set` has one bit for each field that holds a value: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue` and 16 for `foundValue`.

```php
try {
    EnergyBasic::hddMean(NAN, 20.0, 18.0);
} catch (EnergyBasicException $error) {
    echo $error->kind->name;  // InvalidInput
    echo $error->field;       // t_min
    echo $error->reason;      // must be finite
}
```

## Read a result with a standard deviation

A method with the ending `U` takes `Measured` values (`new Measured($value, $stdDev)`) and returns a `MeasuredOut`.
`MeasuredOut` has `value`, `stdDev` and `note`. The note is a whole number:

- 0: no note.
- 1: the input is near a limit of the method, so the standard deviation is less sure.
- 2: no standard deviation is available.

`noteText()` returns the text of the note. A method with the ending `Propagate` takes arrays of values and standard deviations, and an optional correlation matrix (a list of rows, or `null` for no correlation). It returns `Propagated` with `value`, `stdDev`, `note` and `gradient` (a list).
Methods with the ending `F32` use single precision (C `float`) inside the C library. PHP always shows the numbers as `float` (double precision).

## Types and units

All methods are static methods of `RiceMath\EnergyBasic\EnergyBasic`. Names use lower camel case (`hdd_mean` becomes `hddMean`).
The files use `declare(strict_types=1)`. Record types are readonly classes with the fields in the order of the C header:
`TwoNode` has `cAir`, `cMass`, `gAirOut`, `gAirMass`, `gMassOut`. `FitResult` has `c`, `n`, `rSquared`.
`FiveROneC` has `hVe`, `hIs`, `hW`, `hMs`, `hEm`, `cM`. `FiveROneCInput` has `tSup`, `tExt`, `phiAir`, `phiSurface`, `phiMass`.
`FiveROneCState` has `massEnd`, `massMean`, `surface`, `air`. A method with more than one result returns a class such as `DegreeDayRegressionResult`.

Use one set of units. A resistance is in K/W, a capacitance in J/K, a conductance in W/K, a heat flow in W and a time in s.
Pressure is in Pa when density is in kg/m³, height in m and speed in m/s. Degree-day energy is in Wh when conductance is in W/K and degree days are in kelvin days.
Stack pressure needs absolute temperatures. Coefficients for air leakage and wind are inputs of the caller, in matching units.

An array parameter is a PHP list of numbers. These lists hold records, one after the other, in a flat list:
`days` has pairs `[minimum, maximum]`, `months` has pairs `[mean, days]`, `leaks` has triples `[height, coefficient, exponent]`.
Matrices are flat lists in row order. The library takes the length from the PHP list. For the network functions, the size is the length of `capacitance`; it must be 1 to 8.
A parameter `array &$out` is an output list that you give. It is filled by the call, also when the call fails after a part of the write. Use `[]` when the size is fixed by the function. A function with only this output also returns the list.
`kind` is 0 for heating or 1 for cooling. `method` is 0 for mean, 1 for Met Office or 2 for single sine.
The library keeps no state, and each call uses its own memory. Calls are safe in PHP processes that do not share memory.

## Function table

Each line holds the methods of one function. The `F32` method is the single precision form. The `U` and `Propagate` methods are the forms with a standard deviation.

<!-- BEGIN function table -->

| PHP methods | Inputs and units | Result and unit |
|---|---|---|
| `degreeDayRegression`, `degreeDayRegressionF32` | `tMean` (temperature, °C or K), `energy` (Wh), `base` (temperature, °C or K), `kind` (0 heating, 1 cooling) | intercept, slope, r_squared |
| `variableBaseFit`, `variableBaseFitF32` | `tMean` (temperature, °C or K), `energy` (Wh), `kind` (0 heating, 1 cooling), `baseLo` (temperature, °C or K), `baseHi` (temperature, °C or K), `steps` (count) | base_out, intercept, slope, r_squared |
| `achFromDecaySeries`, `achFromDecaySeriesF32` | `times` (time, one unit), `conc` (concentration, one unit), `cOut` (concentration) | 1/h |
| `degreeDaysHitchinMonths`, `degreeDaysHitchinMonthsF32` | `months` (pairs [mean temperature, days]), `base` (temperature, °C or K), `k` (1, no unit), `kind` (0 heating, 1 cooling) | degree days, K·day |
| `twoNodeSteady`, `twoNodeSteadyF32` | `net` (`TwoNode` record, J/K and W/K), `tOut` (temperature, °C or K), `qAir` (W), `qMass` (W) | temperature, same unit as the inputs |
| `twoNodeTimeConstants`, `twoNodeTimeConstantsF32` | `net` (`TwoNode` record, J/K and W/K) | s |
| `twoNodeStep`, `twoNodeStepF32` | `net` (`TwoNode` record, J/K and W/K), `dt` (s), `state` (temperature, °C or K), `tOut` (temperature, °C or K), `qAir` (W), `qMass` (W) | temperature, same unit as the inputs |
| `powerLawFit`, `powerLawFitF32` | `dp` (Pa), `q` (flow (m³/s)) | FitResult (c, n, r_squared) |
| `hddHourly`, `hddHourlyF32` | `temps` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day |
| `cddHourly`, `cddHourlyF32` | `temps` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day |
| `degreeDaySum`, `degreeDaySumF32` | `days` (days, a count), `base` (temperature, °C or K), `kind` (0 heating, 1 cooling), `method` (0 mean, 1 Met Office, 2 single sine) | degree days, K·day |
| `hddMean`, `hddMeanF32`, `hddMeanPropagate`, `hddMeanPropagateF32`, `hddMeanU`, `hddMeanF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddMean`, `cddMeanF32`, `cddMeanPropagate`, `cddMeanPropagateF32`, `cddMeanU`, `cddMeanF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddMetOffice`, `hddMetOfficeF32`, `hddMetOfficePropagate`, `hddMetOfficePropagateF32`, `hddMetOfficeU`, `hddMetOfficeF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddMetOffice`, `cddMetOfficeF32`, `cddMetOfficePropagate`, `cddMetOfficePropagateF32`, `cddMetOfficeU`, `cddMetOfficeF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddSingleSine`, `hddSingleSineF32`, `hddSingleSinePropagate`, `hddSingleSinePropagateF32`, `hddSingleSineU`, `hddSingleSineF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddSingleSine`, `cddSingleSineF32`, `cddSingleSinePropagate`, `cddSingleSinePropagateF32`, `cddSingleSineU`, `cddSingleSineF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddDoubleSine`, `hddDoubleSineF32`, `hddDoubleSinePropagate`, `hddDoubleSinePropagateF32`, `hddDoubleSineU`, `hddDoubleSineF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddDoubleSine`, `cddDoubleSineF32`, `cddDoubleSinePropagate`, `cddDoubleSinePropagateF32`, `cddDoubleSineU`, `cddDoubleSineF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddSingleSineHorizontal`, `cddSingleSineHorizontalF32`, `cddSingleSineHorizontalPropagate`, `cddSingleSineHorizontalPropagateF32`, `cddSingleSineHorizontalU`, `cddSingleSineHorizontalF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K), `upper` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddSingleSineVertical`, `cddSingleSineVerticalF32`, `cddSingleSineVerticalPropagate`, `cddSingleSineVerticalPropagateF32`, `cddSingleSineVerticalU`, `cddSingleSineVerticalF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K), `upper` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddDoubleSineHorizontal`, `cddDoubleSineHorizontalF32`, `cddDoubleSineHorizontalPropagate`, `cddDoubleSineHorizontalPropagateF32`, `cddDoubleSineHorizontalU`, `cddDoubleSineHorizontalF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K), `upper` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddDoubleSineVertical`, `cddDoubleSineVerticalF32`, `cddDoubleSineVerticalPropagate`, `cddDoubleSineVerticalPropagateF32`, `cddDoubleSineVerticalU`, `cddDoubleSineVerticalF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K), `upper` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddMonthlyErbs`, `hddMonthlyErbsF32`, `hddMonthlyErbsPropagate`, `hddMonthlyErbsPropagateF32`, `hddMonthlyErbsU`, `hddMonthlyErbsF32U` | `tMean` (temperature, °C or K), `sigma` (K), `base` (temperature, °C or K), `days` (days, a count) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddMonthlyErbs`, `cddMonthlyErbsF32`, `cddMonthlyErbsPropagate`, `cddMonthlyErbsPropagateF32`, `cddMonthlyErbsU`, `cddMonthlyErbsF32U` | `tMean` (temperature, °C or K), `sigma` (K), `base` (temperature, °C or K), `days` (days, a count) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `balancePoint`, `balancePointF32`, `balancePointPropagate`, `balancePointPropagateF32`, `balancePointU`, `balancePointF32U` | `tSet` (temperature, °C or K), `gains` (W), `ua` (W/K) | temperature, same unit as the inputs; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `degreeDayEnergy`, `degreeDayEnergyF32`, `degreeDayEnergyPropagate`, `degreeDayEnergyPropagateF32`, `degreeDayEnergyU`, `degreeDayEnergyF32U` | `ua` (W/K), `degreeDays` (K·day), `efficiency` (1, no unit) | energy (Wh); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `uaFromEnergy`, `uaFromEnergyF32`, `uaFromEnergyPropagate`, `uaFromEnergyPropagateF32`, `uaFromEnergyU`, `uaFromEnergyF32U` | `energy` (Wh), `degreeDays` (K·day), `efficiency` (1, no unit) | W/K; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `rc1TimeConstant`, `rc1TimeConstantF32`, `rc1TimeConstantPropagate`, `rc1TimeConstantPropagateF32`, `rc1TimeConstantU`, `rc1TimeConstantF32U` | `r` (K/W), `c` (J/K) | s; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `rc1Steady`, `rc1SteadyF32`, `rc1SteadyPropagate`, `rc1SteadyPropagateF32`, `rc1SteadyU`, `rc1SteadyF32U` | `r` (K/W), `tOut` (temperature, °C or K), `q` (W) | temperature, same unit as the inputs; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `rc1Step`, `rc1StepF32`, `rc1StepPropagate`, `rc1StepPropagateF32`, `rc1StepU`, `rc1StepF32U` | `r` (K/W), `c` (J/K), `dt` (s), `t0` (temperature, °C or K), `tOut` (temperature, °C or K), `q` (W) | temperature, same unit as the inputs; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `rc1HeatForSetpoint`, `rc1HeatForSetpointF32`, `rc1HeatForSetpointPropagate`, `rc1HeatForSetpointPropagateF32`, `rc1HeatForSetpointU`, `rc1HeatForSetpointF32U` | `r` (K/W), `c` (J/K), `dt` (s), `t0` (temperature, °C or K), `tOut` (temperature, °C or K), `tSet` (temperature, °C or K) | W; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `shermanGrimsrudFlow`, `shermanGrimsrudFlowF32`, `shermanGrimsrudFlowPropagate`, `shermanGrimsrudFlowPropagateF32`, `shermanGrimsrudFlowU`, `shermanGrimsrudFlowF32U` | `ela` (m²), `dt` (s), `wind` (m/s), `cStack` (caller unit), `cWind` (caller unit) | flow (m³/s); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `enhancedFlow`, `enhancedFlowF32`, `enhancedFlowPropagate`, `enhancedFlowPropagateF32`, `enhancedFlowU`, `enhancedFlowF32U` | `c` (flow coefficient), `n` (1, no unit), `dt` (s), `wind` (m/s), `cStack` (caller unit), `cWind` (caller unit), `shelter` (1, no unit) | flow (m³/s); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `airChangesPerHour`, `airChangesPerHourF32`, `airChangesPerHourPropagate`, `airChangesPerHourPropagateF32`, `airChangesPerHourU`, `airChangesPerHourF32U` | `flow` (m³/s), `volume` (m³) | 1/h; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `stackPressure`, `stackPressureF32`, `stackPressurePropagate`, `stackPressurePropagateF32`, `stackPressureU`, `stackPressureF32U` | `rhoOut` (kg/m³), `g` (m/s²), `height` (m), `tIn` (K, absolute), `tOut` (K, absolute) | Pa; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `windPressure`, `windPressureF32`, `windPressurePropagate`, `windPressurePropagateF32`, `windPressureU`, `windPressureF32U` | `rho` (kg/m³), `cp` (1, no unit), `speed` (m/s) | Pa; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `powerLawFlow`, `powerLawFlowF32`, `powerLawFlowPropagate`, `powerLawFlowPropagateF32`, `powerLawFlowU`, `powerLawFlowF32U` | `c` (flow coefficient), `n` (1, no unit), `dp` (Pa) | flow (m³/s); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `leakageArea`, `leakageAreaF32`, `leakageAreaPropagate`, `leakageAreaPropagateF32`, `leakageAreaU`, `leakageAreaF32U` | `c` (flow coefficient), `n` (1, no unit), `dpRef` (Pa), `rho` (kg/m³), `cd` (1, no unit) | m²; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `superposeFlows`, `superposeFlowsF32`, `superposeFlowsPropagate`, `superposeFlowsPropagateF32`, `superposeFlowsU`, `superposeFlowsF32U` | `qStack` (caller unit), `qWind` (caller unit), `n` (1, no unit), `b` (1, no unit) | flow (m³/s); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddSingleTriangle`, `hddSingleTriangleF32`, `hddSingleTrianglePropagate`, `hddSingleTrianglePropagateF32`, `hddSingleTriangleU`, `hddSingleTriangleF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddDoubleTriangle`, `hddDoubleTriangleF32`, `hddDoubleTrianglePropagate`, `hddDoubleTrianglePropagateF32`, `hddDoubleTriangleU`, `hddDoubleTriangleF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddSingleTriangle`, `cddSingleTriangleF32`, `cddSingleTrianglePropagate`, `cddSingleTrianglePropagateF32`, `cddSingleTriangleU`, `cddSingleTriangleF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddDoubleTriangle`, `cddDoubleTriangleF32`, `cddDoubleTrianglePropagate`, `cddDoubleTrianglePropagateF32`, `cddDoubleTriangleU`, `cddDoubleTriangleF32U` | `tMin` (temperature, °C or K), `tMax` (temperature, °C or K), `tMinNext` (temperature, °C or K), `base` (temperature, °C or K) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `achFromDecay`, `achFromDecayF32`, `achFromDecayPropagate`, `achFromDecayPropagateF32`, `achFromDecayU`, `achFromDecayF32U` | `c0` (concentration), `c1` (concentration), `cOut` (concentration), `dt` (s) | 1/h; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `achFromConstantInjection`, `achFromConstantInjectionF32`, `achFromConstantInjectionPropagate`, `achFromConstantInjectionPropagateF32`, `achFromConstantInjectionU`, `achFromConstantInjectionF32U` | `rate` (m³/s), `conc` (concentration, one unit), `cOut` (concentration), `volume` (m³) | 1/h; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `hddMonthlyHitchin`, `hddMonthlyHitchinF32`, `hddMonthlyHitchinPropagate`, `hddMonthlyHitchinPropagateF32`, `hddMonthlyHitchinU`, `hddMonthlyHitchinF32U` | `tMean` (temperature, °C or K), `base` (temperature, °C or K), `k` (1, no unit), `days` (days, a count) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `cddMonthlyHitchin`, `cddMonthlyHitchinF32`, `cddMonthlyHitchinPropagate`, `cddMonthlyHitchinPropagateF32`, `cddMonthlyHitchinU`, `cddMonthlyHitchinF32U` | `tMean` (temperature, °C or K), `base` (temperature, °C or K), `k` (1, no unit), `days` (days, a count) | degree days, K·day; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `iso137905r1cStepCn`, `iso137905r1cStepCnF32` | `building` (`FiveROneC` record, SI units), `dt` (s), `mass` (temperature, °C or K), `input` (`FiveROneCInput` record, SI units) | FiveROneCState (temperatures) |
| `iso137905r1cStepExact`, `iso137905r1cStepExactF32` | `building` (`FiveROneC` record, SI units), `dt` (s), `mass` (temperature, °C or K), `input` (`FiveROneCInput` record, SI units) | FiveROneCState (temperatures) |
| `iso137905r1cDemandCn`, `iso137905r1cDemandCnF32` | `building` (`FiveROneC` record, SI units), `dt` (s), `mass` (temperature, °C or K), `input` (`FiveROneCInput` record, SI units), `setAir` (temperature, °C or K) | W |
| `heatingEnergyYear`, `heatingEnergyYearF32` | `meanTemperatures` (temperature, °C or K), `dailySigmas` (K), `leapYear` (0 or 1), `tSet` (temperature, °C or K), `gains` (W), `ua` (W/K), `efficiency` (1, no unit) | year record (kWh, degree days, W) |
| `heatingEnergyFromDegreeDays`, `heatingEnergyFromDegreeDaysF32` | `degreeDaysYear` (K·day), `ua` (W/K), `efficiency` (1, no unit) | year record (kWh, degree days, W) |
| `iso13790GainSplit`, `iso13790GainSplitF32`, `iso13790GainSplitPropagate`, `iso13790GainSplitPropagateF32`, `iso13790GainSplitU`, `iso13790GainSplitF32U` | `phiInt` (W), `phiSol` (W), `airFraction` (1, no unit), `aM` (m²), `aT` (m²), `hW` (W/K), `hSurface` (W/K) | W (air, surface, mass); the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `rcNetworkSteady`, `rcNetworkSteadyF32` | `capacitance` (J/K), `gOut` (W/K), `g` (W/K), `tOut` (temperature, °C or K), `heat` (W) | temperature, same unit as the inputs |
| `rcNetworkTimeConstants`, `rcNetworkTimeConstantsF32` | `capacitance` (J/K), `gOut` (W/K), `g` (W/K) | s |
| `rcNetworkStepExact`, `rcNetworkStepExactF32` | `capacitance` (J/K), `gOut` (W/K), `g` (W/K), `dt` (s), `state` (temperature, °C or K), `tOut` (temperature, °C or K), `heat` (W) | temperature, same unit as the inputs |
| `rcNetworkStepCn`, `rcNetworkStepCnF32` | `capacitance` (J/K), `gOut` (W/K), `g` (W/K), `dt` (s), `state` (temperature, °C or K), `tOut` (temperature, °C or K), `heat` (W) | temperature, same unit as the inputs |
| `windSpeedPowerLaw`, `windSpeedPowerLawF32`, `windSpeedPowerLawPropagate`, `windSpeedPowerLawPropagateF32`, `windSpeedPowerLawU`, `windSpeedPowerLawF32U` | `speedRef` (m/s), `zRef` (m), `z` (m), `alpha` (1, no unit) | m/s; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `windSpeedLogLaw`, `windSpeedLogLawF32`, `windSpeedLogLawPropagate`, `windSpeedLogLawPropagateF32`, `windSpeedLogLawU`, `windSpeedLogLawF32U` | `speedRef` (m/s), `zRef` (m), `z` (m), `z0` (m) | m/s; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `windSpeedSite`, `windSpeedSiteF32`, `windSpeedSitePropagate`, `windSpeedSitePropagateF32`, `windSpeedSiteU`, `windSpeedSiteF32U` | `speedMet` (m/s), `zMet` (m), `alphaMet` (1, no unit), `deltaMet` (1, no unit), `z` (m), `alpha` (1, no unit), `delta` (1, no unit) | m/s; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `windPressureAtHeight`, `windPressureAtHeightF32`, `windPressureAtHeightPropagate`, `windPressureAtHeightPropagateF32`, `windPressureAtHeightU`, `windPressureAtHeightF32U` | `rho` (kg/m³), `cp` (1, no unit), `speedRef` (m/s), `zRef` (m), `z` (m), `alpha` (1, no unit) | Pa; the `U` forms take `Measured` and return `MeasuredOut`; `Propagate` returns `Propagated` |
| `neutralLevel`, `neutralLevelF32` | `leaks` (triples [height m, coefficient, exponent]), `rhoOut` (kg/m³), `g` (m/s²), `tIn` (K, absolute), `tOut` (K, absolute) | m |
| `degreeDaysFromBins`, `degreeDaysFromBinsF32` | `binTemps` (temperature, °C or K), `hours` (h), `base` (temperature, °C or K), `kind` (0 heating, 1 cooling) | degree days, K·day |
| `binEnergy`, `binEnergyF32` | `binTemps` (temperature, °C or K), `hours` (h), `ua` (W/K), `balance` (temperature, °C or K), `efficiency` (1, no unit) | energy (Wh) |
| `rc1Simulate`, `rc1SimulateF32` | `r` (K/W), `c` (J/K), `dt` (s), `t0` (temperature, °C or K), `tOut` (temperature, °C or K), `q` (W) | temperatures in `out`, same unit as the inputs |
| `rc1HeatForSetpoints`, `rc1HeatForSetpointsF32` | `r` (K/W), `c` (J/K), `dt` (s), `t0` (temperature, °C or K), `tOut` (temperature, °C or K), `tSet` (temperature, °C or K) | W |
| `temperatureBins`, `temperatureBinsF32` | `temps` (temperature, °C or K), `lowest` (temperature, °C or K), `width` (temperature, °C or K) | hours in each bin (added to `out`) |
| `stackFlows`, `stackFlowsF32` | `leaks` (triples [height m, coefficient, exponent]), `rhoOut` (kg/m³), `g` (m/s²), `tIn` (K, absolute), `tOut` (K, absolute) | flow (m³/s) |
| `twoNodeSimulate`, `twoNodeSimulateF32` | `net` (`TwoNode` record, J/K and W/K), `dt` (s), `state` (temperature, °C or K), `tOut` (temperature, °C or K), `qAir` (W), `qMass` (W) | temperatures in `out`, same unit as the inputs |
| `errorKind` | `code` (caller unit) | text or code |
| `errorKindName` | `code` (caller unit) | text or code |
| `version` | none | text or code |
| `noteText` | `note` (caller unit) | text or code |

<!-- END function table -->

## Functions

<!-- BEGIN function sections -->

### hddMean

`EnergyBasic::hddMean(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### cddMean

`EnergyBasic::cddMean(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### hddMetOffice

`EnergyBasic::hddMetOffice(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### cddMetOffice

`EnergyBasic::cddMetOffice(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### hddSingleSine

`EnergyBasic::hddSingleSine(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is below the base over one full period.

### cddSingleSine

`EnergyBasic::cddSingleSine(float $tMin, float $tMax, float $base): float`

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is above the base over one full period.

### hddDoubleSine

`EnergyBasic::hddDoubleSine(float $tMin, float $tMax, float $tMinNext, float $base): float`

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### cddDoubleSine

`EnergyBasic::cddDoubleSine(float $tMin, float $tMax, float $tMinNext, float $base): float`

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### hddHourly

`EnergyBasic::hddHourly(array $temps, float $base): float`

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is below the base and divides the total by 24.

### cddHourly

`EnergyBasic::cddHourly(array $temps, float $base): float`

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is above the base and divides the total by 24.

### degreeDaySum

`EnergyBasic::degreeDaySum(array $days, float $base, int $kind, int $method): float`

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.
**Method:** It calls the daily function that you chose for each day and adds the results.

### hddMonthlyErbs

`EnergyBasic::hddMonthlyErbs(float $tMean, float $sigma, float $base, float $days): float`

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### cddMonthlyErbs

`EnergyBasic::cddMonthlyErbs(float $tMean, float $sigma, float $base, float $days): float`

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### balancePoint

`EnergyBasic::balancePoint(float $tSet, float $gains, float $ua): float`

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.
**Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### degreeDayEnergy

`EnergyBasic::degreeDayEnergy(float $ua, float $degreeDays, float $efficiency): float`

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### uaFromEnergy

`EnergyBasic::uaFromEnergy(float $energy, float $degreeDays, float $efficiency): float`

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### heatingEnergyYear

`EnergyBasic::heatingEnergyYear(array $meanTemperatures, array $dailySigmas, int $leapYear, float $tSet, float $gains, float $ua, float $efficiency): HeatingYear`

**In plain words:** Tells you the heating energy of a building for a whole year, when you know the mean outside temperature of each month. Use it to get the complete answer in one call.
**Inputs:** twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump).
**Result:** A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.
**It fails when:** An input is not finite or outside its range. The error names the argument; for the arrays it names the month number. Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.
**Method:** It calls the three functions above for each month and adds the months.

### heatingEnergyFromDegreeDays

`EnergyBasic::heatingEnergyFromDegreeDays(float $degreeDaysYear, float $ua, float $efficiency): HeatingDegreeDays`

**In plain words:** Tells you the heat and the energy of a year, when you know its degree days already.
**Inputs:** `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0).
**Result:** `(heat_kwh, energy_kwh)`.
**It fails when:** An input is not finite or outside its range, or the result is not finite.
**Method:** It calls [degree_day_energy](#degree_day_energy) with efficiency 1 and with the given efficiency, and divides by 1000.

### stackPressure

`EnergyBasic::stackPressure(float $rhoOut, float $g, float $height, float $tIn, float $tOut): float`

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies density, gravity and height by the relative temperature difference.

### windPressure

`EnergyBasic::windPressure(float $rho, float $cp, float $speed): float`

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.
**Method:** It takes half of the density times the coefficient times the square of the speed.

### powerLawFlow

`EnergyBasic::powerLawFlow(float $c, float $n, float $dp): float`

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.
**Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### leakageArea

`EnergyBasic::leakageArea(float $c, float $n, float $dpRef, float $rho, float $cd): float`

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.
**Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### superposeFlows

`EnergyBasic::superposeFlows(float $qStack, float $qWind, float $n, float $b): float`

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.
**Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### shermanGrimsrudFlow

`EnergyBasic::shermanGrimsrudFlow(float $ela, float $dt, float $wind, float $cStack, float $cWind): float`

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.
**Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### enhancedFlow

`EnergyBasic::enhancedFlow(float $c, float $n, float $dt, float $wind, float $cStack, float $cWind, float $shelter): float`

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.
**Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### airChangesPerHour

`EnergyBasic::airChangesPerHour(float $flow, float $volume): float`

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### powerLawFit

`EnergyBasic::powerLawFit(array $dp, array $q): FitResult`

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.
**Method:** It fits a straight line through the logarithms of the points by least squares.

### rc1TimeConstant

`EnergyBasic::rc1TimeConstant(float $r, float $c): float`

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.
**Method:** It multiplies the resistance by the heat capacity.

### rc1Steady

`EnergyBasic::rc1Steady(float $r, float $tOut, float $q): float`

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.
**Method:** It adds the resistance times the heat input to the outside temperature.

### rc1Step

`EnergyBasic::rc1Step(float $r, float $c, float $dt, float $t0, float $tOut, float $q): float`

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.
**Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### rc1HeatForSetpoint

`EnergyBasic::rc1HeatForSetpoint(float $r, float $c, float $dt, float $t0, float $tOut, float $tSet): float`

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.
**Method:** It reverses the step formula to solve for the heat input.

### twoNodeSteady

`EnergyBasic::twoNodeSteady(TwoNode $net, float $tOut, float $qAir, float $qMass, array &$out): array`

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It solves the two heat balance equations of the nodes for the steady state.

### twoNodeTimeConstants

`EnergyBasic::twoNodeTimeConstants(TwoNode $net, array &$out): array`

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### twoNodeStep

`EnergyBasic::twoNodeStep(TwoNode $net, float $dt, array $state, float $tOut, float $qAir, float $qMass, array &$out): array`

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It uses the exact solution of the two linked equations over the step.

### balancePointU

`EnergyBasic::balancePointU(Measured $tSet, Measured $gains, Measured $ua): MeasuredOut`

**In plain words:** Carries input uncertainties through `balance_point`.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** The balance point, in the temperature unit of `t_set`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `balance_point` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### balancePointPropagate

`EnergyBasic::balancePointPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** The balance point, in the temperature unit of `t_set`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### degreeDayEnergyU

`EnergyBasic::degreeDayEnergyU(Measured $ua, Measured $degreeDays, Measured $efficiency): MeasuredOut`

**In plain words:** Carries input uncertainties through `degree_day_energy`.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `degree_day_energy` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### degreeDayEnergyPropagate

`EnergyBasic::degreeDayEnergyPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### uaFromEnergyU

`EnergyBasic::uaFromEnergyU(Measured $energy, Measured $degreeDays, Measured $efficiency): MeasuredOut`

**In plain words:** Carries input uncertainties through `ua_from_energy`.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** The heat loss coefficient. Wh and kelvin days give W/K. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `ua_from_energy` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### uaFromEnergyPropagate

`EnergyBasic::uaFromEnergyPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** The heat loss coefficient. Wh and kelvin days give W/K. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddSingleTriangleU

`EnergyBasic::hddSingleTriangleU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `hdd_single_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `hdd_single_triangle` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddSingleTrianglePropagate

`EnergyBasic::hddSingleTrianglePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddSingleTriangleU

`EnergyBasic::cddSingleTriangleU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `cdd_single_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `cdd_single_triangle` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddSingleTrianglePropagate

`EnergyBasic::cddSingleTrianglePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddDoubleTriangleU

`EnergyBasic::hddDoubleTriangleU(Measured $tMin, Measured $tMax, Measured $tMinNext, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `hdd_double_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `hdd_double_triangle` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddDoubleTrianglePropagate

`EnergyBasic::hddDoubleTrianglePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddDoubleTriangleU

`EnergyBasic::cddDoubleTriangleU(Measured $tMin, Measured $tMax, Measured $tMinNext, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `cdd_double_triangle`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `cdd_double_triangle` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddDoubleTrianglePropagate

`EnergyBasic::cddDoubleTrianglePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddMeanU

`EnergyBasic::hddMeanU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `hdd_mean`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `hdd_mean` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddMeanPropagate

`EnergyBasic::hddMeanPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddMeanU

`EnergyBasic::cddMeanU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `cdd_mean`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `cdd_mean` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddMeanPropagate

`EnergyBasic::cddMeanPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddMetOfficeU

`EnergyBasic::hddMetOfficeU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `hdd_met_office`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `hdd_met_office` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### hddMetOfficePropagate

`EnergyBasic::hddMetOfficePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddMetOfficeU

`EnergyBasic::cddMetOfficeU(Measured $tMin, Measured $tMax, Measured $base): MeasuredOut`

**In plain words:** Carries input uncertainties through `cdd_met_office`.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `cdd_met_office` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### cddMetOfficePropagate

`EnergyBasic::cddMetOfficePropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### shermanGrimsrudFlowU

`EnergyBasic::shermanGrimsrudFlowU(Measured $ela, Measured $dt, Measured $wind, Measured $cStack, Measured $cWind): MeasuredOut`

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** An air flow, in the flow unit of your coefficients. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `sherman_grimsrud_flow` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### shermanGrimsrudFlowPropagate

`EnergyBasic::shermanGrimsrudFlowPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** An air flow, in the flow unit of your coefficients. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### enhancedFlowU

`EnergyBasic::enhancedFlowU(Measured $c, Measured $n, Measured $dt, Measured $wind, Measured $cStack, Measured $cWind, Measured $shelter): MeasuredOut`

**In plain words:** Carries input uncertainties through `enhanced_flow`.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** An air flow, in the flow unit of `c`. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `enhanced_flow` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### enhancedFlowPropagate

`EnergyBasic::enhancedFlowPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** An air flow, in the flow unit of `c`. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### airChangesPerHourU

`EnergyBasic::airChangesPerHourU(Measured $flow, Measured $volume): MeasuredOut`

**In plain words:** Carries input uncertainties through `air_changes_per_hour`.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `air_changes_per_hour` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### airChangesPerHourPropagate

`EnergyBasic::airChangesPerHourPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3). Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### achFromDecayU

`EnergyBasic::achFromDecayU(Measured $c0, Measured $c1, Measured $cOut, Measured $dt): MeasuredOut`

**In plain words:** Carries input uncertainties through `ach_from_decay`.
**Inputs:** `c0` and `c1` (start and end tracer concentrations), `c_out` (outdoor concentration, in the same unit) and `dt` (elapsed time in hours, greater than 0). Both indoor concentrations must exceed `c_out`. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `ach_from_decay` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### achFromDecayPropagate

`EnergyBasic::achFromDecayPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.
**Inputs:** `c0` and `c1` (start and end tracer concentrations), `c_out` (outdoor concentration, in the same unit) and `dt` (elapsed time in hours, greater than 0). Both indoor concentrations must exceed `c_out`. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### achFromConstantInjectionU

`EnergyBasic::achFromConstantInjectionU(Measured $rate, Measured $conc, Measured $cOut, Measured $volume): MeasuredOut`

**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.
**Inputs:** `rate` (tracer amount per hour, greater than 0), `conc` and `c_out` (indoor and outdoor tracer amount per volume, with `conc` greater than `c_out`) and `volume` (room volume, greater than 0). Use matching tracer and volume units. Wrap each input in `Measured`; its standard deviation is finite and nonnegative, in that input's unit. Temperature deviations are temperature differences.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning.
**It fails when:** The plain input rules above still apply. An invalid standard deviation or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Each input of `ach_from_constant_injection` as a `Measured` value (a number and its standard deviation), in the same order and units as the plain call.
**Result:** An `Uncertain` value: the result, its standard deviation and any warnings, in the unit of the plain result.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### achFromConstantInjectionPropagate

`EnergyBasic::achFromConstantInjectionPropagate(array $value, array $stdDev, ?array $corr = null): Propagated`

**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.
**Inputs:** `rate` (tracer amount per hour, greater than 0), `conc` and `c_out` (indoor and outdoor tracer amount per volume, with `conc` greater than `c_out`) and `volume` (room volume, greater than 0). Use matching tracer and volume units. Supply nominal values and standard deviations as two arrays in this argument order, plus `None` for independent inputs or a dimensionless correlation matrix. Standard deviations are finite and nonnegative, in each input's unit.
**Result:** Air changes per hour. The result also holds the first-order standard deviation and any warning. `output` holds the measured result; `gradient` gives one derivative per input in result units divided by input units.
**It fails when:** The plain input rules above still apply. An invalid standard deviation, an invalid correlation matrix or an unavailable finite linear uncertainty returns an error. A near-limit warning is returned with a usable result.
**Inputs:** Arrays `values` and `std_dev` in plain argument order, and an optional correlation matrix (`None` means independent inputs). Units are those of the plain call.
**Result:** A `Propagated` value: the result, its standard deviation, the warnings and the full gradient, one slope for each input.
**It fails when:** A standard deviation is negative or not finite, the correlation matrix is not valid, or the plain function would reject the values. A missing slope makes the single output unavailable instead.

### rcNetworkSteady

`EnergyBasic::rcNetworkSteady(array $capacitance, array $gOut, array $g, float $tOut, array $heat, array &$out): array`

**In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.
**Inputs:** `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node).
**Result:** `out` holds the steady temperature of each node in deg C.
**It fails when:** `n` is 0 or above 8, an input is not finite, a conductance or capacitance is negative, or no steady state exists (No Value).

### rcNetworkTimeConstants

`EnergyBasic::rcNetworkTimeConstants(array $capacitance, array $gOut, array $g, array &$out): array`

**In plain words:** Gives the time constants of the network: how fast each mode of the network settles.
**Inputs:** `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`.
**Result:** `out` holds `n` time constants in seconds, from the largest to the smallest.
**It fails when:** Same as `rc_network_steady`.

### rcNetworkStepExact

`EnergyBasic::rcNetworkStepExact(array $capacitance, array $gOut, array $g, float $dt, array $state, float $tOut, array $heat, array &$out): array`

**In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.
**Inputs:** `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node).
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** `dt` is negative, or as for `rc_network_steady`.

### rcNetworkStepCn

`EnergyBasic::rcNetworkStepCn(array $capacitance, array $gOut, array $g, float $dt, array $state, float $tOut, array $heat, array &$out): array`

**In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.
**Inputs:** The same as `rc_network_step_exact`.
**Result:** `out` holds the node temperatures after `dt`, in deg C.
**It fails when:** Same as `rc_network_step_exact`.

### iso137905r1cStepExact

`EnergyBasic::iso137905r1cStepExact(FiveROneC $building, float $dt, float $mass, FiveROneCInput $input): FiveROneCState`

**In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.
**Inputs:** `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W).
**Result:** A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`.
**It fails when:** `dt` is negative, a conductance or the capacity is not positive, or an input is not finite.

### iso137905r1cStepCn

`EnergyBasic::iso137905r1cStepCn(FiveROneC $building, float $dt, float $mass, FiveROneCInput $input): FiveROneCState`

**In plain words:** The same step with the Crank-Nicolson method.
**Inputs:** The same as `iso13790_5r1c_step_exact`.
**Result:** The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C.
**It fails when:** Same as `iso13790_5r1c_step_exact`.

### iso137905r1cDemandCn

`EnergyBasic::iso137905r1cDemandCn(FiveROneC $building, float $dt, float $mass, FiveROneCInput $input, float $setAir): float`

**In plain words:** Gives the heat power that keeps the air at a set temperature over one step.
**Inputs:** The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C).
**Result:** The power in W. A positive value is heating. A negative value is cooling.
**It fails when:** Same as `iso13790_5r1c_step_exact`.

### iso13790GainSplit

`EnergyBasic::iso13790GainSplit(float $phiInt, float $phiSol, float $airFraction, float $aM, float $aT, float $hW, float $hSurface, array &$out): array`

**In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.
**Inputs:** `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them.
**Result:** `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node.
**It fails when:** An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not positive, `a_m` is more than `a_t`, `h_w` is negative or `h_surface` is not positive. The call gives a status other than 0 and names the first bad input.

Not in this language: air_changes_per_hour_batch, balance_point_batch, batch_kernel, degree_day_energy_batch, ua_from_energy_batch

### C functions not in this package

- `ach_from_constant_injection_i64`: the forms of this language come with its own task
- `ach_from_constant_injection_ratio`: the forms of this language come with its own task
- `ach_from_decay_i64`: the forms of this language come with its own task
- `ach_from_decay_ratio`: the forms of this language come with its own task
- `air_changes_per_hour_i64`: the forms of this language come with its own task
- `air_changes_per_hour_ratio`: the forms of this language come with its own task
- `balance_point_i64`: the forms of this language come with its own task
- `balance_point_ratio`: the forms of this language come with its own task
- `cdd_double_sine_horizontal_i64`: the forms of this language come with its own task
- `cdd_double_sine_horizontal_ratio`: the forms of this language come with its own task
- `cdd_double_sine_i64`: the forms of this language come with its own task
- `cdd_double_sine_ratio`: the forms of this language come with its own task
- `cdd_double_sine_vertical_i64`: the forms of this language come with its own task
- `cdd_double_sine_vertical_ratio`: the forms of this language come with its own task
- `cdd_double_triangle_i64`: the forms of this language come with its own task
- `cdd_double_triangle_ratio`: the forms of this language come with its own task
- `cdd_mean_i64`: the forms of this language come with its own task
- `cdd_mean_ratio`: the forms of this language come with its own task
- `cdd_met_office_i64`: the forms of this language come with its own task
- `cdd_met_office_ratio`: the forms of this language come with its own task
- `cdd_monthly_erbs_i64`: the forms of this language come with its own task
- `cdd_monthly_erbs_ratio`: the forms of this language come with its own task
- `cdd_monthly_hitchin_i64`: the forms of this language come with its own task
- `cdd_monthly_hitchin_ratio`: the forms of this language come with its own task
- `cdd_single_sine_horizontal_i64`: the forms of this language come with its own task
- `cdd_single_sine_horizontal_ratio`: the forms of this language come with its own task
- `cdd_single_sine_i64`: the forms of this language come with its own task
- `cdd_single_sine_ratio`: the forms of this language come with its own task
- `cdd_single_sine_vertical_i64`: the forms of this language come with its own task
- `cdd_single_sine_vertical_ratio`: the forms of this language come with its own task
- `cdd_single_triangle_i64`: the forms of this language come with its own task
- `cdd_single_triangle_ratio`: the forms of this language come with its own task
- `degree_day_energy_i64`: the forms of this language come with its own task
- `degree_day_energy_ratio`: the forms of this language come with its own task
- `enhanced_flow_i64`: the forms of this language come with its own task
- `enhanced_flow_ratio`: the forms of this language come with its own task
- `hdd_double_sine_i64`: the forms of this language come with its own task
- `hdd_double_sine_ratio`: the forms of this language come with its own task
- `hdd_double_triangle_i64`: the forms of this language come with its own task
- `hdd_double_triangle_ratio`: the forms of this language come with its own task
- `hdd_mean_i64`: the forms of this language come with its own task
- `hdd_mean_ratio`: the forms of this language come with its own task
- `hdd_met_office_i64`: the forms of this language come with its own task
- `hdd_met_office_ratio`: the forms of this language come with its own task
- `hdd_monthly_erbs_i64`: the forms of this language come with its own task
- `hdd_monthly_erbs_ratio`: the forms of this language come with its own task
- `hdd_monthly_hitchin_i64`: the forms of this language come with its own task
- `hdd_monthly_hitchin_ratio`: the forms of this language come with its own task
- `hdd_single_sine_i64`: the forms of this language come with its own task
- `hdd_single_sine_ratio`: the forms of this language come with its own task
- `hdd_single_triangle_i64`: the forms of this language come with its own task
- `hdd_single_triangle_ratio`: the forms of this language come with its own task
- `leakage_area_i64`: the forms of this language come with its own task
- `leakage_area_ratio`: the forms of this language come with its own task
- `power_law_flow_i64`: the forms of this language come with its own task
- `power_law_flow_ratio`: the forms of this language come with its own task
- `rc1_heat_for_setpoint_i64`: the forms of this language come with its own task
- `rc1_heat_for_setpoint_ratio`: the forms of this language come with its own task
- `rc1_steady_i64`: the forms of this language come with its own task
- `rc1_steady_ratio`: the forms of this language come with its own task
- `rc1_step_i64`: the forms of this language come with its own task
- `rc1_step_ratio`: the forms of this language come with its own task
- `rc1_time_constant_i64`: the forms of this language come with its own task
- `rc1_time_constant_ratio`: the forms of this language come with its own task
- `sherman_grimsrud_flow_i64`: the forms of this language come with its own task
- `sherman_grimsrud_flow_ratio`: the forms of this language come with its own task
- `stack_pressure_i64`: the forms of this language come with its own task
- `stack_pressure_ratio`: the forms of this language come with its own task
- `superpose_flows_i64`: the forms of this language come with its own task
- `superpose_flows_ratio`: the forms of this language come with its own task
- `ua_from_energy_i64`: the forms of this language come with its own task
- `ua_from_energy_ratio`: the forms of this language come with its own task
- `wind_pressure_at_height_i64`: the forms of this language come with its own task
- `wind_pressure_at_height_ratio`: the forms of this language come with its own task
- `wind_pressure_i64`: the forms of this language come with its own task
- `wind_pressure_ratio`: the forms of this language come with its own task
- `wind_speed_log_law_i64`: the forms of this language come with its own task
- `wind_speed_log_law_ratio`: the forms of this language come with its own task
- `wind_speed_power_law_i64`: the forms of this language come with its own task
- `wind_speed_power_law_ratio`: the forms of this language come with its own task
- `wind_speed_site_i64`: the forms of this language come with its own task
- `wind_speed_site_ratio`: the forms of this language come with its own task

<!-- END function sections -->

## Release notes

0.1.2: first version of the PHP package. It is not on Packagist; install it from the source as shown above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
