# @ricemath/energy-basic, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

This package is the library as a WebAssembly module with a JavaScript wrapper. It has TypeScript types. The wrapper does no calculation: every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/energy-basic
```

- **Supported versions:** Node 22 or later, and browsers that run WebAssembly.
- **Platforms:** any platform that runs Node 22 or such a browser. The package has no native code.
- **Module type:** the package is an ES module only. Use `import`, not `require`.
- **Release:** the package is on npm.
- **Import line:**

```js
import { load } from '@ricemath/energy-basic';
```

## Quick start

### Node: get a result

`load()` with no argument reads `energy-basic.wasm` from the folder of the package. Use `f64` for double precision and `f32` for single precision.

```js
import { load } from '@ricemath/energy-basic';

const m = await load();
const f = m.f64;
console.log(f.hddMean(2, 10, 15.5)); // prints: 9.5
console.log(f.hddMetOffice(5, 20, 15.5)); // prints: 4.125
console.log(f.rc1TimeConstant(2, 3)); // prints: 6
```

### Node: get an error

A bad input throws `EnergyBasicError`. In this call `tMax` is below `tMin`:

```js
import { load, EnergyBasicError } from '@ricemath/energy-basic';

const m = await load();
try {
  m.f64.hddMean(10, 2, 15.5);
} catch (error) {
  if (!(error instanceof EnergyBasicError)) throw error;
  console.log(error.name, error.code, error.field, error.reason); // prints: EnergyBasicError 513 t_max must be at least t_min
}
```

### Browser

Call `load()` with no argument. It reads `energy-basic.wasm` from the folder of `energy-basic.js`. A bundler can move the `.wasm` file. Then fetch the bytes yourself and pass them to `load()`. You can also pass a compiled `WebAssembly.Module`. `load(source)` accepts an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.

```html
<script type="module">
  import { load } from '/node_modules/@ricemath/energy-basic/energy-basic.js';

  const bytes = await (await fetch('/assets/energy-basic.wasm')).arrayBuffer();
  const m = await load(bytes);
  document.body.textContent = String(m.f64.hddMean(2, 10, 15.5));
</script>
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same members, so each function below exists in both. Each example uses `f = m.f64`. A **base temperature** is the outside temperature above which a building needs no heating (or below which it needs no cooling). **Degree days** measure how far, and for how long, the outside temperature is away from the base temperature. The library converts no unit: use one consistent set of units.

