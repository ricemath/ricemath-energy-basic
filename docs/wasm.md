# WebAssembly module and JavaScript wrapper

The module exposes numbered calls through a plain C ABI over the C library, with no imports, wasm-bindgen, wasm-pack or npm dependency.
One instance is for one thread; it allocates argument and result lists, and a Rust panic traps.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the 29 scalar functions | done | 1 |
| 2 | Call numbers of the network, slice and selector functions | done | 1 |
| 3 | JavaScript wrapper wasm/js/ with types | planned | 1 |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned | 1 |
| 5 | Document, Node example, README | planned | 1 |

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

| Number | Function | Arguments in f64 storage | Result count |
|---|---|---|---|
| 0 | hdd_mean | t_min, t_max, base | 1 |
| 1 | cdd_mean | t_min, t_max, base | 1 |
| 2 | hdd_met_office | t_min, t_max, base | 1 |
| 3 | cdd_met_office | t_min, t_max, base | 1 |
| 4 | hdd_single_sine | t_min, t_max, base | 1 |
| 5 | cdd_single_sine | t_min, t_max, base | 1 |
| 6 | hdd_double_sine | t_min, t_max, t_min_next, base | 1 |
| 7 | cdd_double_sine | t_min, t_max, t_min_next, base | 1 |
| 8 | cdd_single_sine_horizontal | t_min, t_max, base, upper | 1 |
| 9 | cdd_single_sine_vertical | t_min, t_max, base, upper | 1 |
| 10 | cdd_double_sine_horizontal | t_min, t_max, t_min_next, base, upper | 1 |
| 11 | cdd_double_sine_vertical | t_min, t_max, t_min_next, base, upper | 1 |
| 12 | hdd_monthly_erbs | t_mean, sigma, base, days | 1 |
| 13 | cdd_monthly_erbs | t_mean, sigma, base, days | 1 |
| 14 | balance_point | t_set, gains, ua | 1 |
| 15 | degree_day_energy | ua, degree_days, efficiency | 1 |
| 16 | ua_from_energy | energy, degree_days, efficiency | 1 |
| 17 | rc1_time_constant | r, c | 1 |
| 18 | rc1_steady | r, t_out, q | 1 |
| 19 | rc1_step | r, c, dt, t0, t_out, q | 1 |
| 20 | rc1_heat_for_setpoint | r, c, dt, t0, t_out, t_set | 1 |
| 21 | sherman_grimsrud_flow | ela, dt, wind, c_stack, c_wind | 1 |
| 22 | enhanced_flow | c, n, dt, wind, c_stack, c_wind, shelter | 1 |
| 23 | air_changes_per_hour | flow, volume | 1 |
| 24 | stack_pressure | rho_out, g, height, t_in, t_out | 1 |
| 25 | wind_pressure | rho, cp, speed | 1 |
| 26 | power_law_flow | c, n, dp | 1 |
| 27 | leakage_area | c, n, dp_ref, rho, cd | 1 |
| 28 | superpose_flows | q_stack, q_wind, n, b | 1 |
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
