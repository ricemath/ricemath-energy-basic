# ricemath-energy-basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

Worked examples from daily work: [docs/pages/examples.md](docs/pages/examples.md).

The crate is unit-neutral: use one consistent set of units in each call.
- `no_std`: disable the default feature `std`.
- No allocation.
- No unsafe code in the default build (`#![forbid(unsafe_code)]`). The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only (`#![deny(unsafe_code)]` with that feature).
- Each function accepts `f32` and `f64`.
- The same result bits on every platform: all transcendental math uses `libm`.
- Every function returns a `Result`.
- Accuracy: see [Accuracy](#accuracy).

The [bibliography](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/bibliography.md) names the source of each function.

## Install

Run this command in your project:

```sh
cargo add ricemath-energy-basic
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-energy-basic = "0.1"
```

- Supported Rust version: 1.85 or newer.
- Supported platforms: every platform that Rust supports, with or without the standard library. The results have the same bits on every platform.
- For `no_std`, use `ricemath-energy-basic = { version = "0.1", default-features = false }`.
- Feature `simd` (off by default): `ricemath-energy-basic = { version = "0.1", features = ["simd"] }`. It turns on AVX2 (x86-64) and NEON (ARM64) kernels for the batch functions. It needs `unsafe` code inside the crate; without the feature, no `unsafe` code is compiled. Results have the same bits with and without it. The gain can be small: see `docs/benchmarks.md`.
- The package name is `ricemath-energy-basic`. The Rust import name is `ricemath_energy_basic`.
- The import line for one function is `use ricemath_energy_basic::hdd_mean;`.

### Use in another language

The same library is in other languages. The Languages line at the top of this page links to each page.

- Python: `pip install pyrmathenergybasic` (PyPI).
- JavaScript and TypeScript: `npm install @ricemath/energy-basic` (npm). See [docs/wasm.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/energy-basic@v0.1.2` (Go module proxy). Build it from a checkout of this repository for unreleased changes, as [docs/go.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/go.md) shows.
- Ada: use `alr with ricemath_energy_basic --use=<path of the copy>/ada` when your configured index has this version. If the registry does not have this version, build it from a copy of this repository: see the source steps in [docs/ada.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md). The native power-law package includes `Neutral_Level` and `Stack_Flows` for Float and Long_Float. See [docs/ada.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md).
- Perl: `cpanm Math::RiceMath::EnergyBasic` (CPAN). See [docs/perl.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) for the install steps and the C library.
- C, MATLAB and Octave, and Excel: they are in this repository and in no package registry. Build each from a checkout, as [docs/c-api.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md), [docs/matlab.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md), [docs/excel.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel-xll.md) show.

## Quick start

This example calculates heating degree days by the UK Met Office method.
Then it estimates the heating energy.
Temperatures are in °C. The heat loss coefficient is in W/K. The energy is in Wh.
The example body runs in a function that returns `Result<(), Error>`.

```rust
use ricemath_energy_basic::{Error, degree_day_energy, hdd_met_office};
let minimum = 5.0_f64;
let maximum = 20.0;
let base = 15.5;
let hdd = hdd_met_office(minimum, maximum, base)?;
let heat_loss_coefficient = 100.0; // W/K
let energy = degree_day_energy(heat_loss_coefficient, hdd, 1.0)?;
assert_eq!(hdd.to_bits(), 4.125_f64.to_bits());
assert!(energy > 0.0);
Ok::<(), Error>(())
```

This program shows an error. The lowest temperature is above the highest temperature, so the call fails.

```rust
use ricemath_energy_basic::hdd_met_office;
println!("{:?}", hdd_met_office(20.0_f64, 5.0, 15.5));
```

```text
Err(InvalidInput { name: "t_max", reason: "must be at least t_min" })
```

## Functions

Every function returns a `Result`. The index below lists each function. Choose a name to go to its section.
For degree days, temperatures and bases use the same scale; DD means °C·day (or °F·day).
For RC models, use K/W, J/K, W and s; temperatures may use °C or K consistently.
Flow coefficients must match the chosen pressure, temperature, area and flow units.

- [`hdd_mean`](#hdd_mean): returns Heating DD; inputs Minimum, maximum, base (°C). Positive mean deficit below base.
- [`cdd_mean`](#cdd_mean): returns Cooling DD; inputs Minimum, maximum, base (°C). Positive mean excess above base.
- [`hdd_met_office`](#hdd_met_office): returns Heating DD; inputs Minimum, maximum, base (°C). UK Met Office four-case method.
- [`cdd_met_office`](#cdd_met_office): returns Cooling DD; inputs Minimum, maximum, base (°C). UK Met Office four-case method.
- [`hdd_single_sine`](#hdd_single_sine): returns Heating DD; inputs Minimum, maximum, base (°C). Integrates the deficit below base over a sine.
- [`cdd_single_sine`](#cdd_single_sine): returns Cooling DD; inputs Minimum, maximum, base (°C). Baskerville–Emin single sine.
- [`hdd_double_sine`](#hdd_double_sine): returns Heating DD; inputs Minimum, maximum, next minimum, base (°C). Each minimum must be at most the maximum.
- [`cdd_double_sine`](#cdd_double_sine): returns Cooling DD; inputs Minimum, maximum, next minimum, base (°C). Allen double sine; averages two half-day contributions.
- [`hdd_hourly`](#hdd_hourly): returns Heating DD; inputs Hourly temperatures, base (°C). Sums positive hourly deficits and divides by 24.
- [`cdd_hourly`](#cdd_hourly): returns Cooling DD; inputs Hourly temperatures, base (°C). Sums positive hourly excesses and divides by 24.
- [`degree_day_sum`](#degree_day_sum): returns Heating or cooling DD; inputs Daily [minimum, maximum] pairs, base (°C), kind and method selectors. `DailyMethod`: Mean, MetOffice or SingleSine.
- [`hdd_monthly_erbs`](#hdd_monthly_erbs): returns Monthly heating DD; inputs Monthly mean, daily-mean standard deviation, base (°C), duration (days). Standard deviation and duration must be positive.
- [`cdd_monthly_erbs`](#cdd_monthly_erbs): returns Monthly cooling DD; inputs Monthly mean, daily-mean standard deviation, base (°C), duration (days). Erbs, Klein and Beckman monthly form.
- [`balance_point`](#balance_point): returns Balance temperature (°C); inputs Setpoint (°C), gains (W), heat loss coefficient (W/K). Setpoint minus gains / heat loss coefficient.
- [`degree_day_energy`](#degree_day_energy): returns Input energy (Wh); inputs Heat loss coefficient (W/K), DD, efficiency (dimensionless). Converts days to hours; divides by efficiency.
- [`ua_from_energy`](#ua_from_energy): returns Heat loss coefficient (W/K); inputs Input energy (Wh), DD, efficiency (dimensionless). Inverse of degree-day energy.
- [`balance_point_batch`](#balance_point_batch): returns One result per lane; inputs Slices of the inputs of `balance_point`, an output slice. Same bits or error as the scalar function.
- [`degree_day_energy_batch`](#degree_day_energy_batch): returns One result per lane; inputs Slices of the inputs of `degree_day_energy`, an output slice. Same bits or error as the scalar function.
- [`ua_from_energy_batch`](#ua_from_energy_batch): returns One result per lane; inputs Slices of the inputs of `ua_from_energy`, an output slice. Same bits or error as the scalar function.
- [`air_changes_per_hour_batch`](#air_changes_per_hour_batch): returns One result per lane; inputs Slices of the inputs of `air_changes_per_hour`, an output slice. Same bits or error as the scalar function.
- [`batch_kernel`](#batch_kernel): returns `"scalar"` without an available SIMD kernel, `"neon"` on AArch64 with the `simd` feature and an available SIMD kernel, or `"avx2"` on another supported architecture with the `simd` feature and an available SIMD kernel; inputs None.
- [`BatchError`](#BatchError): returns Length error; inputs None. A slice has the wrong length; nothing is written.
- [`stack_pressure`](#stack_pressure): returns Signed pressure difference (Pa); inputs Density (kg/m³), gravity (m/s²), height (m), absolute temperatures (K). Height is relative to the neutral pressure plane.
- [`wind_pressure`](#wind_pressure): returns Signed pressure difference (Pa); inputs Density (kg/m³), pressure coefficient (dimensionless), speed (m/s). Pressure coefficient may be negative.
- [`power_law_flow`](#power_law_flow): returns Signed flow (m³/s); inputs c (m³/s/Paⁿ), n (dimensionless), signed pressure difference (Pa). Flow has the sign of pressure difference.
- [`leakage_area`](#leakage_area): returns Leakage area (m²); inputs c (m³/s/Paⁿ), n, reference pressure (Pa), density (kg/m³), discharge coefficient. Orifice relation at the reference pressure.
- [`superpose_flows`](#superpose_flows): returns Combined flow (m³/s); inputs Nonnegative stack/wind flows (m³/s), n and interaction factor (dimensionless). Walker–Wilson form; caller supplies interaction factor.
- [`sherman_grimsrud_flow`](#sherman_grimsrud_flow): returns Infiltration flow (coefficient-defined, e.g. L/s); inputs Effective leakage area (e.g. cm²), ΔT (K), wind (m/s), stack/wind coefficients. Basic LBL model; coefficients set the unit conversion.
- [`enhanced_flow`](#enhanced_flow): returns Infiltration flow (coefficient-defined, e.g. m³/s); inputs Flow coefficient, exponent, ΔT (K), wind (m/s), stack/wind coefficients, shelter factor. Caller supplies coefficients with compatible units.
- [`air_changes_per_hour`](#air_changes_per_hour): returns Air changes (h⁻¹); inputs Flow (m³/s), volume (m³). Flow and volume must use the same volume unit.
- [`power_law_fit`](#power_law_fit): returns `PowerLawFit`: c (m³/s/Paⁿ), n and R² (dimensionless); inputs Pressure differences (Pa), measured flows (m³/s). Two-pass least squares in logarithms; R² is in log space.
- [`rc1_time_constant`](#rc1_time_constant): returns Time constant (s); inputs Resistance (K/W), capacity (J/K). Product of resistance and capacity.
- [`rc1_steady`](#rc1_steady): returns Steady temperature (°C); inputs Resistance (K/W), outside temperature (°C), heat input (W). One-node equilibrium.
- [`rc1_step`](#rc1_step): returns Temperature after step (°C); inputs Resistance (K/W), capacity (J/K), step (s), initial/outside temperatures (°C), heat input (W). Exact linear ODE step with constant inputs.
- [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint): returns Required heat input (W); inputs Resistance (K/W), capacity (J/K), step (s), initial/outside/target temperatures (°C). Constant input that reaches the target; negative means cooling.
- [`two_node_steady`](#two_node_steady): returns [Air, mass] temperatures (°C); inputs `TwoNode` capacities (J/K), conductances (W/K), outside temperature (°C), node heat inputs (W). Use zero mass-to-outside conductance for 2R2C.
- [`two_node_time_constants`](#two_node_time_constants): returns [Long, short] time constants (s); inputs `TwoNode` capacities (J/K), conductances (W/K). Covers 2R2C and 3R2C networks.
- [`two_node_step`](#two_node_step): returns [Air, mass] temperatures after step (°C); inputs `TwoNode`, step (s), initial/outside temperatures (°C), node heat inputs (W). Exact matrix exponential step with constant inputs.

To choose a function for a task, use the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/index.md).

- [Calculate daily heating and cooling degree days](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/daily-heating-and-cooling-degree-days.md): mean, UK Met Office, single sine and double sine.
- [Sum degree days from hourly or daily temperatures](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/degree-days-from-hourly-and-daily-temperatures.md).
- [Estimate monthly degree days with Erbs](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/monthly-degree-days-erbs.md).
- [Calculate balance temperature and degree-day energy](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/balance-temperature-and-degree-day-energy.md).
- [Calculate infiltration and air changes per hour](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/infiltration-and-air-changes-per-hour.md): Sherman–Grimsrud (LBL) and enhanced models.
- [Calculate air leakage from stack and wind pressure](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/air-leakage-from-stack-and-wind-pressure.md): power law, leakage area and flow superposition.
- [Fit a blower-door power law](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/blower-door-power-law-fit.md): log-log least squares. ASTM E779 and ISO 9972 are cited for the test context.
- [Step a building RC thermal model](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/building-rc-thermal-model.md): 1R1C and two-node 2R2C / 3R2C networks.

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_mean<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_mean;
println!("{:?}", hdd_mean(5.0_f64, 20.0, 15.5));
```

```text
Ok(3.0)
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_mean<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_mean;
println!("{:?}", cdd_mean(15.0_f64, 30.0, 22.0));
```

```text
Ok(0.5)
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_met_office<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_met_office;
println!("{:?}", hdd_met_office(5.0_f64, 20.0, 15.5));
```

```text
Ok(4.125)
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_met_office<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_met_office;
println!("{:?}", cdd_met_office(15.0_f64, 30.0, 22.0));
```

```text
Ok(2.25)
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_single_sine<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_single_sine;
println!("{:?}", hdd_single_sine(5.0_f64, 20.0, 15.5));
```

```text
Ok(4.0809883631383626)
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_single_sine<T: Float>(
    t_min: T,
    t_max: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `t_max` is below `t_min`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_single_sine;
println!("{:?}", cdd_single_sine(15.0_f64, 30.0, 22.0));
```

```text
Ok(2.642631278649046)
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_double_sine<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Finite.
  - `t_min_next` (`T`; unit: temperature unit, for example °C): Lowest temperature of the next day. Limits: Finite.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_double_sine;
println!("{:?}", hdd_double_sine(5.0_f64, 20.0, 7.0, 15.5));
```

```text
Ok(3.6243698830430504)
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_double_sine<T: Float>(
    t_min: T,
    t_max: T,
    t_min_next: T,
    base: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_min` (`T`; unit: temperature unit, for example °C): Lowest temperature of the day. Limits: Finite.
  - `t_max` (`T`; unit: temperature unit, for example °C): Highest temperature of the day. Limits: Finite.
  - `t_min_next` (`T`; unit: temperature unit, for example °C): Lowest temperature of the next day. Limits: Finite.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_double_sine;
println!("{:?}", cdd_double_sine(15.0_f64, 30.0, 17.0, 22.0));
```

```text
Ok(2.7584930639021312)
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error>
```

- **Inputs:**

  - `temps` (`&[T]`; unit: temperature unit, for example °C): Hourly temperatures. Limits: At least one, all finite.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. The list is empty, or a temperature or the base is not finite. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the sum is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_hourly;
let temps = [8.0_f64, 7.0, 6.5, 6.0, 6.5, 8.0, 10.0, 12.0];
println!("{:?}", hdd_hourly(&temps, 15.5));
```

```text
Ok(2.5)
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_hourly<T: Float>(temps: &[T], base: T) -> Result<T, Error>
```

- **Inputs:**

  - `temps` (`&[T]`; unit: temperature unit, for example °C): Hourly temperatures. Limits: At least one, all finite.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.

- **Result:** `T`. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. The list is empty, or a temperature or the base is not finite. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the sum is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_hourly;
let temps = [20.0_f64, 22.5, 25.0, 27.0, 26.0, 23.0];
println!("{:?}", cdd_hourly(&temps, 22.0));
```

```text
Ok(0.5625)
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn degree_day_sum<T: Float>(
    days: &[[T; 2]],
    base: T,
    kind: DegreeDayKind,
    method: DailyMethod,
) -> Result<T, Error>
```

- **Inputs:**

  - `days` (`&[[T; 2]]`; unit: temperature unit, for example °C): A list of pairs `[t_min, t_max]`. Limits: At least one pair, `t_max` not below `t_min`.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.
  - `kind` (`DegreeDayKind`; unit: none): Heating or cooling. Limits: `Heating` or `Cooling`.
  - `method` (`DailyMethod`; unit: none): The daily method. Limits: `Mean`, `MetOffice` or `SingleSine`.

`DegreeDayKind` and `DailyMethod` are enums. They are non-exhaustive: a later release can add a value.

- `DegreeDayKind::Heating` counts degrees below `base`. `DegreeDayKind::Cooling` counts degrees above `base`.
- `DailyMethod::Mean`, `DailyMethod::MetOffice` and `DailyMethod::SingleSine` choose the daily function: `hdd_mean` or `cdd_mean`, `hdd_met_office` or `cdd_met_office`, `hdd_single_sine` or `cdd_single_sine`.

- **Result:** `T`. The sum of the degree days of all days, in the unit of the inputs.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::{DailyMethod, DegreeDayKind, degree_day_sum};
let days = [[5.0_f64, 12.0], [3.0, 10.0], [6.0, 14.0]];
println!(
    "{:?}",
    degree_day_sum(
        &days,
        15.5,
        DegreeDayKind::Heating,
        DailyMethod::MetOffice,
    ),
);
```

```text
Ok(21.5)
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn hdd_monthly_erbs<T: Float>(
    t_mean: T,
    sigma: T,
    base: T,
    days: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_mean` (`T`; unit: temperature unit, for example °C): Mean temperature of the month. Limits: Finite.
  - `sigma` (`T`; unit: temperature unit, for example °C): Standard deviation of the daily mean temperatures. Limits: Greater than 0.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.
  - `days` (`T`; unit: days): Number of days in the month. Limits: Greater than 0.

- **Result:** `T`. Degree days for the whole month, in the unit of the temperatures.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::hdd_monthly_erbs;
println!("{:?}", hdd_monthly_erbs(4.0_f64, 3.0, 15.5, 31.0));
```

```text
Ok(370.54789887309977)
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn cdd_monthly_erbs<T: Float>(
    t_mean: T,
    sigma: T,
    base: T,
    days: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_mean` (`T`; unit: temperature unit, for example °C): Mean temperature of the month. Limits: Finite.
  - `sigma` (`T`; unit: temperature unit, for example °C): Standard deviation of the daily mean temperatures. Limits: Greater than 0.
  - `base` (`T`; unit: temperature unit, for example °C): Base temperature. Limits: Finite.
  - `days` (`T`; unit: days): Number of days in the month. Limits: Greater than 0.

- **Result:** `T`. Degree days for the whole month, in the unit of the temperatures.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::cdd_monthly_erbs;
println!("{:?}", cdd_monthly_erbs(24.0_f64, 2.5, 22.0, 31.0));
```

```text
Ok(122.81719505791885)
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn balance_point<T: Float>(
    t_set: T,
    gains: T,
    ua: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `t_set` (`T`; unit: temperature unit, for example °C): Wanted indoor temperature. Limits: Finite.
  - `gains` (`T`; unit: W): Mean free heat from people. Limits: Lights and sun, finite, for example in W.
  - `ua` (`T`; unit: W/K): Heat loss coefficient. Limits: Greater than 0, for example in W/K.

- **Result:** `T`. The balance point, in the temperature unit of `t_set`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::balance_point;
println!("{:?}", balance_point(20.0_f64, 1500.0, 250.0));
```

```text
Ok(14.0)
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn degree_day_energy<T: Float>(
    ua: T,
    degree_days: T,
    efficiency: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `ua` (`T`; unit: W/K): Heat loss coefficient. Limits: At least 0, for example in W/K.
  - `degree_days` (`T`; unit: temperature unit times days): Degree days of the period. Limits: At least 0.
  - `efficiency` (`T`; unit: none): A plain number greater than 0. Limits: For example 0.9; it can be above 1.

- **Result:** `T`. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::degree_day_energy;
println!("{:?}", degree_day_energy(250.0_f64, 2400.0, 0.9));
```

```text
Ok(16000000.0)
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn ua_from_energy<T: Float>(
    energy: T,
    degree_days: T,
    efficiency: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `energy` (`T`; unit: Wh): Energy used. Limits: At least 0, for example in Wh.
  - `degree_days` (`T`; unit: temperature unit times days): Degree days of the same period. Limits: Greater than 0.
  - `efficiency` (`T`; unit: none): A plain number greater than 0; it can be above 1. Limits: Finite.

- **Result:** `T`. The heat loss coefficient. Wh and kelvin days give W/K.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::ua_from_energy;
println!("{:?}", ua_from_energy(16_000_000.0_f64, 2400.0, 0.9));
```

```text
Ok(250.0)
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn stack_pressure<T: Float>(
    rho_out: T,
    g: T,
    height: T,
    t_in: T,
    t_out: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `rho_out` (`T`; unit: kg/m³): Outside air density. Limits: Greater than 0, for example in kg/m^3.
  - `g` (`T`; unit: m/s²): Gravity. Limits: Greater than 0, for example 9.81 m/s^2.
  - `height` (`T`; unit: m): Height above the neutral level. Limits: Finite, can be negative, for example in m.
  - `t_in` (`T`; unit: K): Inside and outside absolute temperatures. Limits: Greater than 0, for example in kelvin.
  - `t_out` (`T`; unit: K): Inside and outside absolute temperatures. Limits: Greater than 0, for example in kelvin.

- **Result:** `T`. A pressure difference, in pascals when you use the units above.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::stack_pressure;
println!("{:?}", stack_pressure(1.29_f64, 9.81, 5.0, 293.15, 273.15));
```

```text
Ok(4.316868497356302)
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn wind_pressure<T: Float>(
    rho: T,
    cp: T,
    speed: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `rho` (`T`; unit: kg/m³): Air density. Limits: Greater than 0, for example in kg/m^3.
  - `cp` (`T`; unit: none): Wind pressure coefficient. Limits: A plain number that you choose; it can be negative.
  - `speed` (`T`; unit: m/s): Wind speed. Limits: At least 0, for example in m/s.

- **Result:** `T`. A pressure difference, in pascals when you use the units above.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `rho` is not greater than 0, or `speed` is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::wind_pressure;
println!("{:?}", wind_pressure(1.2_f64, 0.6, 5.0));
```

```text
Ok(9.0)
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn power_law_flow<T: Float>(c: T, n: T, dp: T) -> Result<T, Error>
```

- **Inputs:**

  - `c` (`T`; unit: m³/s per Paⁿ): Flow coefficient. Limits: At least 0.
  - `n` (`T`; unit: none): Exponent. Limits: Greater than 0 and at most 1.
  - `dp` (`T`; unit: Pa): Pressure difference. Limits: Finite, can be negative, for example in Pa.

- **Result:** `T`. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the flow is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::power_law_flow;
println!("{:?}", power_law_flow(0.05_f64, 0.65, 4.0));
```

```text
Ok(0.12311444133449163)
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn leakage_area<T: Float>(
    c: T,
    n: T,
    dp_ref: T,
    rho: T,
    cd: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `c` (`T`; unit: m³/s per Paⁿ): Flow coefficient. Limits: At least 0.
  - `n` (`T`; unit: none): Exponent. Limits: Greater than 0 and at most 1.
  - `dp_ref` (`T`; unit: Pa): Reference pressure difference. Limits: Greater than 0, for example 4 Pa.
  - `rho` (`T`; unit: kg/m³): Air density. Limits: Greater than 0.
  - `cd` (`T`; unit: none): Discharge coefficient. Limits: Greater than 0; use 1 for an effective leakage area.

- **Result:** `T`. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the area is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::leakage_area;
println!("{:?}", leakage_area(0.05_f64, 0.65, 4.0, 1.2, 1.0));
```

```text
Ok(0.047682018096611614)
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn superpose_flows<T: Float>(
    q_stack: T,
    q_wind: T,
    n: T,
    b: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `q_stack` (`T`; unit: m³/s): Flow from the stack effect. Limits: At least 0.
  - `q_wind` (`T`; unit: m³/s): Flow from the wind. Limits: At least 0, same unit.
  - `n` (`T`; unit: none): Flow exponent. Limits: Greater than 0 and at most 1.
  - `b` (`T`; unit: none): Interaction factor. Limits: Finite, your own choice.

- **Result:** `T`. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the sum inside the power is negative or the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::superpose_flows;
println!("{:?}", superpose_flows(0.03_f64, 0.04, 0.65, 0.0));
```

```text
Ok(0.055222552445532695)
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn sherman_grimsrud_flow<T: Float>(
    ela: T,
    dt: T,
    wind: T,
    c_stack: T,
    c_wind: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `ela` (`T`; unit: area unit, for example cm²): Effective leakage area. Limits: At least 0.
  - `dt` (`T`; unit: K): Indoor minus outdoor temperature. Limits: Can be negative.
  - `wind` (`T`; unit: m/s): Wind speed. Limits: At least 0.
  - `c_stack` (`T`; unit: set by your coefficients): Your coefficients for the stack and the wind effect. Limits: At least 0.
  - `c_wind` (`T`; unit: set by your coefficients): Your coefficients for the stack and the wind effect. Limits: At least 0.

- **Result:** `T`. An air flow, in the flow unit of your coefficients.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::sherman_grimsrud_flow;
println!(
    "{:?}",
    sherman_grimsrud_flow(500.0_f64, 20.0, 5.0, 0.000145, 0.000104),
);
```

```text
Ok(37.080992435478315)
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn enhanced_flow<T: Float>(
    c: T,
    n: T,
    dt: T,
    wind: T,
    c_stack: T,
    c_wind: T,
    shelter: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `c` (`T`; unit: flow unit per Paⁿ): Flow coefficient. Limits: At least 0.
  - `n` (`T`; unit: none): Exponent. Limits: Greater than 0 and at most 1.
  - `dt` (`T`; unit: K): Indoor minus outdoor temperature. Limits: Can be negative.
  - `wind` (`T`; unit: m/s): Wind speed. Limits: At least 0.
  - `c_stack` (`T`; unit: set by your coefficients): Your coefficients. Limits: At least 0.
  - `c_wind` (`T`; unit: set by your coefficients): Your coefficients. Limits: At least 0.
  - `shelter` (`T`; unit: none): How much nearby objects slow the wind. Limits: At least 0.

- **Result:** `T`. An air flow, in the flow unit of `c`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::enhanced_flow;
println!(
    "{:?}",
    enhanced_flow(0.05_f64, 0.65, 20.0, 5.0, 0.0001, 0.0001, 0.8),
);
```

```text
Ok(4.633774606207578e-5)
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn air_changes_per_hour<T: Float>(
    flow: T,
    volume: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `flow` (`T`; unit: m³/s): Air flow per second. Limits: At least 0, for example in m^3/s.
  - `volume` (`T`; unit: m³): Volume of the building. Limits: Greater than 0, same volume unit, for example in m^3.

- **Result:** `T`. Air changes per hour.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::air_changes_per_hour;
println!("{:?}", air_changes_per_hour(0.05_f64, 300.0));
```

```text
Ok(0.6)
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn power_law_fit<T: Float>(
    dp: &[T],
    q: &[T],
) -> Result<PowerLawFit<T>, Error>
```

- **Inputs:**

  - `dp` (`&[T]`; unit: Pa): Measured pressure differences. Limits: At least 2, all finite and greater than 0, not all equal.
  - `q` (`&[T]`; unit: m³/s): Measured flows in the same order. Limits: Same length, all finite and greater than 0.

`PowerLawFit<T>` is a struct with three public fields:

- `c`: the flow at a pressure difference of 1 (flow unit per Paⁿ).
- `n`: the exponent (no unit). It is a fit result, so it can be outside the range 0 to 1.
- `r_squared`: how well the line fits, from 0 to 1 (no unit). It is measured in the logarithms.

- **Result:** `PowerLawFit<T>`. A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when a result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::power_law_fit;
let dp = [10.0_f64, 20.0, 30.0, 40.0, 50.0];
let q = [0.045, 0.07, 0.092, 0.11, 0.128];
println!("{:?}", power_law_fit(&dp, &q));
```

```text
Ok(PowerLawFit { c: 0.010066359333593514, n: 0.6492754925433093, r_squared: 0.9998823098839831 })
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn rc1_time_constant<T: Float>(r: T, c: T) -> Result<T, Error>
```

- **Inputs:**

  - `r` (`T`; unit: K/W): Thermal resistance. Limits: Greater than 0, for example in K/W.
  - `c` (`T`; unit: J/K): Heat capacity. Limits: Greater than 0, for example in J/K.

- **Result:** `T`. A time, in seconds when you use the units above.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `r` or `c` is not finite or not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the product is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::rc1_time_constant;
println!("{:?}", rc1_time_constant(0.005_f64, 2.0e7));
```

```text
Ok(100000.0)
```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn rc1_steady<T: Float>(r: T, t_out: T, q: T) -> Result<T, Error>
```

- **Inputs:**

  - `r` (`T`; unit: K/W): Thermal resistance. Limits: Greater than 0, for example in K/W.
  - `t_out` (`T`; unit: temperature unit, for example °C): Outside temperature. Limits: Finite.
  - `q` (`T`; unit: W): Heat input. Limits: Finite, for example in W; negative means cooling.

- **Result:** `T`. A temperature, in the unit of `t_out`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is too large to hold. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::rc1_steady;
println!("{:?}", rc1_steady(0.005_f64, 0.0, 2000.0));
```

```text
Ok(10.0)
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn rc1_step<T: Float>(
    r: T,
    c: T,
    dt: T,
    t0: T,
    t_out: T,
    q: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `r` (`T`; unit: K/W): Thermal resistance. Limits: Greater than 0, for example in K/W.
  - `c` (`T`; unit: J/K): Heat capacity. Limits: Greater than 0, for example in J/K.
  - `dt` (`T`; unit: s): Length of the step. Limits: At least 0, for example in s.
  - `t0` (`T`; unit: temperature unit, for example °C): Start temperature. Limits: Finite.
  - `t_out` (`T`; unit: temperature unit, for example °C): Outside temperature. Limits: Finite.
  - `q` (`T`; unit: W): Heat input. Limits: For example in W.

- **Result:** `T`. The temperature at the end of the step, in the unit of `t0`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::rc1_step;
println!("{:?}", rc1_step(0.005_f64, 2.0e7, 3600.0, 5.0, 0.0, 2000.0));
```

```text
Ok(5.176798532584385)
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn rc1_heat_for_setpoint<T: Float>(
    r: T,
    c: T,
    dt: T,
    t0: T,
    t_out: T,
    t_set: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `r` (`T`; unit: K/W): Thermal resistance. Limits: Greater than 0, for example in K/W.
  - `c` (`T`; unit: J/K): Heat capacity. Limits: Greater than 0, for example in J/K.
  - `dt` (`T`; unit: s): Length of the step. Limits: Greater than 0, for example in s.
  - `t0` (`T`; unit: temperature unit, for example °C): Start temperature. Limits: Finite.
  - `t_out` (`T`; unit: temperature unit, for example °C): Outside temperature. Limits: Finite.
  - `t_set` (`T`; unit: temperature unit, for example °C): Wanted temperature at the end. Limits: Finite.

- **Result:** `T`. A constant heat input, for example in W. A negative value means cooling.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, or `r`, `c` or `dt` is not greater than 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when the heat is too large to hold, for example when `dt` is very small. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::rc1_heat_for_setpoint;
println!(
    "{:?}",
    rc1_heat_for_setpoint(0.005_f64, 2.0e7, 3600.0, 10.0, 0.0, 20.0),
);
```

```text
Ok(58561.55542595956)
```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn two_node_steady<T: Float>(
    net: &TwoNode<T>,
    t_out: T,
    q_air: T,
    q_mass: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

  - `net` (`&TwoNode<T>`; unit: see TwoNode): The model, a `TwoNode` value. Limits: See TwoNode.
  - `t_out` (`T`; unit: temperature unit, for example °C): Outside temperature. Limits: Finite.
  - `q_air` (`T`; unit: W): Heat input to the air. Limits: For example in W.
  - `q_mass` (`T`; unit: W): Heat input to the mass. Limits: For example in W.

`TwoNode<T>` is a struct with five public fields. Each field has the type `T`:

- `c_air`: heat capacity of the air node (J/K). It must be greater than 0.
- `c_mass`: heat capacity of the mass node (J/K). It must be greater than 0.
- `g_air_out`: conductance from the air to the outside (W/K). It must be at least 0.
- `g_air_mass`: conductance between the air and the mass (W/K). It must be at least 0.
- `g_mass_out`: conductance from the mass to the outside (W/K). It must be at least 0. Use 0 for a 2R2C network; a value above 0 gives a 3R2C network.

Each node must have a path to the outside.

- **Result:** `[T; 2]`. A pair `[air, mass]` of temperatures, in the unit of `t_out`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::{TwoNode, two_node_steady};
let net = TwoNode {
    c_air: 5.0e5_f64,
    c_mass: 2.0e7,
    g_air_out: 100.0,
    g_air_mass: 300.0,
    g_mass_out: 20.0,
};
println!("{:?}", two_node_steady(&net, 0.0, 1000.0, 500.0));
```

```text
Ok([12.368421052631579, 13.157894736842104])
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn two_node_time_constants<T: Float>(
    net: &TwoNode<T>,
) -> Result<[T; 2], Error>
```

- **Inputs:**

  - `net` (`&TwoNode<T>`; unit: see TwoNode): The model, a `TwoNode` value. Limits: See TwoNode.

- **Result:** `[T; 2]`. A pair `[long, short]` of times, in seconds when you use J/K and W/K.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. A field is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::{TwoNode, two_node_time_constants};
let net = TwoNode {
    c_air: 5.0e5_f64,
    c_mass: 2.0e7,
    g_air_out: 100.0,
    g_air_mass: 300.0,
    g_mass_out: 20.0,
};
println!("{:?}", two_node_time_constants(&net));
```

```text
Ok([213504.2771268082, 1232.5649784549407])
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** this works for `T` = `f32` and `T` = `f64`.

```rust
pub fn two_node_step<T: Float>(
    net: &TwoNode<T>,
    dt: T,
    state: [T; 2],
    t_out: T,
    q_air: T,
    q_mass: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

  - `net` (`&TwoNode<T>`; unit: see TwoNode): The model, a `TwoNode` value. Limits: See TwoNode.
  - `dt` (`T`; unit: s): Length of the step. Limits: At least 0, for example in s.
  - `state` (`[T; 2]`; unit: temperature unit, for example °C): The start temperatures `[air, mass]`. Limits: Finite.
  - `t_out` (`T`; unit: temperature unit, for example °C): Outside temperature. Limits: Finite.
  - `q_air` (`T`; unit: W): Heat inputs. Limits: For example in W.
  - `q_mass` (`T`; unit: W): Heat inputs. Limits: For example in W.

- **Result:** `[T; 2]`. A pair `[air, mass]` of temperatures at the end of the step.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is out of range. An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. Correct the input that the error names.
- `Error::NoValue { reason }`: the inputs are valid but the result cannot be held or is not finite. It also fails when a node has no path to the outside, or a result is not finite. Use smaller or more moderate values.

- **Example:**

```rust
use ricemath_energy_basic::{TwoNode, two_node_step};
let net = TwoNode {
    c_air: 5.0e5_f64,
    c_mass: 2.0e7,
    g_air_out: 100.0,
    g_air_mass: 300.0,
    g_mass_out: 20.0,
};
println!(
    "{:?}",
    two_node_step(&net, 3600.0, [10.0, 10.0], 0.0, 1000.0, 500.0),
);
```

```text
Ok([10.026819074382745, 10.05304146878263])
```

- **Method:** It uses the exact solution of the two linked equations over the step.

## Errors

All functions return the non-exhaustive [`Error`](https://github.com/ricemath/ricemath-energy-basic/blob/main/src/error.rs) type on failure:

- `InvalidInput { name, reason }`: a nonfinite input, an out-of-domain value or an invalid slice. The error names the first failing input in argument order.
- `NoValue { reason }`: valid inputs give no finite result, including overflow, a fit with no pressure spread, a disconnected two-node network or a negative superposition sum.

Daily minima must not exceed their maxima. Hourly and daily series must be nonempty.
The fit needs matching slices with at least two positive pressure/flow pairs.
Monthly standard deviation and duration, RC resistances and capacities, and building volume must be positive.
Conductances, wind speed, leakage area and flow magnitudes must be nonnegative.
Flow-law exponents must satisfy `0 < n <= 1`; the fitted exponent is a regression output.
Energy efficiency must be positive; degree days must be positive for `ua_from_energy`.
RC step duration may be zero except when solving for setpoint heat, which needs a positive duration.
See each module's [input rules](https://github.com/ricemath/ricemath-energy-basic/blob/main/src/lib.rs) for the complete argument domains.
Handbook coefficients, shelter factors and discharge coefficients are caller inputs; no standard tables are included.

## Number types

Each plain function `name` takes `f64`; `name_f32` takes `f32` and rounds once. The `name_u`
form takes measured numbers, and `name_ratio` takes integers and exact ratios. For example,
`balance_point(21.0, 600.0, 200.0)` returns `18.0`, and
`balance_point_f32(21.0_f32, 600.0_f32, 200.0_f32)` returns `18.0_f32`.
`sherman_grimsrud_flow_u` with exact measured inputs `100, 16, 3, 1, 1` has nominal output
`500.0` and standard deviation `0.0`. `balance_point_ratio(21_i64, 600_i64, 200_i64)` returns
the exact ratio `18/1`; a ratio result is exact when its function has exact arithmetic and the
calculation fits the fraction representation. An integer that `f64` cannot hold exactly, such as
`9_007_199_254_740_993_i64`, is an error. The complete list is in `docs/number-forms.tsv`.

For stack pressure, temperatures must be absolute (e.g. K). Disable default features with
`ricemath-energy-basic = { version = "0.1.2", default-features = false }` for `no_std`. The
library allocates nothing and uses `libm` for transcendental math.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json) covers 40 functions, each in `f64` and in `f32`.
Each type has 2,286 test rows. 439 of the `f64` rows and 444 of the `f32` rows check that an error is given.

- The tests compare each result with a calculation at 70 digits (and at 100 digits for some functions).
- The tests compare 1,384 `f64` rows and 1,381 `f32` rows with values from scipy and numpy in float64. Some functions have no such comparison.
- Other tests check properties, for example that a result has the right sign.
- The largest error is 3.389 for `f64` and 2.139 for `f32`. The unit is the machine epsilon times the scale of the test row. The allowed limit is 16.

These numbers come from the test rows. They are not a promise for every input.
The tests check the algebra and the code. They do not show agreement with published tables or with measured buildings.

## Sources

The methods come from the mathematics and from public descriptions.
The authors did not read the source texts of the methods. They wrote several forms from memory of public descriptions.

- Degree days of one day and of hourly series: the UK Met Office method; the Baskerville and Emin single sine; the Allen double sine.
- Monthly degree days: the method of Erbs, Klein and Beckman.
- Infiltration: the model of Sherman and Grimsrud; the superposition of stack and wind flow of Walker and Wilson; the orifice and power-law relations.
- Blower-door fit: least squares in the logarithms. The test context is ASTM E779 and ISO 9972. The library does not claim to meet these standards.
- Thermal models: the exact solution of a linear first-order equation, and the matrix exponential of a 2 by 2 matrix.

The library holds no table from a handbook or a standard. You give each coefficient yourself.
[PROVENANCE.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/PROVENANCE.md) has the citation table, with the value of "Read" for each source, and the sources that were used to check the results.

## Release notes

Newest first. The dates are the days of the release. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `balance_point_batch`, `degree_day_energy_batch`, `ua_from_energy_batch` and `air_changes_per_hour_batch`: one call for many inputs. Each result has the same bits as the function for one input, or its error. `batch_kernel` gives the name of the code that they use. `BatchError` tells you that a slice has the wrong length; then nothing is written.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- Better text for users in the crate page and in the documentation of each function.

### Rust 0.1.0 (2026-12-07)

The first release.

- Degree days of one day: mean method, Met Office method, single sine and double sine.
- Degree days of many days and of hourly temperatures. Monthly degree days by the method of Erbs.
- Balance point, degree-day energy and the heat loss coefficient from metered energy.
- Air infiltration: Sherman-Grimsrud flow, enhanced flow and air changes per hour.
- Power law: stack pressure, wind pressure, flow, leakage area, superposition of flows and the blower-door fit.
- Thermal models: one node (1R1C) and two nodes (2R2C and 3R2C).
- All 32 functions work for `f32` and `f64`. Every function checks its inputs.
- The library has no dependency except `libm`. It can run without the standard library.
- You give each coefficient yourself. The library holds no table from a handbook or a standard.

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel

## Uncertainty

Plain calls do not change. Read this part only if your inputs have a measured error.

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are shared by the ricemath libraries: they come from `ricemath-core` (module `measured`) and this library exports them again at the same paths. A `Measured` value of another ricemath library goes into a `_u` function with no conversion.
Give each input as a pair (value, `std_dev`), in the same order:

```rust
let plain = hdd_mean(5.0, 15.0, 18.0)?;
let t_min = Measured::new(5.0, 0.5)?;
let t_max = Measured::new(15.0, 0.5)?;
let base = Measured::new(18.0, 0.5)?;
let measured = hdd_mean_u(t_min, t_max, base)?;
println!("{plain} and {measured}"); // 8 and 8 +/- 0.61237
```

The value is the same as the plain result. See the
[guide](docs/guide/numbers-with-an-uncertainty.md) and the
[uncertain input examples](docs/pages/functions.md#uncertain-inputs).

- [`balance_point_u`](#balance_point_u): returns the value and standard deviation.
- [`balance_point_propagate`](#balance_point_propagate): returns the value and standard deviation with its complete gradient.
- [`degree_day_energy_u`](#degree_day_energy_u): returns the value and standard deviation.
- [`degree_day_energy_propagate`](#degree_day_energy_propagate): returns the value and standard deviation with its complete gradient.
- [`ua_from_energy_u`](#ua_from_energy_u): returns the value and standard deviation.
- [`ua_from_energy_propagate`](#ua_from_energy_propagate): returns the value and standard deviation with its complete gradient.
- [`hdd_single_triangle_u`](#hdd_single_triangle_u): returns the value and standard deviation.
- [`hdd_single_triangle_propagate`](#hdd_single_triangle_propagate): returns the value and standard deviation with its complete gradient.
- [`cdd_single_triangle_u`](#cdd_single_triangle_u): returns the value and standard deviation.
- [`cdd_single_triangle_propagate`](#cdd_single_triangle_propagate): returns the value and standard deviation with its complete gradient.
- [`hdd_double_triangle_u`](#hdd_double_triangle_u): returns the value and standard deviation.
- [`hdd_double_triangle_propagate`](#hdd_double_triangle_propagate): returns the value and standard deviation with its complete gradient.
- [`cdd_double_triangle_u`](#cdd_double_triangle_u): returns the value and standard deviation.
- [`cdd_double_triangle_propagate`](#cdd_double_triangle_propagate): returns the value and standard deviation with its complete gradient.
- [`hdd_mean_u`](#hdd_mean_u): returns the value and standard deviation.
- [`hdd_mean_propagate`](#hdd_mean_propagate): returns the value and standard deviation with its complete gradient.
- [`cdd_mean_u`](#cdd_mean_u): returns the value and standard deviation.
- [`cdd_mean_propagate`](#cdd_mean_propagate): returns the value and standard deviation with its complete gradient.
- [`hdd_met_office_u`](#hdd_met_office_u): returns the value and standard deviation.
- [`hdd_met_office_propagate`](#hdd_met_office_propagate): returns the value and standard deviation with its complete gradient.
- [`cdd_met_office_u`](#cdd_met_office_u): returns the value and standard deviation.
- [`cdd_met_office_propagate`](#cdd_met_office_propagate): returns the value and standard deviation with its complete gradient.
- [`sherman_grimsrud_flow_u`](#sherman_grimsrud_flow_u): returns the value and standard deviation.
- [`sherman_grimsrud_flow_propagate`](#sherman_grimsrud_flow_propagate): returns the value and standard deviation with its complete gradient.
- [`enhanced_flow_u`](#enhanced_flow_u): returns the value and standard deviation.
- [`enhanced_flow_propagate`](#enhanced_flow_propagate): returns the value and standard deviation with its complete gradient.
- [`air_changes_per_hour_u`](#air_changes_per_hour_u): returns the value and standard deviation.
- [`air_changes_per_hour_propagate`](#air_changes_per_hour_propagate): returns the value and standard deviation with its complete gradient.
- [`ach_from_decay_u`](#ach_from_decay_u): returns the value and standard deviation.
- [`ach_from_decay_propagate`](#ach_from_decay_propagate): returns the value and standard deviation with its complete gradient.
- [`ach_from_constant_injection_u`](#ach_from_constant_injection_u): returns the value and standard deviation.
- [`ach_from_constant_injection_propagate`](#ach_from_constant_injection_propagate): returns the value and standard deviation with its complete gradient.
### balance_point_u

**In plain words:** Carries input uncertainties through `balance_point`.
### balance_point_propagate

**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.
### degree_day_energy_u

**In plain words:** Carries input uncertainties through `degree_day_energy`.
### degree_day_energy_propagate

**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.
### ua_from_energy_u

**In plain words:** Carries input uncertainties through `ua_from_energy`.
### ua_from_energy_propagate

**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.
### hdd_single_triangle_u

**In plain words:** Carries input uncertainties through `hdd_single_triangle`.
### hdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.
### cdd_single_triangle_u

**In plain words:** Carries input uncertainties through `cdd_single_triangle`.
### cdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.
### hdd_double_triangle_u

**In plain words:** Carries input uncertainties through `hdd_double_triangle`.
### hdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.
### cdd_double_triangle_u

**In plain words:** Carries input uncertainties through `cdd_double_triangle`.
### cdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.
### hdd_mean_u

**In plain words:** Carries input uncertainties through `hdd_mean`.
### hdd_mean_propagate

**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.
### cdd_mean_u

**In plain words:** Carries input uncertainties through `cdd_mean`.
### cdd_mean_propagate

**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.
### hdd_met_office_u

**In plain words:** Carries input uncertainties through `hdd_met_office`.
### hdd_met_office_propagate

**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.
### cdd_met_office_u

**In plain words:** Carries input uncertainties through `cdd_met_office`.
### cdd_met_office_propagate

**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.
### sherman_grimsrud_flow_u

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.
### sherman_grimsrud_flow_propagate

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.
### enhanced_flow_u

**In plain words:** Carries input uncertainties through `enhanced_flow`.
### enhanced_flow_propagate

**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.
### air_changes_per_hour_u

**In plain words:** Carries input uncertainties through `air_changes_per_hour`.
### air_changes_per_hour_propagate

**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.
### ach_from_decay_u

**In plain words:** Carries input uncertainties through `ach_from_decay`.
### ach_from_decay_propagate

**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.
### ach_from_constant_injection_u

**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.
### ach_from_constant_injection_propagate

**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
