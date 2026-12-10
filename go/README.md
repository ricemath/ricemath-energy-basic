# energybasic

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/energy-basic.svg)](https://pkg.go.dev/ricemath.com/energy-basic)

Package `energybasic` calculates basic building energy quantities: balance point, degree days, regression fits, infiltration, pressure, leakage flows and RC models. It is a port of the Rust crate in the repository https://github.com/ricemath/ricemath-energy-basic.

## Install

```sh
go get ricemath.com/energy-basic@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `BalancePoint`, `DegreeDayEnergy`, `UaFromEnergy` | Balance point and degree-day energy. |
| `HddSingleTriangle`, `CddSingleTriangle`, `HddDoubleTriangle`, `CddDoubleTriangle` | Triangle degree days. |
| `HddMean`, `CddMean`, `HddMetOffice`, `CddMetOffice` | Daily degree days. |
| `HddMonthlyErbs`, `CddMonthlyErbs`, `HddMonthlyHitchin`, `CddMonthlyHitchin`, `DegreeDaysHitchinMonths` | Monthly degree days. |
| `HddSingleSine`, `CddSingleSine`, `HddDoubleSine`, `CddDoubleSine` and the horizontal and vertical cutoff forms | Sine degree days. |
| `HddHourly`, `CddHourly`, `DegreeDaySum` | Hourly degree days and sums. |
| `TemperatureBins`, `DegreeDaysFromBins`, `BinEnergy` | Temperature bins. |
| `NewPowerLawFit`, `DegreeDayRegression`, `VariableBaseFit` | Regression fits. |
| `ShermanGrimsrudFlow`, `EnhancedFlow`, `AirChangesPerHour` | Infiltration flow. |
| `AchFromDecay`, `AchFromDecaySeries`, `AchFromConstantInjection` | Tracer-gas air change rates. |
| `StackPressure`, `WindPressure`, `WindSpeedPowerLaw`, `WindSpeedLogLaw`, `WindSpeedSite`, `WindPressureAtHeight` | Pressure and wind. |
| `PowerLawFlow`, `LeakageArea`, `SuperposeFlows`, `NeutralLevel`, `StackFlows` | Leakage flows. |
| `Rc1TimeConstant`, `Rc1Steady`, `Rc1Step`, `Rc1HeatForSetpoint`, `Rc1Simulate`, `Rc1HeatForSetpoints` | One-node RC model. |
| `TwoNodeSteady`, `TwoNodeTimeConstants`, `TwoNodeStep`, `TwoNodeSimulate` | Two-node RC model. |
| `Float`, `DegreeDayKind`, `DailyMethod`, `TwoNode`, `PowerLawFit` | Types. |
| `Version` | The version of the library. |

## Errors

A calculation returns a value and an `error`. Inputs are checked in argument order. `ErrInvalidInput` marks an invalid input. `ErrNoValue` marks valid inputs with no finite result. Use `errors.Is` to classify an error. Use `errors.As` with `*InvalidInputError` or `*NoValueError` to read its fields. The error text is `invalid input {name}: {reason}` or `no value: {reason}`.

## Accuracy

Go results can differ from Rust results in the last bits. Go and Rust results are not bit-identical. The tests keep every result within the tolerance of its fixture row. These bounds measure numerical error. They do not measure agreement with measured building performance.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/energy-basic
- https://github.com/ricemath/ricemath-energy-basic/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
