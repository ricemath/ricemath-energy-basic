# ricemath-energy-basic

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-06 18:28:03 UTC
Development branch: `dev-002`
Commits main..dev-002: 5
Commits to the 500 close: 495

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 85 | 1 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `ENERGY-PERL-4-FIXTURE-REPLAY-WITH-EQUAL-BITS`
- `ENERGY-RESTORE-THE-F64-TO-F32-CAST-IN-FROM-F64-WITH-ITS-D`

Last cycle close: dev-001 → dev-002 at 2026-12-05 15:49:53 UTC
<!-- factory-progress:end -->

Compute building heating and cooling degree days (°C·day or °F·day), air infiltration and RC thermal temperatures in Rust for engineers and scientists, using UK Met Office, Baskerville–Emin single sine, Allen double sine, Erbs monthly, Sherman–Grimsrud and 1R1C / 2R2C / 3R2C methods.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a task.

- [Compute daily heating and cooling degree days](docs/guide/daily-heating-and-cooling-degree-days.md): mean, UK Met Office, single sine and double sine.
- [Sum degree days from hourly or daily temperatures](docs/guide/degree-days-from-hourly-and-daily-temperatures.md).
- [Estimate monthly degree days with Erbs](docs/guide/monthly-degree-days-erbs.md).
- [Compute balance temperature and degree-day energy](docs/guide/balance-temperature-and-degree-day-energy.md).
- [Compute infiltration and air changes per hour](docs/guide/infiltration-and-air-changes-per-hour.md): Sherman–Grimsrud (LBL) and enhanced models.
- [Compute air leakage from stack and wind pressure](docs/guide/air-leakage-from-stack-and-wind-pressure.md): power law, leakage area and flow superposition.
- [Fit a blower-door power law](docs/guide/blower-door-power-law-fit.md): log-log least squares; ASTM E779 and ISO 9972 are cited for the test context.
- [Step a building RC thermal model](docs/guide/building-rc-thermal-model.md): 1R1C and two-node 2R2C / 3R2C networks.

## Install and compute heating degree days

The package is `ricemath-energy-basic`; Rust imports use `ricemath_energy_basic`.
Release 0.1 is prepared but unpublished (`publish = false`). After the owner publishes it,
the registry dependency will be:

```toml
[dependencies]
ricemath-energy-basic = "0.1.0"
```

For a local checkout, use `ricemath-energy-basic = { path = "../ricemath-energy-basic-rust" }`
instead, with the path adjusted to your checkout. The declared minimum Rust version is 1.85.

Compute heating degree days by the UK Met Office method, then estimate heating energy.
Temperatures are °C, the heat loss coefficient is W/K, and the returned energy is Wh.
The example body can run in a function returning `Result<(), Error>`.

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

## Find a function

