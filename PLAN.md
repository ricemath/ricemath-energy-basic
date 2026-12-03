# PLAN: ricemath-energy-basic

Status 2026-12-01: release 0.1 prepared; all rows done, nothing published. The rows below are
drafted for the SkyBuild project of this repository; a row key is written here by its tail (the service
adds the project prefix `ENERGY-`). Plan source: the owner's `ricemathplan`
directory (domains/build-heat-building-physics.md row BUILD-6; 08-owner-decisions.md, D13;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (overlap check)

The plan row BUILD-6 has no overlap note; the shelf table says "Degree days, simple load methods:
scattered / none". No Rust crate gives these methods. Python has scattered scripts and large
simulation engines (EnergyPlus, OpenStudio), not small checked functions. This crate is worth it:
`no_std` and `f32` (controllers and meters can run the RC step and the degree days), fixtures with
two mpmath routes and stated tolerances, provenance of each method, and later bindings (C, wasm).

## Scope of release 0.1

For `f32` and `f64`, 32 functions in 10 modules:

- Degree days of one day: mean method and UK Met Office method (`daily`, seed); single sine and
  double sine (`sine`).
- Degree days from many values: hourly temperatures, the sum of daily degree days by a chosen
  method (`series`); the monthly degree days of Erbs from a monthly mean and the standard
  deviation of the daily means (`monthly`); the balance point, the degree-day energy and its
  inverse (`balance`).
- Infiltration: the Sherman-Grimsrud model (effective leakage area with stack and wind
  coefficients), the enhanced model (flow coefficient and exponent), the air changes per hour
  (`infiltration`); the stack and wind pressure differences, the power-law flow, the leakage area
  at a reference pressure, the superposition of stack and wind flows with an interaction factor
  (`power_law`); the log-log least-squares fit of a blower-door test (`fit`).
- RC thermal models: 1R1C time constant, steady temperature, exact step, heat for a set temperature
  (`rc1`, seed); the two-node network (2R2C with `g_mass_out = 0`, 3R2C) with steady temperatures,
  the two time constants and the exact step (`rc2`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no other
ricemath crate; lint standard v1 from the first commit.

Adjustments to the plan row (2026-12-01):

1. "Infiltration models (ASHRAE basic, LBL)": the models are written as equations; their
   coefficients (stack and wind coefficients, shelter factors, discharge coefficients, the
   interaction factor) are caller inputs. No handbook or standard table is in the crate (owner
   decision D13: design-code material is equations only).
2. "Simple RC building thermal models (2R2C etc.)": 0.1 has 1R1C and one general two-node network
   that covers 2R2C and 3R2C. The 5R1C model of ISO 13790 / ISO 52016, networks of more than two
   nodes and solar gain models are later.
3. Written from memory, not checked against a source: the four cases of the Met Office method, the
   form of Erbs with `a = 1.698`, the enhanced infiltration model and the superposition form
   `(Qs^(1/n) + Qw^(1/n) + B (Qs Qw)^(1/(2n)))^n`. Routes O and S check the algebra, not the
   method text. A later row that reads the sources checks them (`read: none` in each spec).
4. Degree days are absolute quantities: the error of a degree-day function is judged against the
   size of its inputs (`scale = |o| + sum of |argument|`), not against the value, which is often 0.
5. No units: the caller keeps one consistent set of units (design point C9).

Later, not in 0.1: the horizontal and vertical cutoffs of the sine methods, the triangle methods,
degree days from a bin method, variable-base degree days by regression (PRISM), the ISO 13790 /
52016 5R1C model, networks of more than two nodes, simulation over input slices with a caller
output buffer, the AIM-2 flow coefficients, wind speed profiles, the stack effect of multi-zone
buildings, unit types, the Python package (its own repository), calculator pages,
other languages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `PI`) and the operations the methods need (`abs`, `sqrt`, `cbrt`, `powf`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `asin`, `is_nan`, `is_finite`, conversions `from_f64`, `to_f64`). All math operations go through `libm`. |
| C2 | Every function returns `Result<T, Error>` (or `[T; 2]`, or `PowerLawFit<T>`). No validity-range flag: the methods have no fitted range in 0.1. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments (slice elements in order), by `crate::error::check(name, v, Rule::Finite / Positive / NonNegative)` and `check_day(t_min, t_max)` (`t_max >= t_min`). A result that is not finite (overflow) is `NoValue` through `crate::error::finite`. A temperature may be negative; a time step may be 0 where the stub says so. |
| C4 | Slices: `&[T]` (hourly temperatures, fit points) and `&[[T; 2]]` (days). An empty slice is `InvalidInput` with the slice name. No allocation: sums go left to right in `T`; the fit uses two passes with centred sums. |
| C5 | Shared types in `src/kinds.rs`: `DegreeDayKind` (`Heating`, `Cooling`) and `DailyMethod` (`Mean`, `MetOffice`, `SingleSine`), both `#[non_exhaustive]`; `TwoNode<T>` (public fields `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`); `PowerLawFit<T>` (`c`, `n`, `r_squared`). |
| C6 | The functions are free functions, one public module per row, declared in the seed. Every function name is unique in the crate, so the crate root can re-export all of them. Only the seed functions are re-exported at the root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C7 | Method. Each stub doc states the method in its operation order; the tolerance factors of the fixture rows were measured for that order. Stable forms: `0.5 t_min + 0.5 t_max` (no overflow); `sqrt((1 - s)(1 + s))` for `cos(asin s)` (base near `t_min` or `t_max`); `-exp_m1(-dt / tau)` for `1 - exp(-dt / tau)` (small time steps); `ln_1p(exp(-2 a |h|))` with the branch on the sign of `h` (Erbs at a large `|h|`); centred sums (fit with close pressures); the divided difference of `exp_m1` at the two eigenvalues (two-node step with equal, nearly equal or far apart eigenvalues); `det = gao gam + gao gmo + gam gmo` (no cancellation). |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale`: for the degree-day functions the size of the inputs (adjustment 4); for the other functions `|o| + sum of |a do/da|` over the arguments and slice elements (the condition of the value). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function and variant. |
| C9 | Units: the crate is unit-neutral. Temperatures in one unit (the degree days follow it); RC models in one energy, temperature and time unit (for example J, K, s); infiltration in the units of the caller's coefficients. Each module doc says which quantities must agree. |
| C10 | Lint standard v1 (`tools/lint/`, the lint tables of `Cargo.toml`, `tools/lint/check_lints.py` in the gate). Baseline: one `expect` in `src/float.rs` (the `f64` to `f32` conversion). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the papers
and method descriptions with `read: none` and no locator (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The closed form of the stub doc in mpmath at 70 digits | `tools/oracle/formulas.py`, the `o` column |
| S | A second calculation at 100 digits: `mpmath.quad` of the daily sine; the Erbs form with `cosh`; the normal equations of the fit (`lu_solve`); `mpmath.expm` of the augmented matrix (1R1C and two-node step); `lu_solve` and `eig` (two-node steady state and time constants); the affine heat from two steps; for the short algebraic rules the rule written a second time. The generator stops when O and S differ by more than `1e-35 scale` | the generator only |
| X | scipy and numpy in float64. Independent: `scipy.integrate.quad` (sine), `numpy.polyfit` and `corrcoef` (fit), `scipy.integrate.solve_ivp` (1R1C step), `scipy.linalg.expm`, `numpy.linalg.solve` and `eigvals` (two-node). Coarse only (the plain form in float64; there is no independent package): mean degree days, Erbs, balance, Sherman-Grimsrud, air changes, power law. None: Met Office, hourly and sum, enhanced model, superposition, heat for a set temperature | the `x` column |
| P | Properties in the test files: `hdd - cdd = base - mean`; the cases join without a jump; two steps of `dt` equal one step of `2 dt`; the steady state is a fixed point; inverses (`ua_from_energy`, the set-temperature heat); f32 against f64 | the test files |

Hard cases in the fixtures: the base equal to `t_min`, `t_max`, the mean, one ulp beside `t_max`
and `t_min`, and `1e-7` of the amplitude below `t_max` (the stable `cos` form of the sine method);
f32 overflow of the degree days (`NoValue` in the f32 file only) and of the time constant; Erbs at
`|h|` up to about 20 (the naive form loses all digits); a fit through six points within 0.005 Pa of
50 Pa (centred sums); time steps of `1e-6` and `1e-3` s against a time constant of `1e4` s; two-node
networks with equal eigenvalues (`g_air_mass = 0`, equal nodes), nearly equal eigenvalues
(`g_air_mass = 1e-6`) and a stiff network (`c_air = 1e3`, `c_mass = 1e9`); networks with a node
that has no path to the outside (`NoValue`); a superposition with a negative sum (`NoValue`).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions are set from a float mirror of the stated method, not from the code of the row. If a
row cannot meet a tolerance with the stated method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (variant, arguments), the largest
measured error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `daily`, `rc1`, oracle, fixtures, stubs, specs, gate | - |
| SINE-DEGREE-DAYS | `sine`: 4 functions | - |
| MONTHLY-ERBS | `monthly`: 2 functions | - |
| BALANCE-POINT-ENERGY | `balance`: 3 functions | - |
| INFILTRATION-MODELS | `infiltration`: 3 functions | - |
| POWER-LAW-LEAKAGE | `power_law`: 5 functions | - |
| BLOWER-DOOR-FIT | `fit`: 1 function | - |
| RC-TWO-NODE | `rc2`: 3 functions | - |
| DEGREE-DAY-SERIES | `series`: 3 functions (the sum calls the sine functions) | SINE-DEGREE-DAYS |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/` (stateless): C functions for the 36 functions named in the rows in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/` over the C library, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -5 | Python package `python/ricemath_energy_basic` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -5 |

Each function row edits only its own module file and spec file and creates its own test file, so
the seven parallel rows run without file overlap.

## Not measured or not done in the seed

- The method forms written from memory (adjustment 3) are not checked against the sources.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The
  float mirror uses the C library of the host for `pow`, `exp`, `log`, `asin` and `sqrt`, the crate
  uses `libm`; the factor 4 covers the difference.
- No comparison with published degree-day tables or measured buildings.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
