# WebAssembly module and JavaScript wrapper

The module exposes numbered calls through a plain C ABI over the C library, with no imports, wasm-bindgen, wasm-pack or npm dependency.
One instance is for one thread; it allocates argument and result lists, and a Rust panic traps.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 29 scalar functions | done |
| 2 | Call numbers of the network, slice and selector functions | done |
| 3 | JavaScript wrapper wasm/js/ with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/energy-basic
```

The package needs Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/energy-basic.

## Build

From the repository root, build with Rust and the `wasm32-unknown-unknown` target.
Installing the target is an owner step:

```sh
rustup target add wasm32-unknown-unknown
```

Once the target is installed:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-energy-basic-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_energy_basic_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed. The gate copies the built module to
`target/wasm/ricemath_energy_basic_wasm.wasm` for its Node checks and example.

## Module ABI
Addresses and counts are unsigned 32-bit integers; statuses are signed 32-bit integers.
All addresses are byte offsets in exported linear memory. Text is static, nul-terminated UTF-8.

| Export | Arguments | Return |
|---|---|---|
| rm_energybasic_wasm_args | count: u32 | u32: address of count zeroed f64 arguments |
| rm_energybasic_wasm_call | function: u32 | i32: status, f64 computation |
| rm_energybasic_wasm_call_f32 | function: u32 | i32: status, f32 computation |
| rm_energybasic_wasm_result_ptr | none | u32: result address |
| rm_energybasic_wasm_result_len | none | u32: result count |
| rm_energybasic_wasm_error_ptr | none | u32: last error detail address |
| rm_energybasic_wasm_function_count | none | u32: 36 |
| rm_energybasic_wasm_function_name | function: u32 | u32: name address, zero past the end |
| rm_energybasic_wasm_status_name | code: i32 | u32: status name address |
| rm_energybasic_wasm_version | none | u32: library version address |
Call order: request arguments, create an f64 view and fill it in C argument order, call the chosen precision, then read the result or error detail.
Both modes accept f64 storage; f32 calls round each real argument to f32 and widen the results to f64.
Lengths and selector codes are read directly from the f64 storage in both modes.
Success returns 0, one to three results and an all-zero detail. Failure returns an empty result list and a complete detail.
Argument storage is invalidated by the next args call; results are replaced by the next call. Recreate JavaScript memory views after calls that may grow memory.
The error detail is replaced by every call; copy it before making another call.
The detail is 208 bytes, in the C layout below. Numeric validity bits in set are currently zero; all unused fields are zero.

Detail offsets: code (i32) 0, set (u32) 4, expected (u64) 8, found (u64) 16, index (u64) 24, expected_value (f64) 32, found_value (f64) 40, field (32 bytes) 48, reason (128 bytes) 80. Both text arrays are nul-terminated UTF-8.
C kinds are 0 ok, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic and 5 unknown_error.
A full C status is kind + 256 * (position + 1), with a zero-based C argument position; without a position it is the kind alone.
Status 100 is bad_call: unknown function number, wrong argument count, or malformed integer or pair layout, with an empty field and the explanation in reason.
Other status names come from the C library; see [C API](c-api.md).

| Number | Function | Scalar arguments in C order |
|---|---|---|
| 0 | hdd_mean | t_min, t_max, base |
| 1 | cdd_mean | t_min, t_max, base |
| 2 | hdd_met_office | t_min, t_max, base |
| 3 | cdd_met_office | t_min, t_max, base |
| 4 | hdd_single_sine | t_min, t_max, base |
| 5 | cdd_single_sine | t_min, t_max, base |
| 6 | hdd_double_sine | t_min, t_max, t_min_next, base |
| 7 | cdd_double_sine | t_min, t_max, t_min_next, base |
| 8 | cdd_single_sine_horizontal | t_min, t_max, base, upper |
| 9 | cdd_single_sine_vertical | t_min, t_max, base, upper |
| 10 | cdd_double_sine_horizontal | t_min, t_max, t_min_next, base, upper |
| 11 | cdd_double_sine_vertical | t_min, t_max, t_min_next, base, upper |
| 12 | hdd_monthly_erbs | t_mean, sigma, base, days |
| 13 | cdd_monthly_erbs | t_mean, sigma, base, days |
| 14 | balance_point | t_set, gains, ua |
| 15 | degree_day_energy | ua, degree_days, efficiency |
| 16 | ua_from_energy | energy, degree_days, efficiency |
| 17 | rc1_time_constant | r, c |
| 18 | rc1_steady | r, t_out, q |
| 19 | rc1_step | r, c, dt, t0, t_out, q |
| 20 | rc1_heat_for_setpoint | r, c, dt, t0, t_out, t_set |
| 21 | sherman_grimsrud_flow | ela, dt, wind, c_stack, c_wind |
| 22 | enhanced_flow | c, n, dt, wind, c_stack, c_wind, shelter |
| 23 | air_changes_per_hour | flow, volume |
| 24 | stack_pressure | rho_out, g, height, t_in, t_out |
| 25 | wind_pressure | rho, cp, speed |
| 26 | power_law_flow | c, n, dp |
| 27 | leakage_area | c, n, dp_ref, rho, cd |
| 28 | superpose_flows | q_stack, q_wind, n, b |

Calls 0–28 return one value. The remaining calls use these layouts:

| Number | Function | Arguments in f64 storage | Result count |
|---|---|---|---|
| 29 | two_node_steady | c_air, c_mass, g_air_out, g_air_mass, g_mass_out, t_out, q_air, q_mass | 2 |
| 30 | two_node_time_constants | c_air, c_mass, g_air_out, g_air_mass, g_mass_out | 2 |
| 31 | two_node_step | c_air, c_mass, g_air_out, g_air_mass, g_mass_out, dt, state_air, state_mass, t_out, q_air, q_mass | 2 |
| 32 | power_law_fit | dp_len, q_len, dp_len pressures, q_len flows | 3 |
| 33 | hdd_hourly | base, hourly temperatures (any count) | 1 |
| 34 | cdd_hourly | base, hourly temperatures (any count) | 1 |
| 35 | degree_day_sum | base, kind, method, t_min/t_max pairs (any count) | 1 |

Calls 29 and 31 return `[air, mass]`; 30 returns `[long, short]`; 32 returns `[c, n, r_squared]`.
Lengths must be whole, nonnegative numbers whose sum matches the values supplied.
Selectors must be whole numbers in the i32 range. Kind codes are 0 heating and 1 cooling;
method codes are 0 mean, 1 Met Office and 2 single sine. Other whole codes reach the C library
and return its invalid-input status for `kind` or `method`.
Fractional lengths or selectors, out-of-range integers, mismatched lengths and an odd count
of day values return status 100. Empty temperature or day lists and zero fit lengths reach
the C library with valid aligned pointers and return its empty-slice error.

## JavaScript wrapper

`wasm/js/energy-basic.js` is an ES module for Node 22 and browsers, with declarations in
`energy-basic.d.ts`. It exports `STATUS` (frozen numeric kinds), `EnergyBasicError` and `load`.
`await load(source)` accepts an `ArrayBuffer`, a typed array view, or a compiled
`WebAssembly.Module`. It instantiates with `{}` imports and returns exactly `version`,
`exports` (raw module exports), `functionNames` (the frozen array of 36 ABI names), `f64`, and `f32`.
The wrapper does no fetching. Each precision has these 37 members:

| Member | Arguments | Result |
|---|---|---|
| `call` | ABI name from `functionNames`, number array in the ABI layout above | new `Float64Array` copy |
| `hddMean` | tMin, tMax, base | number |
| `cddMean` | tMin, tMax, base | number |
| `hddMetOffice` | tMin, tMax, base | number |
| `cddMetOffice` | tMin, tMax, base | number |
| `hddSingleSine` | tMin, tMax, base | number |
| `cddSingleSine` | tMin, tMax, base | number |
| `hddDoubleSine` | tMin, tMax, tMinNext, base | number |
| `cddDoubleSine` | tMin, tMax, tMinNext, base | number |
| `cddSingleSineHorizontal` | tMin, tMax, base, upper | number |
| `cddSingleSineVertical` | tMin, tMax, base, upper | number |
| `cddDoubleSineHorizontal` | tMin, tMax, tMinNext, base, upper | number |
| `cddDoubleSineVertical` | tMin, tMax, tMinNext, base, upper | number |
| `hddMonthlyErbs` | tMean, sigma, base, days | number |
| `cddMonthlyErbs` | tMean, sigma, base, days | number |
| `balancePoint` | tSet, gains, ua | number |
| `degreeDayEnergy` | ua, degreeDays, efficiency | number |
| `uaFromEnergy` | energy, degreeDays, efficiency | number |
| `rc1TimeConstant` | r, c | number |
| `rc1Steady` | r, tOut, q | number |
| `rc1Step` | r, c, dt, t0, tOut, q | number |
| `rc1HeatForSetpoint` | r, c, dt, t0, tOut, tSet | number |
| `shermanGrimsrudFlow` | ela, dt, wind, cStack, cWind | number |
| `enhancedFlow` | c, n, dt, wind, cStack, cWind, shelter | number |
| `airChangesPerHour` | flow, volume | number |
| `stackPressure` | rhoOut, g, height, tIn, tOut | number |
| `windPressure` | rho, cp, speed | number |
| `powerLawFlow` | c, n, dp | number |
| `leakageArea` | c, n, dpRef, rho, cd | number |
| `superposeFlows` | qStack, qWind, n, b | number |
| `twoNodeSteady` | net, tOut, qAir, qMass | `[air, mass]` |
| `twoNodeTimeConstants` | net | `[long, short]` |
| `twoNodeStep` | net, dt, state, tOut, qAir, qMass | `[air, mass]` |
| `powerLawFit` | dp array, q array | `{ c, n, rSquared }` |
| `hddHourly` | temps array, base | number |
| `cddHourly` | temps array, base | number |
| `degreeDaySum` | days array, base, kind, method | number |

`net` is `{ cAir, cMass, gAirOut, gAirMass, gMassOut }`; `state` is `[air, mass]`.
Each day is `[tMin, tMax]`. `kind` is `"heating"` or `"cooling"`; `method` is
`"mean"`, `"met_office"` or `"single_sine"`. Unknown names or selector texts throw
`EnergyBasicError` with code 100 before dispatching a computation.

`EnergyBasicError` copies `code`, `status` (`code & 255`), `statusName`, `position`,
`field` and `reason`. `position` is the zero-based C argument position, or -1 if absent.
Its name is `"EnergyBasicError"`; its message is `statusName (code N)` followed by
nonempty field and reason texts separated by `: `. The module supplies status names and error details.

Both precisions accept JavaScript numbers. In `f32`, each floating input is rounded to f32
and each result is an f32 value widened to a JavaScript number. Lengths and selectors stay integers.
Results and error details are copies and survive subsequent calls and memory growth.

## Use from Node

With Node 22, run this as an ES module from the repository root after building:

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/energy-basic.js";
const m = await load(readFileSync(
  "target/wasm32-unknown-unknown/release/ricemath_energy_basic_wasm.wasm"));
console.log(m.f64.hddMetOffice(5, 20, 15.5));
```

