# C library

`capi/` is a thin, stateless layer over the Rust crate: it has no formula of its own.
Each successful result has the bits of the corresponding Rust result in the same real type.
The library is not published. Its header, `capi/include/ricemath_energybasic.h`, is generated
by `python3 -I tools/gen_capi.py`; do not edit the header by hand.

## Build and link

From the repository root, build the static and shared libraries with default `std` support:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

For a Linux program `prog.c` that includes `ricemath_energybasic.h`, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_energy_basic_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the `thumbv7em-none-eabihf` Rust target installed, the gate builds
only a static library without `std`:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-energy-basic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_energy_basic_capi.a`.
Link it with the firmware's target linker and startup code. On bare-metal targets this library
supplies the Rust panic handler, which spins forever. Link only one Rust static library into
the firmware so that the panic handler and Rust runtime support have one definition.

## Calls and data

Use `rm_energybasic_<function>` for f64 (`double`) and append `_f32` for f32 (`float`).
Arguments follow the Rust function order, with slices expanded to a pointer and a `size_t`
length, followed by `out`, then `detail`. Every calculation returns an `int32_t` status.
Degree-day regression and variable-base fit use separate output pointers in the order shown below.
The three metadata functions described below have no `out` or `detail` argument.

`rm_energybasic_two_node` is an input struct passed by pointer, with five `double` fields
in order: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` (capacities, then conductances).
`rm_energybasic_two_node_f32` uses the same order with `float` fields.
`rm_energybasic_fit_result` is an output struct passed by pointer, with three `double` fields
in order: `c`, `n`, `r_squared`; `rm_energybasic_fit_result_f32` uses `float` fields.

The caller must keep one consistent set of units; no unit is checked or converted.
Degree days use one temperature scale throughout. RC models need consistent energy,
temperature and time units. Infiltration coefficients must match the caller's units;
flow is volume per second and air changes are per hour. Stack temperatures are absolute.

<<<<<<< HEAD
The table lists the 60 calculation functions, without the prefix or `_f32` suffix.
=======
The reference below covers the 60 calculation functions, without the prefix or `_f32` suffix.
>>>>>>> b789acc35b067e83abaf5c7645211a44ede6dce2
Arguments shown exclude the final output pointers and `detail`. An unmarked result is one real value.

For daily functions `t_min_next` is the following day's minimum.