Every function re-exported by [the crate root](src/lib.rs) appears below and returns a `Result`.
The crate is unit-neutral. These are example units for one consistent input set.
For degree days, temperatures and bases use the same scale; DD means °C·day (or °F·day).
For RC models, use K/W, J/K, W and s; temperatures may use °C or K consistently.
Flow coefficients must match the chosen pressure, temperature, area and flow units.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `balance_point` | Balance temperature (°C) | Setpoint (°C), gains (W), heat loss coefficient (W/K) | Setpoint minus gains / heat loss coefficient. |
| `degree_day_energy` | Input energy (Wh) | Heat loss coefficient (W/K), DD, efficiency (dimensionless) | Converts days to hours; divides by efficiency. |
| `ua_from_energy` | Heat loss coefficient (W/K) | Input energy (Wh), DD, efficiency (dimensionless) | Inverse of degree-day energy. |
| `cdd_mean` | Cooling DD | Minimum, maximum, base (°C) | Positive mean excess above base. |
| `cdd_met_office` | Cooling DD | Minimum, maximum, base (°C) | UK Met Office four-case method. |
| `hdd_mean` | Heating DD | Minimum, maximum, base (°C) | Positive mean deficit below base. |
| `hdd_met_office` | Heating DD | Minimum, maximum, base (°C) | UK Met Office four-case method. |
| `power_law_fit` | `PowerLawFit`: c (m³/s/Paⁿ), n and R² (dimensionless) | Pressure differences (Pa), measured flows (m³/s) | Two-pass least squares in logarithms; R² is in log space. |
| `air_changes_per_hour` | Air changes (h⁻¹) | Flow (m³/s), volume (m³) | Flow and volume must use the same volume unit. |
| `enhanced_flow` | Infiltration flow (coefficient-defined, e.g. m³/s) | Flow coefficient, exponent, ΔT (K), wind (m/s), stack/wind coefficients, shelter factor | Caller supplies coefficients with compatible units. |
| `sherman_grimsrud_flow` | Infiltration flow (coefficient-defined, e.g. L/s) | Effective leakage area (e.g. cm²), ΔT (K), wind (m/s), stack/wind coefficients | Basic LBL model; coefficients set the unit conversion. |
| `cdd_monthly_erbs` | Monthly cooling DD | Monthly mean, daily-mean standard deviation, base (°C), duration (days) | Erbs, Klein and Beckman monthly form. |
| `hdd_monthly_erbs` | Monthly heating DD | Monthly mean, daily-mean standard deviation, base (°C), duration (days) | Standard deviation and duration must be positive. |
| `leakage_area` | Leakage area (m²) | c (m³/s/Paⁿ), n, reference pressure (Pa), density (kg/m³), discharge coefficient | Orifice relation at the reference pressure. |
| `power_law_flow` | Signed flow (m³/s) | c (m³/s/Paⁿ), n (dimensionless), signed pressure difference (Pa) | Flow has the sign of pressure difference. |
| `stack_pressure` | Signed pressure difference (Pa) | Density (kg/m³), gravity (m/s²), height (m), absolute temperatures (K) | Height is relative to the neutral pressure plane. |
| `superpose_flows` | Combined flow (m³/s) | Nonnegative stack/wind flows (m³/s), n and interaction factor (dimensionless) | Walker–Wilson form; caller supplies interaction factor. |
| `wind_pressure` | Signed pressure difference (Pa) | Density (kg/m³), pressure coefficient (dimensionless), speed (m/s) | Pressure coefficient may be negative. |
| `rc1_heat_for_setpoint` | Required heat input (W) | Resistance (K/W), capacity (J/K), step (s), initial/outside/target temperatures (°C) | Constant input that reaches the target; negative means cooling. |
| `rc1_steady` | Steady temperature (°C) | Resistance (K/W), outside temperature (°C), heat input (W) | One-node equilibrium. |
| `rc1_step` | Temperature after step (°C) | Resistance (K/W), capacity (J/K), step (s), initial/outside temperatures (°C), heat input (W) | Exact linear ODE step with constant inputs. |
| `rc1_time_constant` | Time constant (s) | Resistance (K/W), capacity (J/K) | Product of resistance and capacity. |
| `two_node_steady` | [Air, mass] temperatures (°C) | `TwoNode` capacities (J/K), conductances (W/K), outside temperature (°C), node heat inputs (W) | Use zero mass-to-outside conductance for 2R2C. |
| `two_node_step` | [Air, mass] temperatures after step (°C) | `TwoNode`, step (s), initial/outside temperatures (°C), node heat inputs (W) | Exact matrix exponential step with constant inputs. |
| `two_node_time_constants` | [Long, short] time constants (s) | `TwoNode` capacities (J/K), conductances (W/K) | Covers 2R2C and 3R2C networks. |
| `cdd_hourly` | Cooling DD | Hourly temperatures, base (°C) | Sums positive hourly excesses and divides by 24. |
| `degree_day_sum` | Heating or cooling DD | Daily [minimum, maximum] pairs, base (°C), kind and method selectors | `DailyMethod`: Mean, MetOffice or SingleSine. |
| `hdd_hourly` | Heating DD | Hourly temperatures, base (°C) | Sums positive hourly deficits and divides by 24. |
| `cdd_double_sine` | Cooling DD | Minimum, maximum, next minimum, base (°C) | Allen double sine; averages two half-day contributions. |
| `cdd_single_sine` | Cooling DD | Minimum, maximum, base (°C) | Baskerville–Emin single sine. |
| `hdd_double_sine` | Heating DD | Minimum, maximum, next minimum, base (°C) | Each minimum must be at most the maximum. |
| `hdd_single_sine` | Heating DD | Minimum, maximum, base (°C) | Integrates the deficit below base over a sine. |

## Handle errors and choose units

All functions return the non-exhaustive [`Error`](src/error.rs) type on failure:

- `InvalidInput { name, reason }`: a nonfinite input, an out-of-domain value or an invalid slice. The error names the first failing input in argument order.
- `NoValue { reason }`: valid inputs give no finite result, including overflow, a fit with no pressure spread, a disconnected two-node network or a negative superposition sum.