Use `m.f64` for double precision and `m.f32` for single precision. Catch
`EnergyBasicError` to read the module's error code, argument position, field and reason.

## Rules

- Use one module instance for one thread. Its argument, result and error storage is
  replaced by calls; the wrapper returns copies of results and error details.
- The module has no imports. `load` takes bytes or a compiled module; it does not fetch files.
- Both precisions accept JavaScript numbers. `f32` rounds each real input to f32,
  computes in f32, then widens each result to a JavaScript number. Lengths and selectors
  remain integers.
- Units are the caller's, as in [the C API](c-api.md#calls-and-data). Keep one consistent
  set of units: one temperature scale for degree days, consistent energy, temperature
  and time for RC models, and matching infiltration coefficients. Stack temperatures
  must be absolute. No unit is checked or converted.
- A Rust panic is a `WebAssembly.RuntimeError` trap.
- Install `@ricemath/energy-basic` from npm, or use the wrapper from this checkout.
- There is no browser page yet.

## Tests and proof of equal bits

The WebAssembly step in `tools/gate.sh` follows the C library example checks. With Node
and `wasm32-unknown-unknown` installed, it builds the release module, checks the types,
and replays native results through the module. Missing Node or the target prints a
`SKIPPED:` line. No dependency or network access is needed.