| Module | Function | Arguments before outputs and `detail` | Result |
|---|---|---|---|
| daily | `hdd_single_triangle` | `t_min, t_max, base` | Single-triangle heating degree days |
| daily | `cdd_single_triangle` | `t_min, t_max, base` | Single-triangle cooling degree days |
| daily | `hdd_double_triangle` | `t_min, t_max, t_min_next, base` | Double-triangle heating degree days |
| daily | `cdd_double_triangle` | `t_min, t_max, t_min_next, base` | Double-triangle cooling degree days |
| fit | `degree_day_regression` | `t_mean, t_mean_len, energy, energy_len, base, kind` | Outputs: intercept, slope, r_squared |
| fit | `variable_base_fit` | `t_mean, t_mean_len, energy, energy_len, kind, base_lo, base_hi, steps` | Outputs: base_out, intercept, slope, r_squared |
| infiltration | `ach_from_decay` | `c0, c1, c_out, dt` | Decay rate per unit of dt |
| infiltration | `ach_from_decay_series` | `times, times_len, conc, conc_len, c_out` | Decay rate per unit of times |
| infiltration | `ach_from_constant_injection` | `rate, conc, c_out, volume` | Constant-injection air change rate |
| monthly | `hdd_monthly_hitchin` | `t_mean, base, k, days` | Hitchin heating degree days |
| monthly | `cdd_monthly_hitchin` | `t_mean, base, k, days` | Hitchin cooling degree days |
| monthly | `degree_days_hitchin_months` | `months, n, base, k, kind` | Sum over n adjacent [mean temperature, days] pairs |
| daily | `hdd_mean` | `t_min, t_max, base` | Heating degree days, mean method |
| daily | `cdd_mean` | `t_min, t_max, base` | Cooling degree days, mean method |
| daily | `hdd_met_office` | `t_min, t_max, base` | Heating degree days, four-case method |
| daily | `cdd_met_office` | `t_min, t_max, base` | Cooling degree days, four-case method |
| sine | `hdd_single_sine` | `t_min, t_max, base` | Heating degree days, daily sine |
| sine | `cdd_single_sine` | `t_min, t_max, base` | Cooling degree days, daily sine |
| sine | `hdd_double_sine` | `t_min, t_max, t_min_next, base` | Mean of two heating single sines |
| sine | `cdd_double_sine` | `t_min, t_max, t_min_next, base` | Mean of two cooling single sines |
| sine | `cdd_single_sine_horizontal` | `t_min, t_max, base, upper` | Cooling degree days, temperature capped at `upper` |
| sine | `cdd_single_sine_vertical` | `t_min, t_max, base, upper` | Cooling degree days, no contribution above `upper` |
| sine | `cdd_double_sine_horizontal` | `t_min, t_max, t_min_next, base, upper` | Mean of two horizontal cutoffs |
| sine | `cdd_double_sine_vertical` | `t_min, t_max, t_min_next, base, upper` | Mean of two vertical cutoffs |
| series | `hdd_hourly` | `temps, n, base` | Sum of hourly heating deficits divided by 24 |
| series | `cdd_hourly` | `temps, n, base` | Sum of hourly cooling excesses divided by 24 |
| series | `degree_day_sum` | `days, n, base, kind, method` | Sum of selected daily degree days |
| monthly | `hdd_monthly_erbs` | `t_mean, sigma, base, days` | Monthly heating degree days, Erbs |
| monthly | `cdd_monthly_erbs` | `t_mean, sigma, base, days` | Monthly cooling degree days, Erbs |
| balance | `balance_point` | `t_set, gains, ua` | Balance temperature: setpoint minus gains / ua |
| balance | `degree_day_energy` | `ua, degree_days, efficiency` | Input energy: 24 ua degree_days / efficiency |
| balance | `ua_from_energy` | `energy, degree_days, efficiency` | Heat loss coefficient, inverse of energy |
| infiltration | `sherman_grimsrud_flow` | `ela, dt, wind, c_stack, c_wind` | Basic infiltration flow |
| infiltration | `enhanced_flow` | `c, n, dt, wind, c_stack, c_wind, shelter` | Enhanced infiltration flow |
| infiltration | `air_changes_per_hour` | `flow, volume` | 3600 flow / volume |
| power_law | `stack_pressure` | `rho_out, g, height, t_in, t_out` | Signed stack pressure difference |
| power_law | `wind_pressure` | `rho, cp, speed` | Signed wind pressure difference |
| power_law | `power_law_flow` | `c, n, dp` | Signed flow: sign(dp) c abs(dp)^n |
| power_law | `leakage_area` | `c, n, dp_ref, rho, cd` | Leakage area at reference pressure |
| power_law | `superpose_flows` | `q_stack, q_wind, n, b` | Combined stack and wind flow |
| fit | `power_law_fit` | `dp, dp_len, q, q_len` | Fit struct: coefficient, exponent, R² in log space |
| rc1 | `rc1_time_constant` | `r, c` | Time constant r c |
| rc1 | `rc1_steady` | `r, t_out, q` | Steady temperature |
| rc1 | `rc1_step` | `r, c, dt, t0, t_out, q` | Temperature after exact constant-input step |
| rc1 | `rc1_heat_for_setpoint` | `r, c, dt, t0, t_out, t_set` | Constant heat input to reach setpoint |
| rc2 | `two_node_steady` | `net, t_out, q_air, q_mass` | Two steady temperatures |
| rc2 | `two_node_time_constants` | `net` | Two time constants |
| rc2 | `two_node_step` | `net, dt, state, t_out, q_air, q_mass` | Two temperatures after exact step |
| power_law | `wind_speed_power_law` | `speed_ref, z_ref, z, alpha` | Power-law wind profile |
| power_law | `wind_speed_log_law` | `speed_ref, z_ref, z, z0` | Logarithmic wind profile |
| power_law | `wind_speed_site` | `speed_met, z_met, alpha_met, delta_met, z, alpha, delta` | Site wind profile |
| power_law | `wind_pressure_at_height` | `rho, cp, speed_ref, z_ref, z, alpha` | Wind pressure at height |
| power_law | `neutral_level` | `leaks, leaks_len, rho_out, g, t_in, t_out` | Neutral level from leakage triples [z, c, n] |
| power_law | `stack_flows` | `leaks, leaks_len, rho_out, g, t_in, t_out, out, out_len, inflow` | Per-opening flows and scalar total inflow |
| rc1 | `rc1_simulate` | `r, c, dt, t0, t_out, t_out_len, q, q_len, out, out_len` | Temperature series |
| rc1 | `rc1_heat_for_setpoints` | `r, c, dt, t0, t_out, t_out_len, t_set, t_set_len, out, out_len` | Heat series for setpoints |
| rc2 | `two_node_simulate` | `net, dt, state, t_out, t_out_len, q_air, q_air_len, q_mass, q_mass_len, out, out_len` | Temperature pairs [air, mass] |
| series | `temperature_bins` | `temps, temps_len, lowest, width, out, out_len` | Accumulate counts into initialized nonnegative hours |
| series | `degree_days_from_bins` | `bin_temps, bin_temps_len, hours, hours_len, base, kind` | Degree days from temperature bins |
| series | `bin_energy` | `bin_temps, bin_temps_len, hours, hours_len, ua, balance, efficiency` | Heating energy from bins |

