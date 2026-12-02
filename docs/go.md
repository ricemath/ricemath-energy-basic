# Pure Go package

The package `energybasic` in `go/` ports every public Rust calculation function using only the Go standard library. It has no C library or Rust runtime dependency.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, shared types, errors and fixture reader | done |
| 2 | Balance point and degree-day energy | done |
| 3 | Daily mean, Met Office and triangle degree days | done |
| 4 | Monthly degree days and regression fits | done |
| 5 | Infiltration, stack and wind pressure, leakage flows | done |
| 6 | One-node and two-node RC models and simulation | done |
| 7 | Sine degree days, cutoffs and series | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Go 1.24 or newer is required. The module path is `github.com/ricemath/ricemath-energy-basic-rust/go`; its package name is `energybasic`. The package is not published. Clone this repository and add a local replacement to your application's `go.mod`, adjusting the relative path to the clone:

```gomod
require github.com/ricemath/ricemath-energy-basic-rust/go v0.0.0

replace github.com/ricemath/ricemath-energy-basic-rust/go => ../ricemath-energy-basic-rust/go
```

Import `github.com/ricemath/ricemath-energy-basic-rust/go` as `energybasic`.

## API

Each calculation uses the generic type set `Float` (`~float32 | ~float64`), which also accepts named types with either underlying type. Choose a precision with typed arguments or an explicit type argument, for example `energybasic.HddMean[float32]`. Calculations return a value and an `error`; simulation and buffer-filling functions return only an `error`. Slices and output buffers belong to the caller.

The tables map all 60 Rust functions and the shared types and error variants to Go. Function arguments follow Rust order; see the Go function comments for input domains and buffer lengths. `NewPowerLawFit` avoids a name collision with the result type.

| Rust function | Go function |
|---|---|
| `balance_point` | `BalancePoint` |
| `degree_day_energy` | `DegreeDayEnergy` |
| `ua_from_energy` | `UaFromEnergy` |
| `hdd_single_triangle` | `HddSingleTriangle` |
| `cdd_single_triangle` | `CddSingleTriangle` |
| `hdd_double_triangle` | `HddDoubleTriangle` |
| `cdd_double_triangle` | `CddDoubleTriangle` |
| `hdd_mean` | `HddMean` |
| `cdd_mean` | `CddMean` |
| `hdd_met_office` | `HddMetOffice` |
| `cdd_met_office` | `CddMetOffice` |
| `power_law_fit` | `NewPowerLawFit` |
| `degree_day_regression` | `DegreeDayRegression` |
| `variable_base_fit` | `VariableBaseFit` |
| `sherman_grimsrud_flow` | `ShermanGrimsrudFlow` |
| `enhanced_flow` | `EnhancedFlow` |
| `air_changes_per_hour` | `AirChangesPerHour` |
| `ach_from_decay` | `AchFromDecay` |
| `ach_from_decay_series` | `AchFromDecaySeries` |
| `ach_from_constant_injection` | `AchFromConstantInjection` |
| `hdd_monthly_erbs` | `HddMonthlyErbs` |
| `cdd_monthly_erbs` | `CddMonthlyErbs` |
| `hdd_monthly_hitchin` | `HddMonthlyHitchin` |
| `cdd_monthly_hitchin` | `CddMonthlyHitchin` |
| `degree_days_hitchin_months` | `DegreeDaysHitchinMonths` |
| `stack_pressure` | `StackPressure` |
| `wind_pressure` | `WindPressure` |
| `wind_speed_power_law` | `WindSpeedPowerLaw` |
| `wind_speed_log_law` | `WindSpeedLogLaw` |
| `wind_speed_site` | `WindSpeedSite` |
| `wind_pressure_at_height` | `WindPressureAtHeight` |
| `power_law_flow` | `PowerLawFlow` |
| `leakage_area` | `LeakageArea` |
| `superpose_flows` | `SuperposeFlows` |
| `neutral_level` | `NeutralLevel` |
| `stack_flows` | `StackFlows` |
| `rc1_time_constant` | `Rc1TimeConstant` |
| `rc1_steady` | `Rc1Steady` |
| `rc1_step` | `Rc1Step` |
| `rc1_heat_for_setpoint` | `Rc1HeatForSetpoint` |
| `rc1_simulate` | `Rc1Simulate` |
| `rc1_heat_for_setpoints` | `Rc1HeatForSetpoints` |
| `two_node_steady` | `TwoNodeSteady` |
| `two_node_time_constants` | `TwoNodeTimeConstants` |
| `two_node_step` | `TwoNodeStep` |
| `two_node_simulate` | `TwoNodeSimulate` |
| `hdd_single_sine` | `HddSingleSine` |
| `cdd_single_sine` | `CddSingleSine` |
| `hdd_double_sine` | `HddDoubleSine` |
| `cdd_double_sine` | `CddDoubleSine` |
| `cdd_single_sine_horizontal` | `CddSingleSineHorizontal` |
| `cdd_single_sine_vertical` | `CddSingleSineVertical` |
| `cdd_double_sine_horizontal` | `CddDoubleSineHorizontal` |
| `cdd_double_sine_vertical` | `CddDoubleSineVertical` |
| `hdd_hourly` | `HddHourly` |
| `cdd_hourly` | `CddHourly` |
| `degree_day_sum` | `DegreeDaySum` |
| `temperature_bins` | `TemperatureBins` |
| `degree_days_from_bins` | `DegreeDaysFromBins` |
| `bin_energy` | `BinEnergy` |