Daily minima must not exceed their maxima. Hourly and daily series must be nonempty.
The fit needs matching slices with at least two positive pressure/flow pairs.
Monthly standard deviation and duration, RC resistances and capacities, and building volume must be positive.
Conductances, wind speed, leakage area and flow magnitudes must be nonnegative.
Flow-law exponents must satisfy `0 < n <= 1`; the fitted exponent is a regression output.
Energy efficiency must be positive; degree days must be positive for `ua_from_energy`.
RC step duration may be zero except when solving for setpoint heat, which needs a positive duration.
See each module's [input rules](src/lib.rs) for the complete argument domains.
Handbook coefficients, shelter factors and discharge coefficients are caller inputs; no standard tables are included.

The sealed `Float` trait supports `f32` and `f64`. Choose the type with a suffix such as `5.0_f32`
or `5.0_f64`; every argument in a call uses that type. There are no unit types or automatic conversions.
For stack pressure, temperatures must be absolute (e.g. K).
Disable default features with `ricemath-energy-basic = { version = "0.1.0", default-features = false }`
for `no_std`. The library allocates nothing and uses `libm` for transcendental math.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers 32 functions in both `f64` and `f32`: 2,286 fixture rows per type, including 439 and 444 error rows respectively.
Route O uses mpmath at 70 digits; route S checks another calculation at 100 digits where provided. See [the route definitions](PLAN.md#sources-and-validation-routes).
Route X uses scipy/numpy float64 values for 1,384 `f64` rows and 1,381 `f32` rows; some functions have no X comparison. Route P checks properties in Rust tests.
`worst` measures error in units of epsilon times the fixture scale: maxima are 3.389 (`f64`) and 2.139 (`f32`), within the fixture factor 16. These are fixture results, not a universal relative-error guarantee.
The routes check algebra and implementation; they do not establish agreement with unread source texts, published tables or measured buildings.

## C library

The C library `capi/` gives the functions listed in [docs/c-api.md](docs/c-api.md) to C with the bits of the Rust result; it is stateless and builds without `std`.
It uses `unsafe` only at the C boundary, and the Rust crate has no unsafe code.
The C library is not published.

A pure Go port of every function is in `go/` (package `energybasic`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` exposes the C library through the JavaScript wrapper `wasm/js/`, with TypeScript declarations.
The wrapper `@ricemath/energy-basic` is private and not published; see [docs/wasm.md](docs/wasm.md) for build instructions and a Node example.

The Perl binding `Math::RiceMath::EnergyBasic` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Python

The package `ricemath_energy_basic` in `python/` binds the C library with ctypes (standard library only), with every function in f64 and f32 replayed bit for bit against the fixtures.
The package is not published; see [docs/python.md](docs/python.md).

- MATLAB/Octave functions call the C library through one MEX gateway; see [docs/matlab.md](docs/matlab.md).
## Citations and licence

The [specifications](spec/) record these method citations with `read: none` and `locator: missing`.
No method source text was read; several method forms were written from memory of public descriptions.

- [Daily degree days](spec/daily.yaml) and [hourly sums](spec/series.yaml): UK Met Office degree-day equations; CIBSE TM41, *Degree-days: theory and application*.
- [Sine degree days](spec/sine.yaml): Baskerville, G. L. and Emin, P. (1969), rapid estimation of heat accumulation from maximum and minimum temperatures; Allen, J. C. (1976), a modified sine wave method for calculating degree days.
- [Monthly degree days](spec/monthly.yaml): Erbs, D. G., Klein, S. A. and Beckman, W. A. (1983), estimation of degree-days and ambient temperature bin data from monthly-average temperatures; Duffie, J. A. and Beckman, W. A., *Solar Engineering of Thermal Processes*.
- [Infiltration](spec/infiltration.yaml): Sherman, M. H. and Grimsrud, D. T. (1980), infiltration-pressurization correlation: simplified physical modeling; ASHRAE Handbook, *Fundamentals*, chapter on ventilation and infiltration.
- [Flow superposition](spec/power_law.yaml): Walker, I. S. and Wilson, D. J. (1998), field validation of algebraic equations for stack and wind driven air infiltration calculations; orifice and power-law relations.
- [Blower-door regression](spec/fit.yaml): ASTM E779 and ISO 9972, fan pressurization test context; no claim of standards compliance.
- [Balance and energy](spec/balance.yaml): degree-day energy mathematics. [1R1C](spec/rc1.yaml): exact linear first-order ODE solution. [Two-node models](spec/rc2.yaml): Sylvester's formula and divided differences for the matrix exponential. [Sine cutoffs](spec/sine_cutoff.yaml): supplied equations, no source text read.

Validation citations are mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause).
Their spec entries also say `read: none`; their locators describe validation routes.
[Provenance](PROVENANCE.md) records documentation use and public-function calls, with package source code unread.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
Development cycle dev-002 starts from main commit a21110e0e13f4bf69f93f684813596d249c79ba1.
