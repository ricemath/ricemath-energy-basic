# @ricemath/energy-basic

This package calculates basic building energy values: degree days, balance point, infiltration and RC network models.
Every number comes from the packaged .wasm file. The JavaScript wrapper does no calculation.

## Install

```sh
npm install @ricemath/energy-basic
```

The package needs Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/energy-basic';

const m = await load();
console.log(m.f64.hddMean(2, 10, 15.5)); // prints: 9.5
console.log(m.f64.hddMetOffice(5, 20, 15.5)); // prints: 4.125
console.log(m.f64.rc1TimeConstant(2, 3)); // prints: 6
try {
  m.f64.hddMean(10, 2, 15.5);
} catch (error) {
  console.log(error.name, error.code, error.field); // prints: EnergyBasicError 513 t_max
}
```

## Example (browser)

Call `load()` with no argument. It reads `energy-basic.wasm` from the folder of `energy-basic.js`.
A bundler can move the .wasm file. Then fetch the bytes yourself and pass them to `load()`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/energy-basic';

const bytes = await (await fetch('/assets/energy-basic.wasm')).arrayBuffer();
const m = await load(bytes);
```

`load(source)` accepts an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `f64` for double precision and `f32` for single precision. Both have the same members.

| Function or group | Use |
|---|---|
| `hddMean`, `cddMean`, `hddMetOffice`, `cddMetOffice` | Degree days of one day from tMin, tMax and base. |
| `hddSingleSine`, `cddSingleSine`, `hddDoubleSine`, `cddDoubleSine` | Degree days of one day by the sine methods. |
| `hddSingleTriangle`, `cddSingleTriangle`, `hddDoubleTriangle`, `cddDoubleTriangle` | Degree days of one day by the triangle methods. |
| `cddSingleSineHorizontal`, `cddSingleSineVertical`, `cddDoubleSineHorizontal`, `cddDoubleSineVertical` | Cooling degree days with an upper cutoff. |
| `hddMonthlyErbs`, `cddMonthlyErbs`, `hddMonthlyHitchin`, `cddMonthlyHitchin` | Monthly degree days. |
| `hddHourly`, `cddHourly`, `degreeDaySum`, `degreeDaysHitchinMonths` | Degree days from hourly or daily lists. |
| `degreeDayRegression`, `variableBaseFit`, `temperatureBins`, `degreeDaysFromBins`, `binEnergy` | Regression and bin methods. |
| `balancePoint`, `degreeDayEnergy`, `uaFromEnergy` | Balance point and degree-day energy. |
| `rc1TimeConstant`, `rc1Steady`, `rc1Step`, `rc1HeatForSetpoint`, `rc1Simulate`, `rc1HeatForSetpoints` | One-node RC model. |
| `twoNodeSteady`, `twoNodeTimeConstants`, `twoNodeStep`, `twoNodeSimulate` | Two-node RC model. |
| `shermanGrimsrudFlow`, `enhancedFlow`, `airChangesPerHour`, `leakageArea`, `powerLawFlow`, `powerLawFit`, `superposeFlows` | Infiltration flow. |
| `stackPressure`, `windPressure`, `windPressureAtHeight`, `neutralLevel`, `stackFlows` | Stack and wind pressure. |
| `windSpeedPowerLaw`, `windSpeedLogLaw`, `windSpeedSite` | Wind speed at height. |
| `achFromDecay`, `achFromConstantInjection`, `achFromDecaySeries` | Air changes from tracer gas. |
| `call` | Call one function by its ABI name from `functionNames`. |

## Errors

A bad input throws `EnergyBasicError`. It has `code`, `status`, `statusName`, `position`, `field` and `reason`.
`status` is `code & 255`. `position` is the zero-based argument position, or -1.
The message is `statusName (code N)`, then the field and the reason when they exist.
`STATUS` has these kinds: OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5 and BAD_CALL 100.
An unknown function name or selector text throws code 100.

## Numbers and accuracy

Both precisions accept JavaScript numbers. `f32` rounds each real input to f32 and computes in f32.
It widens each result to a JavaScript number. Lengths and selectors stay integers.
The package checks and converts no unit. Use one consistent set of units.
Stack temperatures must be absolute.
The gate of the repository replays native results through the module and compares the bits.

## Documentation

The full interface is in https://github.com/ricemath/ricemath-energy-basic/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