| Rust type or variant | Go name and representation |
|---|---|
| `Float` | `Float`: `float32` or `float64`, including named types |
| `DegreeDayKind` | `DegreeDayKind` |
| `DegreeDayKind::Heating` | `DegreeDayKindHeating` |
| `DegreeDayKind::Cooling` | `DegreeDayKindCooling` |
| `DailyMethod` | `DailyMethod` |
| `DailyMethod::Mean` | `DailyMethodMean` |
| `DailyMethod::MetOffice` | `DailyMethodMetOffice` |
| `DailyMethod::SingleSine` | `DailyMethodSingleSine` |
| `TwoNode<T>` | `TwoNode[T]`: `CAir`, `CMass`, `GAirOut`, `GAirMass`, `GMassOut` |
| `PowerLawFit<T>` | `PowerLawFit[T]`: `C`, `N`, `RSquared` |
| `Error` | Go's `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`: `Name`, `Reason`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError`: `Reason`; sentinel `ErrNoValue` |

`Version` matches the Rust crate version. Selector `String` methods return the fixture spelling, or `unknown` for an unknown value. Two-node states and outputs use `[air, mass]` order; time constants use `[long, short]` order. Regression outputs are `[intercept, slope, R²]`; variable-base fits add the selected base as the first entry. Daily series use `[][2]T` minimum/maximum pairs. Leakage openings use `[][3]T` height/coefficient/exponent triples.

The caller keeps one consistent set of units; the package checks no unit and makes no implicit unit conversion. Degree days follow the temperature scale (°C·day or °F·day). Hourly inputs represent hours; degree-day energy converts days to hours, so W/K and temperature-days produce Wh. Efficiency and fitted exponents are dimensionless. Infiltration uses the caller's coefficient units; volume/second and volume give air changes per hour. Decay and injection rates use the input time unit. Stack temperatures must be absolute (K for SI). SI density, gravity and height give pressure in Pa. RC capacities in J/K and conductances in W/K give time in seconds and heat inputs in W. Temperatures in an RC model share one scale.

## Errors

Inputs are checked in argument order; the first failing input is reported. `ErrInvalidInput` identifies invalid, nonfinite or out-of-domain inputs; `ErrNoValue` identifies valid inputs for which no finite result exists. Use `errors.Is(err, energybasic.ErrInvalidInput)` or `errors.Is(err, energybasic.ErrNoValue)` to classify an error, including wrapped errors. Use `errors.As` with a `*InvalidInputError` or `*NoValueError` target to inspect the fields. The Example section shows both classification and field access. The concrete error texts match Rust `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
```

`InvalidInputError.Name` retains the Rust argument spelling, such as `t_min`, not its Go camel-case spelling. The sentinels alone have text `invalid input` and `no value`. A successful call returns a nil error.

## Results and bits

Go functions take the arithmetic steps of the Rust code, but Go's `math` transcendental functions do not use the Rust `libm` algorithms. Go computes the `float32` transcendental operations in `float64` and converts the result back. A Go result can therefore differ from the Rust result in the last bits: Go and Rust results are not bit-identical. Go tests hold every result within the tolerance of its fixture row, using the same bounds as the Rust tests. These bounds measure numerical error, not agreement with measured building performance. Products that feed a sum are written `T(x*y) + z`; the explicit conversion forces rounding so an architecture cannot fuse the product and sum into an FMA. This preserves the required operation order in both precisions.