The appended exports also provide single/double triangle heating/cooling degree days
(`t_min, t_max, [t_min_next,] base`), Hitchin heating/cooling monthly degree days
(`t_mean, base, k, days`), `ach_from_decay(c0, c1, c_out, dt)` and
`ach_from_constant_injection(rate, conc, c_out, volume)`.

`degree_day_regression(t_mean, t_mean_len, energy, energy_len, base, kind, intercept, slope, r_squared, detail)`
writes three scalar outputs through separate pointers.
`variable_base_fit(t_mean, t_mean_len, energy, energy_len, kind, base_lo, base_hi, steps, base_out, intercept, slope, r_squared, detail)`
writes four scalar outputs through separate pointers; `steps` is `size_t`.
`ach_from_decay_series(times, t_len, conc, c_len, c_out, out, detail)` writes one value.
Each slice has its own length, so mismatches reach core validation.
`degree_days_hitchin_months(months, n, base, k, kind, out, detail)` reads `n`
adjacent `[t_mean, days]` pairs and writes one sum. Each has an `_f32` twin.
These functions retain the core units, validation and operation order.

The final appended functions (each with an `_f32` twin) are:
`wind_speed_power_law(speed_ref, z_ref, z, alpha)`,
`wind_speed_log_law(speed_ref, z_ref, z, z0)`,
`wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)`,
`wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)`,
`neutral_level(leaks, leaks_len, rho_out, g, t_in, t_out)`,
`stack_flows(leaks, leaks_len, rho_out, g, t_in, t_out, out, out_len, result, detail)`,
`rc1_simulate(r, c, dt, t0, t_out, t_out_len, q, q_len, out, out_len, detail)`,
`rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_out_len, t_set, t_set_len, out, out_len, detail)`,
`two_node_simulate(net, dt, state, t_out, t_out_len, q_air, q_air_len, q_mass, q_mass_len, out, out_len, detail)`,
`temperature_bins(temps, temps_len, lowest, width, hours, hours_len, detail)`,
`degree_days_from_bins(bin_temps, bin_temps_len, hours, hours_len, base, kind)`,
and `bin_energy(bin_temps, bin_temps_len, hours, hours_len, ua, balance, efficiency)`.
Signatures without explicit output arguments end in `out, detail`.
Leaks contain `leaks_len` adjacent `[height, coefficient, exponent]` triples.
Simulation lengths count time steps; two-node output stores adjacent `[air, mass]`
pairs. Output lengths count scalar entries or pairs respectively. `stack_flows`
writes per-opening flows and scalar total inflow in `result`. `temperature_bins`
increments existing nonnegative counts. Each slice length is checked independently.
These mutable slice outputs follow the core contract and may be partially written
on arithmetic error; scalar results remain unchanged on error. Buffers must not overlap.


`temps` contains `n` hourly values. `days` contains `2*n` real values in adjacent
`[t_min, t_max]` pairs; `n` counts days. The fit reads `dp_len` pressures and `q_len`
flows in matching order. `state` and two-node temperature outputs have two values in
`[air, mass]` order; time constants have `[long, short]` order.

| `kind` code | Header constant | Selection |
|---|---|---|
| 0 | `RM_ENERGYBASIC_KIND_HEATING` | Heating |
| 1 | `RM_ENERGYBASIC_KIND_COOLING` | Cooling |

| `method` code | Header constant | Selection |
|---|---|---|
| 0 | `RM_ENERGYBASIC_METHOD_MEAN` | Mean |
| 1 | `RM_ENERGYBASIC_METHOD_MET_OFFICE` | Met Office |
| 2 | `RM_ENERGYBASIC_METHOD_SINGLE_SINE` | Single sine |

An unknown selector code returns `invalid_input` at the `kind` or `method` argument.

## Status codes and storage rules

