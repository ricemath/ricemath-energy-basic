# energybasic, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/energy-basic.svg)](https://pkg.go.dev/ricemath.com/energy-basic)

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

The Go package `energybasic` is a pure Go port of the Rust crate `ricemath-energy-basic`. It calculates balance point, degree days, regression fits, infiltration, pressure, leakage flows and RC models.

## Install

Install the released version 0.1.2 with `go get ricemath.com/energy-basic@v0.1.2`. Build it from a checkout for unreleased changes.

- Go version: 1.24 or later.
- Platforms: all platforms that Go 1.24 supports. The package is pure Go. It needs no cgo, no C compiler and no other module. It uses only the Go standard library.

```sh
git clone https://github.com/ricemath/ricemath-energy-basic
cd ricemath-energy-basic/go
go build ./...
go test ./...
```

To use the package, put your program in a new folder inside `go/`, for example `go/demo/main.go`. Then run `go run ./demo` from `go/`.

The import line is `import energybasic "ricemath.com/energy-basic"`.

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func main() {
	balance, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("balance_point %.10g\n", balance)
}
```

```text
balance_point 20
```

This program shows an error. The lowest temperature is not a finite number, so the call fails:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	energybasic "ricemath.com/energy-basic"
)

func main() {
	_, err := energybasic.HddMean(math.NaN(), -2.0, 0.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, energybasic.ErrInvalidInput))
	var invalid *energybasic.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

```text
invalid input: true
field=t_min reason=must be finite
invalid input t_min: must be finite
```

## Functions

Each name in the first column links to its section when it has one. The other functions work in the same way and have a comment in the code that gives their inputs.

| Name | Use |
|---|---|
| [`HddMean`](#hddmean), [`CddMean`](#cddmean), [`HddMetOffice`](#hddmetoffice), [`CddMetOffice`](#cddmetoffice) | Daily degree days. |
| [`HddMonthlyErbs`](#hddmonthlyerbs), [`CddMonthlyErbs`](#cddmonthlyerbs), `HddMonthlyHitchin`, `CddMonthlyHitchin`, `DegreeDaysHitchinMonths` | Monthly degree days. |
| [`HddSingleSine`](#hddsinglesine), [`CddSingleSine`](#cddsinglesine), [`HddDoubleSine`](#hdddoublesine), `CddDoubleSine` and the horizontal and vertical cutoff forms | Sine degree days. |
| [`HddHourly`](#hddhourly), [`CddHourly`](#cddhourly), [`DegreeDaySum`](#degreedaysum) | Hourly degree days and sums. |
| `TemperatureBins`, `DegreeDaysFromBins`, `BinEnergy` | Temperature bins. |
| [`NewPowerLawFit`](#newpowerlawfit), `DegreeDayRegression`, `VariableBaseFit` | Regression fits. |
| [`ShermanGrimsrudFlow`](#shermangrimsrudflow), [`EnhancedFlow`](#enhancedflow), [`AirChangesPerHour`](#airchangesperhour) | Infiltration flow. |
| `AchFromDecay`, `AchFromDecaySeries`, `AchFromConstantInjection` | Tracer-gas air change rates. |
| [`StackPressure`](#stackpressure), [`WindPressure`](#windpressure), `WindSpeedPowerLaw`, `WindSpeedLogLaw`, `WindSpeedSite`, `WindPressureAtHeight` | Pressure and wind. |
| [`PowerLawFlow`](#powerlawflow), [`LeakageArea`](#leakagearea), [`SuperposeFlows`](#superposeflows), `NeutralLevel`, `StackFlows` | Leakage flows. |
| [`Rc1TimeConstant`](#rc1timeconstant), [`Rc1Steady`](#rc1steady), [`Rc1Step`](#rc1step), [`Rc1HeatForSetpoint`](#rc1heatforsetpoint), `Rc1Simulate`, `Rc1HeatForSetpoints` | One-node RC model. |
| [`TwoNodeSteady`](#twonodesteady), [`TwoNodeTimeConstants`](#twonodetimeconstants), [`TwoNodeStep`](#twonodestep), `TwoNodeSimulate` | Two-node RC model. |
| [`RcNetworkSteady`](#rcnetworksteady), [`RcNetworkTimeConstants`](#rcnetworktimeconstants), [`RcNetworkStepExact`](#rcnetworkstepexact), [`RcNetworkStepCn`](#rcnetworkstepcn) | RC network of 1 to 8 nodes. |
| [`Iso13790FiveRoneCStepExact`](#iso13790fiveronecstepexact), [`Iso13790FiveRoneCStepCn`](#iso13790fiveronecstepcn), [`Iso13790FiveRoneCDemandCn`](#iso13790fiveronecdemandcn), [`Iso13790GainSplit`](#iso13790gainsplit) | ISO 13790 5R1C model and gain split. |
| `Float`, `DegreeDayKind`, `DailyMethod`, `TwoNode`, `PowerLawFit` | Types. |
| `Version` | The version of the library. |

Each section below shows how to call one function. The examples use `float64`. The units are your choice, but they must agree. The library does not convert units.

### `HddMean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `func HddMean[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddMean(2.0, 12.0, 15.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  8.5
  ```
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `CddMean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `func CddMean[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddMean(18.0, 30.0, 22.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  2
  ```
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `HddMetOffice`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `func HddMetOffice[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddMetOffice(8.0, 16.0, 15.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3.625
  ```
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `CddMetOffice`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `func CddMetOffice[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddMetOffice(18.0, 30.0, 22.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3
  ```
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `HddSingleSine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `func HddSingleSine[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddSingleSine(8.0, 16.0, 15.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3.55339
  ```
- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `CddSingleSine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `func CddSingleSine[T Float](tMin T, tMax T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | not below `t_min` |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddSingleSine(18.0, 30.0, 22.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3.01698
  ```
- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `HddDoubleSine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `func HddDoubleSine[T Float](tMin T, tMax T, tMinNext T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | none |
  | `tMinNext` | `T` | none | lowest temperature of the next day | none |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddDoubleSine(8.0, 16.0, 9.0, 15.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3.30526
  ```
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `CddDoubleSine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `func CddDoubleSine[T Float](tMin T, tMax T, tMinNext T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMin` | `T` | none | lowest temperature of the day | none |
  | `tMax` | `T` | none | highest temperature of the day | none |
  | `tMinNext` | `T` | none | lowest temperature of the next day | none |
  | `base` | `T` | none | base temperature | none |
- **Result:** Type `T`. Degree days, in the unit of the inputs.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddDoubleSine(18.0, 30.0, 19.0, 22.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  3.10093
  ```
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `HddHourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `func HddHourly[T Float](temps []T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | `[]T` | none | hourly temperatures | at least one, all finite |
  | `base` | `T` | none | base temperature | finite |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: The list is empty, or a temperature or the base is not finite. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the sum is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddHourly([]float64{10, 12, 14, 13, 11, 9}, 15.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  1
  ```
- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `CddHourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `func CddHourly[T Float](temps []T, base T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | `[]T` | none | hourly temperatures | at least one, all finite |
  | `base` | `T` | none | base temperature | finite |
- **Result:** Type `T`. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: The list is empty, or a temperature or the base is not finite. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the sum is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddHourly([]float64{24, 26, 28, 27}, 22.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.708333
  ```
- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `DegreeDaySum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `func DegreeDaySum[T Float](days [][2]T, base T, kind DegreeDayKind, method DailyMethod) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `days` | `[][2]T` | none | a list of pairs `[t_min; t_max]` | at least one pair, `t_max` not below `t_min` |
  | `base` | `T` | none | base temperature | none |
  | `kind` | `DegreeDayKind` | none | `Heating` or `Cooling` | none |
  | `method` | `DailyMethod` | none | `Mean`; `MetOffice` or `SingleSine` | none |
- **Result:** Type `T`. The sum of the degree days of all days, in the unit of the inputs.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: The list is empty. It also fails with the error of the daily function for the first day that is not valid. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when a sum is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.DegreeDaySum([][2]float64{{2, 12}, {4, 10}, {6, 14}}, 15.5, energybasic.DegreeDayKindHeating, energybasic.DailyMethodMean)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  22.5
  ```
- **Method:** It calls the daily function that you chose for each day and adds the results.

### `HddMonthlyErbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `func HddMonthlyErbs[T Float](tMean T, sigma T, base T, days T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMean` | `T` | none | mean temperature of the month | finite |
  | `sigma` | `T` | none | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | `T` | none | base temperature | finite |
  | `days` | `T` | none | number of days in the month | greater than 0 |
- **Result:** Type `T`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.HddMonthlyErbs(5.0, 3.0, 15.5, 31.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  342.544
  ```
- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `CddMonthlyErbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `func CddMonthlyErbs[T Float](tMean T, sigma T, base T, days T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tMean` | `T` | none | mean temperature of the month | finite |
  | `sigma` | `T` | none | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | `T` | none | base temperature | finite |
  | `days` | `T` | none | number of days in the month | greater than 0 |
- **Result:** Type `T`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.CddMonthlyErbs(24.0, 3.0, 22.0, 31.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  139.817
  ```
- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `BalancePoint`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `func BalancePoint[T Float](tSet T, gains T, ua T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tSet` | `T` | none | wanted indoor temperature | finite |
  | `gains` | `T` | W | mean free heat from people; lights and sun | finite |
  | `ua` | `T` | W/K | heat loss coefficient | greater than 0 |
- **Result:** Type `T`. The balance point, in the temperature unit of `t_set`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.BalancePoint(20.0, 500.0, 250.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  18
  ```
- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `DegreeDayEnergy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `func DegreeDayEnergy[T Float](ua T, degreeDays T, efficiency T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ua` | `T` | W/K | heat loss coefficient | at least 0 |
  | `degreeDays` | `T` | none | degree days of the period | at least 0 |
  | `efficiency` | `T` | none | a plain number greater than 0, for example 0.9; it can be above 1 | a plain number greater than 0, for example 0.9; it can be above 1 |
- **Result:** Type `T`. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.DegreeDayEnergy(250.0, 3000.0, 0.9)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  2e+07
  ```
- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `UaFromEnergy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `func UaFromEnergy[T Float](energy T, degreeDays T, efficiency T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `T` | Wh | energy used | at least 0 |
  | `degreeDays` | `T` | none | degree days of the same period | greater than 0 |
  | `efficiency` | `T` | none | a plain number greater than 0; it can be above 1 | a plain number greater than 0; it can be above 1 |
- **Result:** Type `T`. The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.UaFromEnergy(600000.0, 3000.0, 0.8)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  6.66667
  ```
- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `StackPressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `func StackPressure[T Float](rhoOut T, g T, height T, tIn T, tOut T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoOut` | `T` | kg/m^3 | outside air density | greater than 0 |
  | `g` | `T` | none | gravity; for example 9.81 m/s^2 | greater than 0 |
  | `height` | `T` | m | height above the neutral level | finite, can be negative |
  | `tIn` | `T` | kelvin | inside and outside absolute temperatures | greater than 0 |
  | `tOut` | `T` | kelvin | inside and outside absolute temperatures | greater than 0 |
- **Result:** Type `T`. A pressure difference, in pascals when you use the units above.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.StackPressure(1.29, 9.81, 5.0, 293.15, 273.15)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  4.31687
  ```
- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `WindPressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `func WindPressure[T Float](rho T, cp T, speed T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | kg/m^3 | air density | greater than 0 |
  | `cp` | `T` | none | wind pressure coefficient | a plain number that you choose; it can be negative |
  | `speed` | `T` | m/s | wind speed | at least 0 |
- **Result:** Type `T`. A pressure difference, in pascals when you use the units above.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `rho` is not greater than 0, or `speed` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.WindPressure(1.2, 0.6, 5.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  9
  ```
- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `PowerLawFlow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `func PowerLawFlow[T Float](c T, n T, dp T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `T` | none | flow coefficient | at least 0 |
  | `n` | `T` | none | exponent | greater than 0 and at most 1 |
  | `dp` | `T` | Pa | pressure difference | finite, can be negative |
- **Result:** Type `T`. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the flow is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.PowerLawFlow(0.05, 0.65, 10.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.223342
  ```
- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `LeakageArea`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `func LeakageArea[T Float](c T, n T, dpRef T, rho T, cd T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `T` | none | flow coefficient | at least 0 |
  | `n` | `T` | none | exponent | greater than 0 and at most 1 |
  | `dpRef` | `T` | none | reference pressure difference; for example 4 Pa | greater than 0 |
  | `rho` | `T` | none | air density | greater than 0 |
  | `cd` | `T` | none | discharge coefficient | greater than 0; use 1 for an effective leakage area |
- **Result:** Type `T`. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the area is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.LeakageArea(0.05, 0.65, 4.0, 1.2, 1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.047682
  ```
- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `SuperposeFlows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `func SuperposeFlows[T Float](qStack T, qWind T, n T, b T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `qStack` | `T` | none | flow from the stack effect | at least 0 |
  | `qWind` | `T` | same unit | flow from the wind | at least 0 |
  | `n` | `T` | none | flow exponent | greater than 0 and at most 1 |
  | `b` | `T` | none | interaction factor; your own choice | finite |
- **Result:** Type `T`. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the sum inside the power is negative or the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.SuperposeFlows(0.02, 0.015, 0.65, 0.3)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.0301755
  ```
- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `ShermanGrimsrudFlow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `func ShermanGrimsrudFlow[T Float](ela T, dt T, wind T, cStack T, cWind T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ela` | `T` | none | effective leakage area | at least 0 |
  | `dt` | `T` | none | indoor minus outdoor temperature | can be negative |
  | `wind` | `T` | none | wind speed | at least 0 |
  | `cStack` | `T` | none | your coefficients for the stack and the wind effect | at least 0 |
  | `cWind` | `T` | none | your coefficients for the stack and the wind effect | at least 0 |
- **Result:** Type `T`. An air flow, in the flow unit of your coefficients.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.ShermanGrimsrudFlow(0.05, 20.0, 5.0, 0.07, 0.04)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.0774597
  ```
- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `EnhancedFlow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `func EnhancedFlow[T Float](c T, n T, dt T, wind T, cStack T, cWind T, shelter T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `T` | none | flow coefficient | at least 0 |
  | `n` | `T` | none | exponent | greater than 0 and at most 1 |
  | `dt` | `T` | none | indoor minus outdoor temperature | can be negative |
  | `wind` | `T` | none | wind speed | at least 0 |
  | `cStack` | `T` | none | your coefficients | at least 0 |
  | `cWind` | `T` | none | your coefficients | at least 0 |
  | `shelter` | `T` | none | how much nearby objects slow the wind | at least 0 |
- **Result:** Type `T`. An air flow, in the flow unit of `c`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.EnhancedFlow(0.05, 0.65, 20.0, 5.0, 0.07, 0.04, 0.25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.0246775
  ```
- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `AirChangesPerHour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `func AirChangesPerHour[T Float](flow T, volume T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | `T` | m^3/s | air flow per second | at least 0 |
  | `volume` | `T` | m^3 | volume of the building | greater than 0 |
- **Result:** Type `T`. Air changes per hour.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.AirChangesPerHour(0.05, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  0.6
  ```
- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `NewPowerLawFit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `func NewPowerLawFit[T Float](dp []T, q []T) (PowerLawFit[T], error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | `[]T` | none | measured pressure differences | at least 2, all finite and greater than 0, not all equal |
  | `q` | `[]T` | same length | measured flows in the same order | all finite and greater than 0 |
- **Result:** A `PowerLawFit[T]` struct. Fields: `C` (flow at a pressure difference of 1), `N` (exponent) and `RSquared` (a number from 0 to 1; 1 is a perfect fit).
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when a result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.NewPowerLawFit([]float64{10, 20, 30, 40, 50}, []float64{0.08, 0.12, 0.16, 0.19, 0.22})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("c=%.6g n=%.6g r_squared=%.6g\n", value.C, value.N, value.RSquared)
  ```

  ```text
  c=0.0184783 n=0.63203 r_squared=0.998901
  ```
- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `Rc1TimeConstant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `func Rc1TimeConstant[T Float](r T, c T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `T` | K/W | thermal resistance | greater than 0 |
  | `c` | `T` | J/K | heat capacity | greater than 0 |
- **Result:** Type `T`. A time, in seconds when you use the units above.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `r` or `c` is not finite or not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the product is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.Rc1TimeConstant(0.01, 5e6)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  50000
  ```
- **Method:** It multiplies the resistance by the heat capacity.

### `Rc1Steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `func Rc1Steady[T Float](r T, tOut T, q T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `T` | K/W | thermal resistance | greater than 0 |
  | `tOut` | `T` | none | outside temperature | finite |
  | `q` | `T` | W; negative means cooling | heat input | finite |
- **Result:** Type `T`. A temperature, in the unit of `t_out`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is too large to hold. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.Rc1Steady(0.01, 0.0, 2000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  20
  ```
- **Method:** It adds the resistance times the heat input to the outside temperature.

### `Rc1Step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `func Rc1Step[T Float](r T, c T, dt T, t0 T, tOut T, q T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `T` | K/W | thermal resistance | greater than 0 |
  | `c` | `T` | J/K | heat capacity | greater than 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `t0` | `T` | none | start temperature | none |
  | `tOut` | `T` | none | outside temperature | none |
  | `q` | `T` | W | heat input | none |
- **Result:** Type `T`. The temperature at the end of the step, in the unit of `t0`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.Rc1Step(0.01, 5e6, 3600.0, 15.0, 0.0, 2000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  15.3473
  ```
- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `Rc1HeatForSetpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `func Rc1HeatForSetpoint[T Float](r T, c T, dt T, t0 T, tOut T, tSet T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `T` | K/W | thermal resistance | greater than 0 |
  | `c` | `T` | J/K | heat capacity | greater than 0 |
  | `dt` | `T` | s | length of the step | greater than 0 |
  | `t0` | `T` | none | start temperature | none |
  | `tOut` | `T` | none | outside temperature | none |
  | `tSet` | `T` | none | wanted temperature at the end | none |
- **Result:** Type `T`. A constant heat input, for example in W. A negative value means cooling.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, or `r`, `c` or `dt` is not greater than 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when the heat is too large to hold, for example when `dt` is very small. Use smaller or more moderate inputs.
- **Example:**

  ```go
  value, err := energybasic.Rc1HeatForSetpoint(0.01, 5e6, 3600.0, 15.0, 0.0, 20.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  8697.44
  ```
- **Method:** It reverses the step formula to solve for the heat input.

### `TwoNodeSteady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `func TwoNodeSteady[T Float](net *TwoNode[T], tOut T, qAir T, qMass T) ([2]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*TwoNode[T]` | none | the `TwoNode` value | none |
  | `tOut` | `T` | none | outside temperature | none |
  | `qAir` | `T` | W | heat input to the air | none |
  | `qMass` | `T` | W | heat input to the mass | none |
- **Result:** Type `[2]T`. A pair `[2]T{air, mass}` of temperatures, in the unit of `t_out`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
  value, err := energybasic.TwoNodeSteady(net, 0.0, 1000.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  14.6667 13.3333
  ```
- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `TwoNodeTimeConstants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `func TwoNodeTimeConstants[T Float](net *TwoNode[T]) ([2]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*TwoNode[T]` | none | the `TwoNode` value | all fields finite |
- **Result:** Type `[2]T`. A pair `[2]T{long, short}` of times, in seconds when you use J/K and W/K.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: A field is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
  value, err := energybasic.TwoNodeTimeConstants(net)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  85486.8 779.847
  ```
- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `TwoNodeStep`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `func TwoNodeStep[T Float](net *TwoNode[T], dt T, state [2]T, tOut T, qAir T, qMass T) ([2]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*TwoNode[T]` | none | the `TwoNode` value | none |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `state` | `[2]T` | none | the start temperatures `[air; mass]` | none |
  | `tOut` | `T` | none | outside temperature | none |
  | `qAir` | `T` | W | heat inputs | none |
  | `qMass` | `T` | W | heat inputs | none |
- **Result:** Type `[2]T`. A pair `[2]T{air, mass}` of temperatures at the end of the step.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: it fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate inputs.
- **Example:**

  ```go
  net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, GAirMass: 200, GMassOut: 20}
  value, err := energybasic.TwoNodeStep(net, 3600.0, [2]float64{15, 15}, 0.0, 1000.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  15.9227 14.901
  ```
- **Method:** It uses the exact solution of the two linked equations over the step.

### `RcNetworkSteady`

- **In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.
- **Call:** `func RcNetworkSteady[T Float](net *RcNetwork[T], tOut T, heat []T) ([]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*RcNetwork[T]` | none | `Capacitance` (J/K), `GOut` (W/K) and symmetric `G` (W/K, n by n, zero diagonal); the node count is `len(Capacitance)` | 1 to 8 nodes; capacitances above 0 are needed for a time step; conductances at least 0 |
  | `tOut` | `T` | deg C | outside temperature | finite |
  | `heat` | `[]T` | W | heat flow into each node | length `n` |
- **Result:** Type `[]T`. The steady temperature of each node, in deg C.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, the node count is 0 or above 8, a length does not match, or a capacitance or conductance is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: no steady state exists, or a result is not finite.
- **Example:**

  ```go
    net := &energybasic.RcNetwork[float64]{
    	Capacitance: []float64{1e6, 2e6},
    	GOut:        []float64{10, 5},
    	G:           [][]float64{{0, 20}, {20, 0}},
    }
  value, err := energybasic.RcNetworkSteady(net, 0.0, []float64{100, 0})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  7.14286 5.71429
  ```

### `RcNetworkTimeConstants`

- **In plain words:** Gives the time constants of the network: how fast each mode of the network settles.
- **Call:** `func RcNetworkTimeConstants[T Float](net *RcNetwork[T]) ([]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*RcNetwork[T]` | none | `Capacitance` (J/K), `GOut` (W/K) and symmetric `G` (W/K, n by n, zero diagonal); the node count is `len(Capacitance)` | 1 to 8 nodes; capacitances above 0 are needed for a time step; conductances at least 0 |
- **Result:** Type `[]T`. The `n` time constants in seconds, from the largest to the smallest.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, the node count is 0 or above 8, a length does not match, or a capacitance or conductance is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: no steady state exists, or a result is not finite.
- **Example:**

  ```go
    net := &energybasic.RcNetwork[float64]{
    	Capacitance: []float64{1e6, 2e6},
    	GOut:        []float64{10, 5},
    	G:           [][]float64{{0, 20}, {20, 0}},
    }
  value, err := energybasic.RcNetworkTimeConstants(net)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  216458 26399
  ```

### `RcNetworkStepExact`

- **In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.
- **Call:** `func RcNetworkStepExact[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*RcNetwork[T]` | none | `Capacitance` (J/K), `GOut` (W/K) and symmetric `G` (W/K, n by n, zero diagonal); the node count is `len(Capacitance)` | 1 to 8 nodes; capacitances above 0 are needed for a time step; conductances at least 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `state` | `[]T` | deg C | start temperature of each node | length `n` |
  | `tOut` | `T` | deg C | outside temperature | finite |
  | `heat` | `[]T` | W | heat flow into each node | length `n` |
- **Result:** Type `[]T`. The temperature of each node after `dt`, in deg C.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, the node count is 0 or above 8, a length does not match, a capacitance or conductance is below 0 (for a step: a capacitance is not above 0), or `dt` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: no steady state exists, or a result is not finite.
- **Example:**

  ```go
    net := &energybasic.RcNetwork[float64]{
    	Capacitance: []float64{1e6, 2e6},
    	GOut:        []float64{10, 5},
    	G:           [][]float64{{0, 20}, {20, 0}},
    }
  value, err := energybasic.RcNetworkStepExact(net, 3600.0, []float64{20, 15}, 0.0, []float64{100, 0})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  19.3188 15.0317
  ```

### `RcNetworkStepCn`

- **In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.
- **Call:** `func RcNetworkStepCn[T Float](net *RcNetwork[T], dt T, state []T, tOut T, heat []T) ([]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | `*RcNetwork[T]` | none | `Capacitance` (J/K), `GOut` (W/K) and symmetric `G` (W/K, n by n, zero diagonal); the node count is `len(Capacitance)` | 1 to 8 nodes; capacitances above 0 are needed for a time step; conductances at least 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `state` | `[]T` | deg C | start temperature of each node | length `n` |
  | `tOut` | `T` | deg C | outside temperature | finite |
  | `heat` | `[]T` | W | heat flow into each node | length `n` |
- **Result:** Type `[]T`. The temperature of each node after `dt`, in deg C.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, the node count is 0 or above 8, a length does not match, a capacitance or conductance is below 0 (for a step: a capacitance is not above 0), or `dt` is below 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: no steady state exists, or a result is not finite.
- **Example:**

  ```go
    net := &energybasic.RcNetwork[float64]{
    	Capacitance: []float64{1e6, 2e6},
    	GOut:        []float64{10, 5},
    	G:           [][]float64{{0, 20}, {20, 0}},
    }
  value, err := energybasic.RcNetworkStepCn(net, 3600.0, []float64{20, 15}, 0.0, []float64{100, 0})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value[0], value[1])
  ```

  ```text
  19.318 15.032
  ```

### `Iso13790FiveRoneCStepExact`

- **In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.
- **Call:** `func Iso13790FiveRoneCStepExact[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T]) (FiveRoneCState[T], error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `building` | `*FiveRoneC[T]` | W/K and J/K | fields `HVe`, `HIs`, `HW`, `HMs`, `HEm` (W/K) and `CM` (J/K) | each above 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `mass` | `T` | deg C | mass temperature at the start | finite |
  | `input` | `*FiveRoneCInput[T]` | deg C and W | fields `TSup`, `TExt` (deg C), `PhiAir`, `PhiSurface`, `PhiMass` (W) | finite |
- **Result:** Type `FiveRoneCState[T]`. Four temperatures in deg C: `MassEnd`, `MassMean`, `Surface` and `Air`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, `dt` is below 0, or a conductance or the capacity is not above 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: a result is not finite.
- **Example:**

  ```go
    building := &energybasic.FiveRoneC[float64]{HVe: 20, HIs: 100, HW: 30, HMs: 400, HEm: 50, CM: 3e7}
    input := &energybasic.FiveRoneCInput[float64]{TSup: -5, TExt: -5, PhiAir: 200, PhiSurface: 300, PhiMass: 250}
  value, err := energybasic.Iso13790FiveRoneCStepExact(building, 3600.0, 20.0, input)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value.Air, value.MassEnd)
  ```

  ```text
  16.1215 19.8058
  ```

### `Iso13790FiveRoneCStepCn`

- **In plain words:** The same step with the Crank-Nicolson method.
- **Call:** `func Iso13790FiveRoneCStepCn[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T]) (FiveRoneCState[T], error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `building` | `*FiveRoneC[T]` | W/K and J/K | fields `HVe`, `HIs`, `HW`, `HMs`, `HEm` (W/K) and `CM` (J/K) | each above 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `mass` | `T` | deg C | mass temperature at the start | finite |
  | `input` | `*FiveRoneCInput[T]` | deg C and W | fields `TSup`, `TExt` (deg C), `PhiAir`, `PhiSurface`, `PhiMass` (W) | finite |
- **Result:** Type `FiveRoneCState[T]`. Four temperatures in deg C: `MassEnd`, `MassMean`, `Surface` and `Air`.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, `dt` is below 0, or a conductance or the capacity is not above 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: a result is not finite.
- **Example:**

  ```go
    building := &energybasic.FiveRoneC[float64]{HVe: 20, HIs: 100, HW: 30, HMs: 400, HEm: 50, CM: 3e7}
    input := &energybasic.FiveRoneCInput[float64]{TSup: -5, TExt: -5, PhiAir: 200, PhiSurface: 300, PhiMass: 250}
  value, err := energybasic.Iso13790FiveRoneCStepCn(building, 3600.0, 20.0, input)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g\n", value.Air, value.MassEnd)
  ```

  ```text
  16.1216 19.8058
  ```

### `Iso13790FiveRoneCDemandCn`

- **In plain words:** Gives the heat power that keeps the air at a set temperature over one step.
- **Call:** `func Iso13790FiveRoneCDemandCn[T Float](building *FiveRoneC[T], dt, mass T, input *FiveRoneCInput[T], setAir T) (T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `building` | `*FiveRoneC[T]` | W/K and J/K | fields `HVe`, `HIs`, `HW`, `HMs`, `HEm` (W/K) and `CM` (J/K) | each above 0 |
  | `dt` | `T` | s | length of the step | at least 0 |
  | `mass` | `T` | deg C | mass temperature at the start | finite |
  | `input` | `*FiveRoneCInput[T]` | deg C and W | fields `TSup`, `TExt` (deg C), `PhiAir`, `PhiSurface`, `PhiMass` (W) | finite |
  | `setAir` | `T` | deg C | wanted air temperature | finite |
- **Result:** Type `T`. The heat power in W. A positive value is heating. A negative value is cooling.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, `dt` is below 0, or a conductance or the capacity is not above 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: a result is not finite.
- **Example:**

  ```go
    building := &energybasic.FiveRoneC[float64]{HVe: 20, HIs: 100, HW: 30, HMs: 400, HEm: 50, CM: 3e7}
    input := &energybasic.FiveRoneCInput[float64]{TSup: -5, TExt: -5, PhiAir: 200, PhiSurface: 300, PhiMass: 250}
  value, err := energybasic.Iso13790FiveRoneCDemandCn(building, 3600.0, 20.0, input, 21.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", value)
  ```

  ```text
  491.712
  ```

### `Iso13790GainSplit`

- **In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.
- **Call:** `func Iso13790GainSplit[T Float](phiInt, phiSol, airFraction, aM, aT, hW, hSurface T) ([3]T, error)`. `T` is `float64` or `float32`. With `float32` arguments the result is a `float32` too.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phiInt`, `phiSol` | `T` | W | internal and solar heat gains | finite |
  | `airFraction` | `T` | none | part of the internal gain that goes to the air | 0 to 1 |
  | `aM`, `aT` | `T` | m2 | effective mass area and total surface area | above 0; `aM` at most `aT` |
  | `hW` | `T` | W/K | window conductance | at least 0 |
  | `hSurface` | `T` | W/(m2 K) | surface coefficient | above 0 |
- **Result:** Type `[3]T`. Three numbers in W: air, surface and mass. A part `hW / (hSurface * aT)` of the rest goes to no node. You give all seven inputs. The library has no default for them.
- **Errors:**
  - `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). Cause: an input is not finite, `airFraction` is outside 0 to 1, `aM` or `aT` is not above 0, `aM` is above `aT`, `hW` is below 0 or `hSurface` is not above 0. Correct the input that the error names.
  - `ErrNoValue` (as `*NoValueError`). Cause: a result is not finite.
- **Example:**

  ```go
  value, err := energybasic.Iso13790GainSplit(1000.0, 0.0, 0.25, 100.0, 500.0, 0.0, 8.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g %.6g %.6g\n", value[0], value[1], value[2])
  ```

  ```text
  250 600 150
  ```

## Errors

A calculation returns a value and an `error`. A function that fills a buffer returns only an `error`. The library checks the inputs in argument order. A successful call returns a nil `error`.

- `ErrInvalidInput` marks an invalid input. Correct the input.
- `ErrNoValue` marks valid inputs with no finite result, for example when the result is too large to hold.

Use `errors.Is(err, energybasic.ErrInvalidInput)` or `errors.Is(err, energybasic.ErrNoValue)` to find the kind of an error. Use `errors.As` with `*energybasic.InvalidInputError` to read its `Name` (the argument name, for example `t_min`) and `Reason`. Use `errors.As` with `*energybasic.NoValueError` to read its `Reason`. The error text is `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- `Float` is the type set `~float32 | ~float64`. Every calculation is generic over it. Go infers the type from the arguments. You can also choose it, for example `energybasic.HddMean[float32]`.
- All arguments of one call must have the same type, and the result has that type.
- `float32` results are close to the `float64` results, but they carry less precision.
- A slice or an output buffer belongs to the caller. The library does not keep it.
- `DegreeDayKind` has the values `DegreeDayKindHeating` and `DegreeDayKindCooling`. `DailyMethod` has the values `DailyMethodMean`, `DailyMethodMetOffice` and `DailyMethodSingleSine`.
- `TwoNode[T]` has the fields `CAir`, `CMass`, `GAirOut`, `GAirMass` and `GMassOut`. `PowerLawFit[T]` has the fields `C`, `N` and `RSquared`.

## Accuracy

The tests compare each Go result with a reference value. A program with 70-digit arithmetic made the reference values, for 2286 cases in double precision and the same cases in single precision. Each case has an error limit, a small multiple of the machine epsilon (at least 16 times epsilon, scaled to the size of the inputs). Every Go result stays within its limit. The tests do not record one largest error.

Go results can differ from Rust results in the last bits. Go and Rust results are not bit-identical. These limits measure numerical error. They do not measure agreement with measured building performance.

## Release notes

Newest first. The Go package is released: v0.1.2 is on proxy.golang.org. Its version will be the version of the Rust crate. A release will be a git tag of the form `go/vX.Y.Z`. Version v0 makes no stability promise. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

- Go package v0.1.2: `go get ricemath.com/energy-basic@v0.1.2` works. Unreleased changes are in this repository only: build them from a checkout, as the Install section shows.
- Library 0.1.1 (2026-12-08): better text for users in the documentation of each function.
- Library 0.1.0 (2026-12-07): the first release of the calculations. They cover degree days (mean, Met Office, sine, hourly and monthly), balance point and degree-day energy, air infiltration, power-law pressure and flow, the blower-door fit, and one-node and two-node thermal models. All functions work for `float32` and `float64`. The library holds no table from a handbook or a standard: you give each coefficient yourself.

## Help

Ask a question or report a problem on the issues page: https://github.com/ricemath/ricemath-energy-basic/issues

## Technical notes

- The Go results take the same arithmetic steps as the Rust code. Go's `math` functions do not use the same algorithms as the Rust `libm`. Go computes the `float32` transcendental operations in `float64` and converts the result back. A product that feeds a sum is written `T(x*y) + z`: the explicit conversion stops a processor from fusing the product and the sum, so the operation order stays the same in both precisions.
- Each calculation function of the Rust crate has a Go function. The Go function keeps the Rust argument order. `InvalidInputError.Name` keeps the Rust argument spelling, such as `t_min`. `NewPowerLawFit` has a different name to avoid a clash with the result type.
- A test checks each example block of this page: it runs the program and compares the output with the block after it.
- More about the binding and its checks: https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/go.md

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate, heating_energy_year, heating_energy_from_degree_days

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