## Tests

Tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, including errors and row-specific tolerances. Additional generated tables in `tests/data/` cover `triangle`, `variable_base`, `hitchin`, `tracer_gas`, `wind_profile`, `neutral_level`, `rc1_series`, `rc2_series`, `sine_cutoff` and `bins`, each as `.tsv` and `_f32.tsv`. Property tests cover identities and edge cases. The document tests check the two marked example code blocks and their combined output below, and check every function name against `TestEveryRustFunctionHasAGoFunction`.

From `go/`, run `go test -race -run 'Example|Docs' -v ./...` for the focused checks.

Run `nice -n 10 tools/gate.sh` from the repository root for the full gate. Its Go steps use the local toolchain and disable module downloads (`GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off`). From `go/`, the checks are:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` uses `go/.golangci.yml`. Both formatter lists must be empty. Unavailable optional tools produce `SKIPPED:` lines; without a C compiler the gate runs tests without the race detector using `CGO_ENABLED=0`. The pure Go package itself requires no C compiler. Cross builds check these targets without cgo:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The `linux/s390x` target checks a big-endian build. Cross builds do not execute tests on those targets. The complete repository gate ends with `GATE GREEN`.

## Example

[go/example_test.go](../go/example_test.go) contains five executable examples. Numbers print with `fmt.Printf` and ten significant digits (`%.10g`). Each example's `// Output:` block is checked by `go test`. Arguments come from the first successful row for each function in `values.tsv`, except the triangle example, whose table is `tests/data/triangle.tsv`. The error example uses the first `hdd_mean` error row in `values.tsv` (`InvalidInput:t_min`). The following two bodies run inside functions in package `energybasic_test`. They use the package import shown above, plus standard-library imports `fmt`, `errors` and `math`.

```go
balance, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
if err != nil {
	panic(err)
}
fmt.Printf("balance_point %.10g\n", balance)
```

```go
_, err := energybasic.HddMean(math.NaN(), -2.0, 0.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, energybasic.ErrInvalidInput))
var invalid *energybasic.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
balance_point 20
invalid input: true
field=t_min reason=must be finite
invalid input t_min: must be finite
```

## cgo package

Import `github.com/ricemath/ricemath-energy-basic-rust/go/cgo` as `energybasiccgo` to obtain the Rust results through the C library. Build the static archive from the repository root before building the Go package:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

A C compiler and `CGO_ENABLED=1` are required. The package links `target/release/libricemath_energy_basic_capi.a` with `dl`, `pthread` and `m`; build and link for the host platform. Its 36 calculation functions use the pure Go names and argument order: the unsuffixed functions take `float64`, and functions with suffix `F32` take `float32`. Shared selectors, network and fit types, and typed errors come from `energybasic`. Each call owns its C error detail, and slice inputs are copied into C-compatible buffers. No error state is shared between calls. The package comment lists the 24 calculations available only in pure Go.

With `CGO_ENABLED=0`, only the package comment builds; calculation entry points are unavailable. The pure Go package supports the gate's five cross targets without a Rust archive.

Agreement tests replay every covered row of `values.tsv`, `values_f32.tsv`, and the sine cutoff tables. Both implementations must satisfy each oracle bound, and their difference must be at most twice that bound. The measured successful rows with equal bits were 1,961/2,019 for float64 and 1,980/2,010 for float32; each precision replayed 2,526 rows including errors. Eight concurrent callers test separate successful values and invalid input fields.

The four benchmarks use the first successful fixture row of each function. One run of `cd go && go test -run '^$' -bench . -benchtime 100ms ./cgo/` on CPU model **Intel(R) Xeon(R) CPU @ 2.80GHz** gave:

| Benchmark | ns/op |
|---|---:|
| HddSingleSineGo | PENDING_SINE_GO |
| HddSingleSineCgo | PENDING_SINE_CGO |
| BalancePointGo | PENDING_BALANCE_GO |
| BalancePointCgo | PENDING_BALANCE_CGO |

These timings describe those inputs and include the cgo transition and buffer copies. Choose pure Go for portability and a standard-library-only build. Choose the cgo package when the result bits must match Rust; cgo adds a C compiler, Rust archive and native link requirements.