- `wasm/examples/fixture_results.rs` validates fixture outcomes through the native dispatcher
  and emits results from `values.tsv`, `sine_cutoff.tsv` and their f32 counterparts.
- `wasm/tests/check-types.mjs` compares JavaScript exports, declaration exports, interface
  members and package metadata with the loaded wrapper.
- `wasm/tests/replay.mjs` checks empty module imports, replays every row through raw exports,
  compares status codes, result counts and bits or error fields, and checks six convenience
  wrappers against `call` and raw exports in each precision, error throws and the version.

Each native line has eight tab-separated columns: `R`, precision, function, file and line,
arguments, code, results, detail field. Arguments and successful results are comma-separated
16-digit hexadecimal f64 bits; error results and empty fields use `-`.
The last line is `END 5052`: 2526 rows per precision (2286 values and 240 cutoff rows).
The replay requires all 36 function names and reports at most 20 differences before failing.
Successful checks print `types check:` and `wasm replay:` summaries.


## Example

The ES module [wasm/js/example.mjs](../wasm/js/example.mjs) uses only the Node standard
library and the local wrapper. It calls the same functions in the same order as the
[C example](c-api.md#example), then prints two `EnergyBasicError` details.
Every printed number comes from the module. Double-precision values use JavaScript
`String(value)`; the f32 result uses `toPrecision(9)`.

Run the gate to build and copy the module, then run from the repository root:

```sh
node wasm/js/example.mjs target/wasm/ricemath_energy_basic_wasm.wasm
```

The example exits with code 0. The gate compares its output with this block and fails
if they differ:

<!-- expected output of wasm/js/example.mjs -->
```text
hdd_met_office 4.125
hdd_single_sine 4.0809883631383626
degree_day_sum 8.652488940926988
balance_point 18
enhanced_flow 0.04692766996388961
power_law_fit 0.09415418501195208 0.6287200298761643 0.9999877159924596
rc1_step 20
two_node_step 18.52556503634016 18.986967529512924
hdd_single_sine_f32 4.08098793
error code=513 position=1 field=t_max reason=must be at least t_min
error code=257 position=0 field=c_air reason=must be finite and greater than 0
```

## Measured inputs and uncertainty

The sections above describe the plain calls. They do not change. This section adds the measured call.

| plain call | measured call |
|---|---|
| `f.hddMean(5, 15, 18)` returns `8` | `f.hddMean({ value: 5, stdDev: 0.5 }, 15, { value: 18, stdDev: 0.5 })` returns `{ value: 8, stdDev, gradient, warnings }` |

- **Same name and order:** each real input of a function in [uncertainty-scope.md](uncertainty-scope.md) is a number or a record `{ value, stdDev }`. The wrapper reads a record only after it finds an argument that is not a number. A plain call takes the numeric path as before.
- **Independent inputs:** the standard deviations are combined as independent. For correlated inputs, take `gradient` and combine it with your own covariance matrix: the variance is `g C gᵀ`.
- **Module:** the wrapper calls `rm_energybasic_wasm_propagate` (f64) or `rm_energybasic_wasm_propagate_f32` with the function number. The arguments are the values, then the standard deviations. Each output gives value, standard deviation, note and the gradient. `rm_energybasic_wasm_propagate_input_name(function, index)` names an input for a `near_limit` note. The table of numbers is generated by `tools/gen_wasm_uncertain.py` from the C exports.
- **Limits and seams:** two standard deviations that reach a limit give `near_limit: <input>` in `warnings` and in `console.warn`. A seam with a jump gives status `NO_VALUE` when it takes the only output, or `null` and a reason in `unavailable` for one output of several.
- **Errors:** an invalid `stdDev` names `std_dev`. An `Uncertain` object of RiceMath is rejected, because it would lose its correlations.

The test is `wasm/tests/uncertain.mjs`; it replays `tests/data/uncertain_reference.tsv`.