Status 0 (`RM_ENERGYBASIC_OK`) means success. Otherwise,
`code = kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position. When no position applies, the code is the kind alone.

| Kind | Header constant | Name |
|---|---|---|
| 0 | `RM_ENERGYBASIC_OK` | `ok` |
| 1 | `RM_ENERGYBASIC_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_ENERGYBASIC_NO_VALUE` | `no_value` |
| 3 | `RM_ENERGYBASIC_NULL_POINTER` | `null_pointer` |
| 4 | `RM_ENERGYBASIC_PANIC` | `panic` |
| 5 | `RM_ENERGYBASIC_UNKNOWN_ERROR` | `unknown_error` |

Invalid core input names first select the C argument of exactly the same name.
If there is no match, use these aliases; if neither matches, there is no position:

| Core name | C argument alias |
|---|---|
| `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` | `net` |
| `t_min`, `t_max` | `days` |
| `z`, `c`, `n` | `leaks` |

For example, `hdd_mean(10, 5, 18, ...)` fails at `t_max`, position 1:
`1 + 256 * (1 + 1) = 513`. A network with `c_air = 0` fails at `net`, position 0:
`1 + 256 * (0 + 1) = 257`. The detail retains `c_air` as the core field name.

`rm_energybasic_error_kind(code)` extracts the kind from the full code.
`rm_energybasic_error_kind_name(code)` also takes the **full code**, and returns the
static name above (`unknown` for an unrecognized kind).
`rm_energybasic_version(void)` returns the static version string.
These three functions have no detail argument. Returned text pointers are static;
do not free them. Text arrays inside a detail belong to the caller's struct.

Only success writes scalar outputs; errors leave them unchanged. Mutable slices follow
the exceptions documented above. Every pointer argument except
`detail` must be nonnull, even with length 0. Null checks precede every other check;
the first null in C parameter order determines the code. Nonnull pointers must be
aligned and valid for the documented lengths, with readable inputs and writable outputs.
Writable buffers must not overlap another argument; overlap is not checked.
With `std`, an internal panic is caught and returns kind `panic`; without `std`, the
bare-metal panic handler described above applies.

The library stores no error state and is thread safe. Each call uses caller-owned storage.
A .NET async call or a Java virtual thread that changes its OS thread cannot lose its error:
the status and optional detail are returned to that call. Concurrent calls must use separate
writable buffers and one detail struct for each call in progress.

## Error detail

The optional last argument points to one `rm_energybasic_error_detail`, shared by both real types.
Its size is 208 bytes, with the following field offsets:

| Field | C type | Offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` is the full returned status. `set` marks valid numeric fields with these bits:

| Bit constant | Value | Valid field |
|---|---|---|
| `RM_ENERGYBASIC_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ENERGYBASIC_DETAIL_FOUND` | 2 | `found` |
| `RM_ENERGYBASIC_DETAIL_INDEX` | 4 | `index` |
| `RM_ENERGYBASIC_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ENERGYBASIC_DETAIL_FOUND_VALUE` | 16 | `found_value` |

No core error of this version sets a bit; numeric detail fields remain zero.
`field` holds the original core name, such as `c_air` or `t_max`; the status code instead
identifies the C argument. `reason` holds the core reason text, or fixed text for a null
pointer, an unknown selector code, an excessive length or a panic. Texts are nul-terminated
UTF-8 with zero-filled remainders (bounded to 31 and 127 bytes respectively).
The entire struct is written on every call, including a caught panic, and is all zero on success.
A null `detail` is allowed and never causes `null_pointer`. Otherwise it must be aligned,
writable, valid for one struct, and must not overlap any other argument.
Use one caller-owned struct for each call in progress.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) calls both real types
and prints two errors with their details. The gate builds it against both static and shared
libraries and compares each output with this block:

<!-- expected output of capi/examples/example.c -->
```text
hdd_met_office 4.125
hdd_single_sine 4.0809883631383626
degree_day_sum 8.6524889409269878
balance_point 18
enhanced_flow 0.046927669963889612
power_law_fit 0.09415418501195208 0.62872002987616427 0.99998771599245961
rc1_step 20
two_node_step 18.525565036340161 18.986967529512924
hdd_single_sine_f32 4.08098793
error code=513 kind=1 name=invalid_input position=1 field=t_max reason=must be at least t_min
error code=257 kind=1 name=invalid_input position=0 field=c_air reason=must be finite and greater than 0
```

The series buffer lengths count scalar entries, except `two_node_simulate`, whose output
length counts `[air, mass]` pairs. Leakage lengths count triples `[z, c, n]`.
RC1 series and stack flows retain core partial buffer writes on arithmetic failure;
scalar `inflow` is written only on success. `temperature_bins` adds to existing hours.