| Function | Use |
|---|---|
| [`hddMean`](#hddmean) | Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. |
| [`cddMean`](#cddmean) | Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. |
| [`hddMetOffice`](#hddmetoffice) | Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. |
| [`cddMetOffice`](#cddmetoffice) | Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. |
| [`hddSingleSine`](#hddsinglesine) | Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. |
| [`cddSingleSine`](#cddsinglesine) | Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. |
| [`hddDoubleSine`](#hdddoublesine) | Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. |
| [`cddDoubleSine`](#cdddoublesine) | Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. |
| [`hddHourly`](#hddhourly) | Tells you how many heating degree days a list of hourly temperatures gives. |
| [`cddHourly`](#cddhourly) | Tells you how many cooling degree days a list of hourly temperatures gives. |
| [`degreeDaySum`](#degreedaysum) | Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. |
| [`hddMonthlyErbs`](#hddmonthlyerbs) | Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. |
| [`cddMonthlyErbs`](#cddmonthlyerbs) | Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. |
| [`balancePoint`](#balancepoint) | Tells you the outside temperature below which a building needs heat. |
| [`degreeDayEnergy`](#degreedayenergy) | Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. |
| [`uaFromEnergy`](#uafromenergy) | Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. |
| [`stackPressure`](#stackpressure) | Tells you the pressure that warm air makes when it rises in a building. |
| [`windPressure`](#windpressure) | Tells you the pressure that wind puts on a wall. |
| [`powerLawFlow`](#powerlawflow) | Tells you how much air flows through the leaks of a building at a given pressure difference. |
| [`leakageArea`](#leakagearea) | Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. |
| [`superposeFlows`](#superposeflows) | Tells you the total air flow when the stack effect and the wind work together. |
| [`shermanGrimsrudFlow`](#shermangrimsrudflow) | Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. |
| [`enhancedFlow`](#enhancedflow) | Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. |
| [`airChangesPerHour`](#airchangesperhour) | Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. |
| [`powerLawFit`](#powerlawfit) | Finds the flow coefficient and the exponent of a building from blower-door measurements. |
| [`rc1TimeConstant`](#rc1timeconstant) | Tells you how fast a room or a wall reacts to a change in outside temperature. |
| [`rc1Steady`](#rc1steady) | Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. |
| [`rc1Step`](#rc1step) | Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. |
| [`rc1HeatForSetpoint`](#rc1heatforsetpoint) | Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. |
| [`twoNodeSteady`](#twonodesteady) | Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. |
| [`twoNodeTimeConstants`](#twonodetimeconstants) | Tells you how fast a two-node model reacts. |
| [`twoNodeStep`](#twonodestep) | Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. |
| [Other functions](#other-functions) | Triangle, cutoff, Hitchin, wind, tracer-gas, regression, bin and network functions, and `call`. |

### `hddMean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `f.hddMean(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddMean(2, 10, 15.5)); // prints: 9.5
  ```

  The same call on `m.f32` gives `9.5` (single precision).
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cddMean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `f.cddMean(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddMean(12, 30, 18)); // prints: 3
  ```

  The same call on `m.f32` gives `3` (single precision).
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hddMetOffice`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `f.hddMetOffice(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddMetOffice(5, 20, 15.5)); // prints: 4.125
  ```

  The same call on `m.f32` gives `4.125` (single precision).
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cddMetOffice`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `f.cddMetOffice(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddMetOffice(12, 30, 18)); // prints: 4.5
  ```

  The same call on `m.f32` gives `4.5` (single precision).
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hddSingleSine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `f.hddSingleSine(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddSingleSine(5, 20, 15.5)); // prints: 4.0809883631383626
  ```

  The same call on `m.f32` gives `4.080987930297852` (single precision).
- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cddSingleSine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `f.cddSingleSine(tMin, tMax, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddSingleSine(12, 30, 18)); // prints: 4.525469292379497
  ```

  The same call on `m.f32` gives `4.5254693031311035` (single precision).
- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hddDoubleSine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `f.hddDoubleSine(tMin, tMax, tMinNext, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `tMinNext` | `number` | temperature | lowest temperature of the next day | finite; not above `tMax` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddDoubleSine(5, 20, 7, 15.5)); // prints: 3.6243698830430504
  ```

  The same call on `m.f32` gives `3.6243696212768555` (single precision).
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cddDoubleSine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `f.cddDoubleSine(tMin, tMax, tMinNext, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `number` | temperature | lowest temperature of the day | finite |
  | `tMax` | `number` | temperature | highest temperature of the day | finite; not below `tMin` |
  | `tMinNext` | `number` | temperature | lowest temperature of the next day | finite; not above `tMax` |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddDoubleSine(12, 30, 14, 18)); // prints: 4.698725770366666
  ```

  The same call on `m.f32` gives `4.698725700378418` (single precision).
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hddHourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `f.hddHourly(temps, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | `number[]` | temperature | hourly temperatures | at least 1 value; all finite |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddHourly([10, 12, 14, 16, 14, 11], 15.5)); // prints: 0.6875
  ```

  The same call on `m.f32` gives `0.6875` (single precision).
- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cddHourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `f.cddHourly(temps, base)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | `number[]` | temperature | hourly temperatures | at least 1 value; all finite |
  | `base` | `number` | temperature | base temperature | finite |

- **Result:** `number`. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddHourly([16, 19, 22, 24, 21, 18], 18)); // prints: 0.5833333333333334
  ```

  The same call on `m.f32` gives `0.5833333134651184` (single precision).
- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degreeDaySum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `f.degreeDaySum(days, base, kind, method)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `days` | `[number, number][]` | temperature | list of `[tMin, tMax]` pairs | at least 1 pair; `tMax` not below `tMin` |
  | `base` | `number` | temperature | base temperature | finite |
  | `kind` | `"heating" or "cooling"` | none | which degree days to count | one of the two texts |
  | `method` | `"mean", "met_office" or "single_sine"` | none | method for one day | one of the three texts |

- **Result:** `number`. The sum of the degree days of all days, in the unit of the inputs.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.degreeDaySum([[5, 15], [8, 22], [12, 30]], 15.5, "heating", "single_sine")); // prints: 8.652488940926988
  ```

  The same call on `m.f32` gives `8.652488708496094` (single precision).
- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hddMonthlyErbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `f.hddMonthlyErbs(tMean, sigma, base, days)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMean` | `number` | temperature | mean temperature of the month | finite |
  | `sigma` | `number` | temperature | standard deviation of the daily mean temperatures | finite; greater than 0 |
  | `base` | `number` | temperature | base temperature | finite |
  | `days` | `number` | days | number of days in the month | finite; greater than 0 |

- **Result:** `number`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.hddMonthlyErbs(5, 3, 15.5, 31)); // prints: 342.54393433724863
  ```

  The same call on `m.f32` gives `342.5439147949219` (single precision).
- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cddMonthlyErbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `f.cddMonthlyErbs(tMean, sigma, base, days)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMean` | `number` | temperature | mean temperature of the month | finite |
  | `sigma` | `number` | temperature | standard deviation of the daily mean temperatures | finite; greater than 0 |
  | `base` | `number` | temperature | base temperature | finite |
  | `days` | `number` | days | number of days in the month | finite; greater than 0 |

- **Result:** `number`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.cddMonthlyErbs(24, 2.5, 18, 31)); // prints: 212.4422145871057
  ```

  The same call on `m.f32` gives `212.4422149658203` (single precision).
- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balancePoint`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `f.balancePoint(tSet, gains, ua)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tSet` | `number` | temperature | wanted indoor temperature | finite |
  | `gains` | `number` | W (for example) | mean free heat from people, lights and sun | finite |
  | `ua` | `number` | W/K (for example) | heat loss coefficient | finite; greater than 0 |

- **Result:** `number`. The balance point, in the temperature unit of `t_set`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.balancePoint(20, 500, 250)); // prints: 18
  ```

  The same call on `m.f32` gives `18` (single precision).
- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degreeDayEnergy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `f.degreeDayEnergy(ua, degreeDays, efficiency)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ua` | `number` | W/K (for example) | heat loss coefficient | finite; at least 0 |
  | `degreeDays` | `number` | K days | degree days of the period | finite; at least 0 |
  | `efficiency` | `number` | none | efficiency of the heating system | finite; greater than 0; can be above 1 |

- **Result:** `number`. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.degreeDayEnergy(250, 300, 0.9)); // prints: 2000000
  ```

  The same call on `m.f32` gives `2000000` (single precision).
- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `uaFromEnergy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `f.uaFromEnergy(energy, degreeDays, efficiency)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `number` | Wh (for example) | energy used | finite; at least 0 |
  | `degreeDays` | `number` | K days | degree days of the same period | finite; greater than 0 |
  | `efficiency` | `number` | none | efficiency of the heating system | finite; greater than 0; can be above 1 |

- **Result:** `number`. The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.uaFromEnergy(2000000, 300, 0.9)); // prints: 250
  ```

  The same call on `m.f32` gives `250` (single precision).
- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stackPressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `f.stackPressure(rhoOut, g, height, tIn, tOut)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoOut` | `number` | kg/m^3 (for example) | outside air density | finite; greater than 0 |
  | `g` | `number` | m/s^2 (for example) | gravity | finite; greater than 0 |
  | `height` | `number` | m (for example) | height above the neutral level | finite; can be negative |
  | `tIn` | `number` | K (for example) | inside absolute temperature | finite; greater than 0 |
  | `tOut` | `number` | K (for example) | outside absolute temperature | finite; greater than 0 |

- **Result:** `number`. A pressure difference, in pascals when you use the units above.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.stackPressure(1.3, 9.81, 5, 293.15, 273.15)); // prints: 4.3503325942350335
  ```

  The same call on `m.f32` gives `4.350332736968994` (single precision).
- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `windPressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `f.windPressure(rho, cp, speed)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `number` | kg/m^3 (for example) | air density | finite; greater than 0 |
  | `cp` | `number` | none | wind pressure coefficient | finite; can be negative |
  | `speed` | `number` | m/s (for example) | wind speed | finite; at least 0 |

- **Result:** `number`. A pressure difference, in pascals when you use the units above.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.windPressure(1.2, 0.6, 5)); // prints: 9
  ```

  The same call on `m.f32` gives `9` (single precision).
- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `powerLawFlow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `f.powerLawFlow(c, n, dp)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `number` | flow unit | flow coefficient | finite; at least 0 |
  | `n` | `number` | none | flow exponent | finite; greater than 0 and at most 1 |
  | `dp` | `number` | Pa (for example) | pressure difference | finite; can be negative |

- **Result:** `number`. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.powerLawFlow(0.05, 0.65, 4)); // prints: 0.12311444133449163
  ```

  The same call on `m.f32` gives `0.1231144443154335` (single precision).
- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakageArea`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `f.leakageArea(c, n, dpRef, rho, cd)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `number` | flow unit | flow coefficient | finite; at least 0 |
  | `n` | `number` | none | flow exponent | finite; greater than 0 and at most 1 |
  | `dpRef` | `number` | Pa (for example) | reference pressure difference | finite; greater than 0 |
  | `rho` | `number` | kg/m^3 (for example) | air density | finite; greater than 0 |
  | `cd` | `number` | none | discharge coefficient (1 for an effective leakage area) | finite; greater than 0 |

- **Result:** `number`. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.leakageArea(0.05, 0.65, 4, 1.2, 1)); // prints: 0.047682018096611614
  ```

  The same call on `m.f32` gives `0.0476820208132267` (single precision).
- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superposeFlows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `f.superposeFlows(qStack, qWind, n, b)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `qStack` | `number` | flow unit | flow from the stack effect | finite; at least 0 |
  | `qWind` | `number` | flow unit | flow from the wind | finite; at least 0 |
  | `n` | `number` | none | flow exponent | finite; greater than 0 and at most 1 |
  | `b` | `number` | none | interaction factor, your own choice | finite |

- **Result:** `number`. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.superposeFlows(0.03, 0.02, 0.65, 0.1)); // prints: 0.04086981459542548
  ```

  The same call on `m.f32` gives `0.0408698171377182` (single precision).
- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `shermanGrimsrudFlow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `f.shermanGrimsrudFlow(ela, dt, wind, cStack, cWind)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ela` | `number` | area unit | effective leakage area | finite; at least 0 |
  | `dt` | `number` | temperature | indoor minus outdoor temperature | finite; can be negative |
  | `wind` | `number` | m/s (for example) | wind speed | finite; at least 0 |
  | `cStack` | `number` | your unit | stack coefficient | finite; at least 0 |
  | `cWind` | `number` | your unit | wind coefficient | finite; at least 0 |

- **Result:** `number`. An air flow, in the flow unit of your coefficients.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.shermanGrimsrudFlow(0.05, 20, 4, 0.00015, 0.0001)); // prints: 0.0033911649915626344
  ```

  The same call on `m.f32` gives `0.003391165053471923` (single precision).
- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhancedFlow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `f.enhancedFlow(c, n, dt, wind, cStack, cWind, shelter)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `number` | flow unit | flow coefficient | finite; at least 0 |
  | `n` | `number` | none | flow exponent | finite; greater than 0 and at most 1 |
  | `dt` | `number` | temperature | indoor minus outdoor temperature | finite; can be negative |
  | `wind` | `number` | m/s (for example) | wind speed | finite; at least 0 |
  | `cStack` | `number` | your unit | stack coefficient | finite; at least 0 |
  | `cWind` | `number` | your unit | wind coefficient | finite; at least 0 |
  | `shelter` | `number` | none | how much nearby objects slow the wind | finite; at least 0 |

- **Result:** `number`. An air flow, in the flow unit of `c`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.enhancedFlow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6)); // prints: 0.04692766996388961
  ```

  The same call on `m.f32` gives `0.04692767187952995` (single precision).
- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `airChangesPerHour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `f.airChangesPerHour(flow, volume)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | `number` | m^3/s (for example) | air flow per second | finite; at least 0 |
  | `volume` | `number` | m^3 (for example) | volume of the building | finite; greater than 0 |

- **Result:** `number`. Air changes per hour.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.airChangesPerHour(0.02, 250)); // prints: 0.288
  ```

  The same call on `m.f32` gives `0.2879999876022339` (single precision).
- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `powerLawFit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `f.powerLawFit(dp, q)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | `number[]` | Pa (for example) | measured pressure differences | at least 2 values; all finite and greater than 0; not all equal |
  | `q` | `number[]` | flow unit | measured flows, in the same order as `dp` | same length as `dp`; all finite and greater than 0 |

- **Result:** object `PowerLawFit`: `c` (flow at a pressure difference of 1), `n` (exponent) and `rSquared` (0 to 1; 1 is a perfect fit).
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(JSON.stringify(f.powerLawFit([10, 20, 30, 50], [0.4, 0.62, 0.8, 1.1]))); // prints: {"c":0.09415418501195208,"n":0.6287200298761643,"rSquared":0.9999877159924596}
  ```

  The same call on `m.f32` gives `{"c":0.09415420889854431,"n":0.6287199258804321,"rSquared":0.9999876022338867}` (single precision).
- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1TimeConstant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `f.rc1TimeConstant(r, c)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `number` | K/W (for example) | thermal resistance | finite; greater than 0 |
  | `c` | `number` | J/K (for example) | heat capacity | finite; greater than 0 |

- **Result:** `number`. A time, in seconds when you use the units above.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.rc1TimeConstant(2, 3)); // prints: 6
  ```

  The same call on `m.f32` gives `6` (single precision).
- **Method:** It multiplies the resistance by the heat capacity.

### `rc1Steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `f.rc1Steady(r, tOut, q)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `number` | K/W (for example) | thermal resistance | finite; greater than 0 |
  | `tOut` | `number` | temperature | outside temperature | finite |
  | `q` | `number` | W (for example) | heat input; negative means cooling | finite |

- **Result:** `number`. A temperature, in the unit of `t_out`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.rc1Steady(0.01, 5, 1500)); // prints: 20
  ```

  The same call on `m.f32` gives `20` (single precision).
- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1Step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `f.rc1Step(r, c, dt, t0, tOut, q)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `number` | K/W (for example) | thermal resistance | finite; greater than 0 |
  | `c` | `number` | J/K (for example) | heat capacity | finite; greater than 0 |
  | `dt` | `number` | s (for example) | length of the step | finite; at least 0 |
  | `t0` | `number` | temperature | start temperature | finite |
  | `tOut` | `number` | temperature | outside temperature | finite |
  | `q` | `number` | W (for example) | heat input | finite |

- **Result:** `number`. The temperature at the end of the step, in the unit of `t0`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.rc1Step(0.01, 2e6, 3600, 20, 5, 1500)); // prints: 20
  ```

  The same call on `m.f32` gives `20` (single precision).
- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1HeatForSetpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `f.rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `number` | K/W (for example) | thermal resistance | finite; greater than 0 |
  | `c` | `number` | J/K (for example) | heat capacity | finite; greater than 0 |
  | `dt` | `number` | s (for example) | length of the step | finite; greater than 0 |
  | `t0` | `number` | temperature | start temperature | finite |
  | `tOut` | `number` | temperature | outside temperature | finite |
  | `tSet` | `number` | temperature | wanted temperature at the end of the step | finite |

- **Result:** `number`. A constant heat input, for example in W. A negative value means cooling.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  console.log(f.rc1HeatForSetpoint(0.01, 2e6, 3600, 18, 5, 20)); // prints: 2514.109492359814
  ```

  The same call on `m.f32` gives `2514.109375` (single precision).
- **Method:** It reverses the step formula to solve for the heat input.

### `twoNodeSteady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `f.twoNodeSteady(net, tOut, qAir, qMass)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `TwoNode` | see below | heat capacities and conductances of the two nodes | capacities greater than 0; conductances at least 0; each node has a path to the outside |
  | `tOut` | `number` | temperature | outside temperature | finite |
  | `qAir` | `number` | W (for example) | heat input to the air | finite |
  | `qMass` | `number` | W (for example) | heat input to the mass | finite |

  `net` is an object `{ cAir, cMass, gAirOut, gAirMass, gMassOut }` (type `TwoNode`). `cAir` and `cMass` are the heat capacities (J/K). The three `g` fields are conductances (W/K).

- **Result:** `[number, number]`: `[air, mass]`, in the unit of `tOut`.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };
  console.log(JSON.stringify(f.twoNodeSteady(net, 5, 1000, 200))); // prints: [15,15]
  ```

  The same call on `m.f32` gives `[15,15]` (single precision).
- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `twoNodeTimeConstants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `f.twoNodeTimeConstants(net)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `TwoNode` | see below | heat capacities and conductances of the two nodes | capacities greater than 0; conductances at least 0; each node has a path to the outside |

  `net` is an object `{ cAir, cMass, gAirOut, gAirMass, gMassOut }` (type `TwoNode`). `cAir` and `cMass` are the heat capacities (J/K). The three `g` fields are conductances (W/K).

- **Result:** `[number, number]`: `[long, short]`, in seconds for J/K and W/K.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };
  console.log(JSON.stringify(f.twoNodeTimeConstants(net))); // prints: [200325.1989600534,1610.2849109143565]
  ```

  The same call on `m.f32` gives `[200325.1875,1610.284912109375]` (single precision).
- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `twoNodeStep`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `f.twoNodeStep(net, dt, state, tOut, qAir, qMass)`. Use `m.f32` instead of `m.f64` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `TwoNode` | see below | heat capacities and conductances of the two nodes | capacities greater than 0; conductances at least 0; each node has a path to the outside |
  | `dt` | `number` | s (for example) | length of the step | finite; at least 0 |
  | `state` | `[number, number]` | temperature | start temperatures `[air, mass]` | finite |
  | `tOut` | `number` | temperature | outside temperature | finite |
  | `qAir` | `number` | W (for example) | heat input to the air | finite |
  | `qMass` | `number` | W (for example) | heat input to the mass | finite |

  `net` is an object `{ cAir, cMass, gAirOut, gAirMass, gMassOut }` (type `TwoNode`). `cAir` and `cMass` are the heat capacities (J/K). The three `g` fields are conductances (W/K).

- **Result:** `[number, number]`: `[air, mass]` at the end of the step, in the unit of the start temperatures.
- **Errors:** The call throws `EnergyBasicError` with `status` 1 (`INVALID_INPUT`) when this is true: An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. To correct it, read `error.field` and `error.reason`, then change that input to meet the limits in the table.
- **Example:**

  ```js
  import { load } from '@ricemath/energy-basic';

  const m = await load();
  const f = m.f64;
  const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };
  console.log(JSON.stringify(f.twoNodeStep(net, 3600, [20, 19], 5, 1000, 200))); // prints: [18.52556503634016,18.986967529512924]
  ```

  The same call on `m.f32` gives `[18.52556610107422,18.986967086791992]` (single precision).
- **Method:** It uses the exact solution of the two linked equations over the step.

### Other functions

These members of `f64` and `f32` are in the type declarations. Each throws `EnergyBasicError` for an invalid input.

| Call | Use |
|---|---|
| `hddSingleTriangle(tMin, tMax, base)` | Heating degree days of one day, triangle method. |
| `cddSingleTriangle(tMin, tMax, base)` | Cooling degree days of one day, triangle method. |
| `hddDoubleTriangle(tMin, tMax, tMinNext, base)` | Heating degree days of one day, double triangle method. |
| `cddDoubleTriangle(tMin, tMax, tMinNext, base)` | Cooling degree days of one day, double triangle method. |
| `cddSingleSineHorizontal(tMin, tMax, base, upper)` | Cooling degree days with an upper cutoff (horizontal). |
| `cddSingleSineVertical(tMin, tMax, base, upper)` | Cooling degree days with an upper cutoff (vertical). |
| `cddDoubleSineHorizontal(tMin, tMax, tMinNext, base, upper)` | Cooling degree days with an upper cutoff (horizontal), double sine. |
| `cddDoubleSineVertical(tMin, tMax, tMinNext, base, upper)` | Cooling degree days with an upper cutoff (vertical), double sine. |
| `hddMonthlyHitchin(a, b, c, d)` | Monthly heating degree days, Hitchin method. |
| `cddMonthlyHitchin(a, b, c, d)` | Monthly cooling degree days, Hitchin method. |
| `degreeDaysHitchinMonths(months, base, k, kind)` | Degree days of a list of months, Hitchin method. |
| `degreeDayRegression(temps, energy, base, kind)` | Fit of energy against degree days. Returns `{ intercept, slope, rSquared }`. |
| `variableBaseFit(temps, energy, kind, baseLo, baseHi, steps)` | Fit with a variable base temperature. Returns `{ intercept, slope, rSquared, base }`. |
| `temperatureBins(temps, lowest, width, hours)` | Hours of temperature in bins. |
| `degreeDaysFromBins(temps, hours, base, kind)` | Degree days from temperature bins. |
| `binEnergy(temps, hours, ua, balance, efficiency)` | Energy from temperature bins. |
| `windPressureAtHeight(a, b, c, d, e, f)` | Wind pressure at a height. |
| `windSpeedPowerLaw(a, b, c, d)` | Wind speed at a height, power law. |
| `windSpeedLogLaw(a, b, c, d)` | Wind speed at a height, log law. |
| `windSpeedSite(a, b, c, d, e, f, g)` | Wind speed at a site. |
| `neutralLevel(leaks, rhoOut, g, tIn, tOut)` | Neutral level of a list of leaks. |
| `stackFlows(leaks, rhoOut, g, tIn, tOut, out?)` | Flow of each leak from the stack effect. |
| `achFromDecay(a, b, c, d)` | Air changes per hour from tracer-gas decay. |
| `achFromConstantInjection(a, b, c, d)` | Air changes per hour from constant tracer-gas injection. |
| `achFromDecaySeries(times, conc, cOut)` | Air changes per hour from a series of decay readings. |
| `rc1Simulate(r, c, dt, t0, tOut, q, out?)` | One-node model over a list of steps. |
| `rc1HeatForSetpoints(r, c, dt, t0, tOut, tSet, out?)` | Heat for a list of set points, one-node model. |
| `twoNodeSimulate(net, dt, state, tOut, qAir, qMass, out?)` | Two-node model over a list of steps. |
| `fiveR1cStepCn(b, dt, mass, input)` | Crank-Nicolson step of the ISO 13790 5R1C model. Returns `[massEnd, massMean, surface, air]`. |
| `fiveR1cStepExact(b, dt, mass, input)` | Exact step of the 5R1C mass node. Same result. |
| `fiveR1cDemandCn(b, dt, mass, input, setAir)` | Heat flow that holds the air at `setAir` over one step. |
| `iso13790GainSplit(phiInt, phiSol, airFraction, aM, aT, hW, hSurface)` | Air, surface and mass shares of the gains. |
| `rcNetworkSteady(net, tOut, heat)` | Steady node temperatures of a network of 1 to 8 nodes. |
| `rcNetworkTimeConstants(net)` | Time constants of the network. |
| `rcNetworkStepExact(net, dt, state, tOut, heat)` | Exact step of the network. |
| `rcNetworkStepCn(net, dt, state, tOut, heat)` | Crank-Nicolson step of the network. |
| `call(name, args)` | Call one function by its ABI name from `functionNames`. Returns a `Float64Array`. |

The meaning of the parameters `a` to `g` is in the [WebAssembly document](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/wasm.md).

## Errors

A bad input throws `EnergyBasicError`. It has these members:

- `code`: the full code. It is the kind plus 256 times (the zero-based argument position plus 1).
- `status`: the kind, `code & 255`.
- `statusName`: the name of the kind.
- `position`: the zero-based argument position, or -1.
- `field`: the name of the input that failed.
- `reason`: the cause, in words.

The message is `statusName (code N)`, then the field and the reason when they exist.

`STATUS` has these kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.

- **INVALID_INPUT (1):** an input is outside its limits. Change the input that `field` names.
- **BAD_CALL (100):** an unknown function name, a wrong selector text (for example a wrong `kind` or `method`) or a bad list layout. Use the names in this page.

## Number types

The plain calls keep their existing names and results. Use `m.f64` for double
precision and `m.f32` for single precision. Both namespaces also have the suffix
forms below. Selectors and lengths keep their existing types.

`nameF32` accepts numbers, rounds real inputs with `Math.fround`, computes with the
single precision binding, and returns single precision values as JavaScript numbers.
An input above the single precision range is rejected by the binding.

`nameRatio` accepts a `bigint` integer or `{ num, den }` with `bigint` parts for each
real input. You can mix them, including inside lists and input structures. Each part
must fit a signed 64-bit integer. The denominator must be nonzero. For a rounded
form, an integer that a JavaScript number cannot hold exactly, such as `2n ** 53n + 1n`,
is an error. A ratio is rounded once to double precision. An exact form returns a
reduced `{ num, den }` result; other forms keep the plain result shape.

```js
import { load } from '@ricemath/energy-basic';
const m = await load();
console.log(m.f64.hddMeanF32(4, 16, 18)); // prints: 8
console.log(m.f64.hddMeanRatio(4n, 16n, 18n)); // prints: 8
const exact = m.f64.rc1TimeConstantRatio({ num: 1n, den: 200n }, 2000000n);
console.log(String(exact.num), String(exact.den)); // prints: 10000 1
```

The declarations include `Ratio`, `ExactInput`, and the input and result types of
every generated form. Lists use the binding's existing fixed WebAssembly storage;
the library does not allocate for these calls. A form marked `-` in the number-form
table is absent here too. In particular, ratio forms are absent for mutable-output
`stackFlows`, `temperatureBins`, `rc1Simulate`, and `rc1HeatForSetpoints`, and for
`twoNodeTimeConstants` and the four `rcNetwork` functions: the core table has no
ratio form for their output storage or network representation. The other absent
entries are listed below with their reason.

<!-- BEGIN NUMBER EXCEPTIONS -->
<!-- @generated by tools/gen_wasm_forms.py. -->
- `batch_kernel`: no plain JavaScript ABI entry can carry this input.
- `balance_point_batch`: no plain JavaScript ABI entry can carry this input.
- `degree_day_energy_batch`: no plain JavaScript ABI entry can carry this input.
- `ua_from_energy_batch`: no plain JavaScript ABI entry can carry this input.
- `air_changes_per_hour_batch`: no plain JavaScript ABI entry can carry this input.
<!-- END NUMBER EXCEPTIONS -->

## Measured inputs and uncertainty

This section is separate from the plain calls above. A plain call takes numbers and returns a number. It does not change.

Each real input of the functions in `docs/uncertainty-scope.md` can also be a record `{ value, stdDev }`. Use the same function name and the same argument order. You can mix records and numbers. A number is an exact input. The function then returns `{ value, stdDev, gradient, warnings }` instead of a number.

```js
import { load } from '@ricemath/energy-basic';

const m = await load();
const plain = m.f64.hddMean(5, 15, 18);
const measured = m.f64.hddMean({ value: 5, stdDev: 0.5 }, 15, { value: 18, stdDev: 0.5 });
console.log(plain); // prints: 8
console.log(measured.value, measured.stdDev.toFixed(4)); // prints: 8 0.5590
console.log(measured.gradient.join(' ')); // prints: -0.5 -0.5 1
```

- **Plain calls do not change:** the result bits, the errors and the return type are the same as before.
- **Independent inputs:** the standard deviations are combined as if the inputs are independent. The package does not take a correlation matrix.
- **Gradient:** `gradient` has the partial derivative of the result for each input, in argument order, also for exact inputs.
- **Warnings:** when two standard deviations reach a limit of an input, `warnings` has `near_limit: <input>` and `console.warn` prints it. The value is still valid.
- **Errors:** a negative, infinite or NaN `stdDev` throws `EnergyBasicError` with the field `std_dev`. A result with no finite uncertainty (for example a jump at a seam) throws with status `NO_VALUE`. A function with several outputs gives `null` for an output with no uncertainty and names the reason in `unavailable`.
- **Uncertain objects:** an `Uncertain` object of RiceMath is rejected. It would lose its correlations. Pass a record instead.

### Correlated inputs

For inputs that are not independent, use the gradient `g` and your covariance matrix `C`. The standard deviation of the result is `sqrt(g C gᵀ)`:

```js
import { load } from '@ricemath/energy-basic';

const m = await load();
const r = m.f64.hddMean({ value: 5, stdDev: 0.5 }, 15, { value: 18, stdDev: 0.5 });
const cov = [[0.25, 0, 0.2], [0, 0, 0], [0.2, 0, 0.25]];
const g = r.gradient;
let variance = 0;
for (let i = 0; i < 3; i += 1) for (let j = 0; j < 3; j += 1) variance += g[i] * cov[i][j] * g[j];
console.log(Math.sqrt(variance).toFixed(4)); // prints: 0.3354
```

## Accuracy

The tests of the repository run the native Rust results through the module, in both precisions. They compare 2526 results for each precision, bit by bit. Each result has the same bits as the Rust library. The largest difference is 0.

## Release notes

Newest first. Only what a user of JavaScript and TypeScript can see.

- **Unreleased:** generated `F32` and `Ratio` forms, with signed 64-bit bigint inputs and exact ratio results where supported.
- New: the library as a WebAssembly module with a JavaScript wrapper. The results have the same bits as the Rust library.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

These notes are for people who build or check the package.

- The module has no imports. `load` takes bytes or a compiled module and does not fetch files.
- Use one module instance for one thread. Each call replaces the argument, result and error storage. The wrapper returns copies of results and error details.
- A Rust panic is a `WebAssembly.RuntimeError` trap.
- Build from a checkout: `cargo build --release --target wasm32-unknown-unknown -p ricemath-energy-basic-wasm`, then `bash wasm/build-npm.sh`.
- The full interface, the module ABI and the call numbers are in the [WebAssembly document](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/wasm.md).
- The repository checks run the native results through the module (`wasm/tests/replay.mjs`), compare the types (`wasm/tests/check-types.mjs`) and run the examples of this page (`wasm/tests/readme.mjs`).
- Licence: MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
