# Excel XLL

This page keeps the install and technical text of the XLL. The main page, with every function, is [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md).

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It is not published.
It is not signed and will never be code-signed (owner decision D55).
The build has no signing step or certificate placeholder.

## Which route

The Office.js add-in, where available, serves Excel on the web, Mac and Windows.
The XLL runs in Windows desktop Excel without a web server and is intended for
faster calculation on large sheets; no performance benchmark is claimed here.
Both routes use the same `ENERGYBASIC.<ID>` names: load only one route at a time.
The XLL binds the f64 C library; it does not implement the formulas again.

## Functions

These are all 36 registered plain UDFs. Arguments appear in call order. The C column
names the calculation called by the exported `xll_<function>` wrapper; see the
[C API guide](c-api.md) for validation and C output/detail arguments.

Units are caller-controlled and never converted. In the table, T means one
consistent temperature scale (for example °C), ΔT a temperature difference in K,
DD temperature-days, Q volume flow in m³/s, and 1 dimensionless. Example SI units
for RC models are resistance r in K/W, capacity c in J/K, heat q in W and time in s.
Coefficients must match the selected units; no handbook coefficient table is supplied.

| Excel name | Arguments (units) | C function | Result |
|---|---|---|---|
| `ENERGYBASIC.BALANCE_POINT` | t_set (T), gains (W), ua (W/K) | `rm_energybasic_balance_point` | T |
| `ENERGYBASIC.DEGREE_DAY_ENERGY` | ua (W/K), degree_days (DD), efficiency (1) | `rm_energybasic_degree_day_energy` | Wh |
| `ENERGYBASIC.UA_FROM_ENERGY` | energy (Wh), degree_days (DD), efficiency (1) | `rm_energybasic_ua_from_energy` | W/K |
| `ENERGYBASIC.HDD_MEAN` | t_min, t_max, base (T) | `rm_energybasic_hdd_mean` | DD |
| `ENERGYBASIC.AIR_CHANGES_PER_HOUR` | flow (Q), volume (m³) | `rm_energybasic_air_changes_per_hour` | h⁻¹ |
| `ENERGYBASIC.RC1_TIME_CONSTANT` | r (K/W), c (J/K) | `rm_energybasic_rc1_time_constant` | s |
| `ENERGYBASIC.CDD_MEAN` | t_min, t_max, base (T) | `rm_energybasic_cdd_mean` | DD |
| `ENERGYBASIC.HDD_MET_OFFICE` | t_min, t_max, base (T) | `rm_energybasic_hdd_met_office` | DD |
| `ENERGYBASIC.CDD_MET_OFFICE` | t_min, t_max, base (T) | `rm_energybasic_cdd_met_office` | DD |
| `ENERGYBASIC.WIND_PRESSURE` | rho (kg/m³), cp (1), speed (m/s) | `rm_energybasic_wind_pressure` | Pa |
| `ENERGYBASIC.POWER_LAW_FLOW` | c (Q/Paⁿ), n (1), dp (Pa) | `rm_energybasic_power_law_flow` | Signed Q |
| `ENERGYBASIC.RC1_STEADY` | r (K/W), t_out (T), q (W) | `rm_energybasic_rc1_steady` | T |
| `ENERGYBASIC.HDD_SINGLE_SINE` | t_min, t_max, base (T) | `rm_energybasic_hdd_single_sine` | DD |
| `ENERGYBASIC.CDD_SINGLE_SINE` | t_min, t_max, base (T) | `rm_energybasic_cdd_single_sine` | DD |
| `ENERGYBASIC.HDD_MONTHLY_ERBS` | t_mean, sigma, base (T), days (day) | `rm_energybasic_hdd_monthly_erbs` | DD |
| `ENERGYBASIC.CDD_MONTHLY_ERBS` | t_mean, sigma, base (T), days (day) | `rm_energybasic_cdd_monthly_erbs` | DD |
| `ENERGYBASIC.SUPERPOSE_FLOWS` | q_stack, q_wind (Q), n, b (1) | `rm_energybasic_superpose_flows` | Q |
| `ENERGYBASIC.HDD_DOUBLE_SINE` | t_min, t_max, t_min_next, base (T) | `rm_energybasic_hdd_double_sine` | DD |
| `ENERGYBASIC.CDD_DOUBLE_SINE` | t_min, t_max, t_min_next, base (T) | `rm_energybasic_cdd_double_sine` | DD |
| `ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL` | t_min, t_max, base, upper (T) | `rm_energybasic_cdd_single_sine_horizontal` | DD |
| `ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL` | t_min, t_max, base, upper (T) | `rm_energybasic_cdd_single_sine_vertical` | DD |
| `ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW` | ela (area), dt (ΔT), wind (m/s), c_stack (Q²/area²/K), c_wind (Q²/area²/(m/s)²) | `rm_energybasic_sherman_grimsrud_flow` | Q |
| `ENERGYBASIC.STACK_PRESSURE` | rho_out (kg/m³), g (m/s²), height (m), t_in, t_out (absolute K) | `rm_energybasic_stack_pressure` | Signed Pa |
| `ENERGYBASIC.LEAKAGE_AREA` | c (Q/Paⁿ), n (1), dp_ref (Pa), rho (kg/m³), cd (1) | `rm_energybasic_leakage_area` | m² |
| `ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL` | t_min, t_max, t_min_next, base, upper (T) | `rm_energybasic_cdd_double_sine_horizontal` | DD |
| `ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL` | t_min, t_max, t_min_next, base, upper (T) | `rm_energybasic_cdd_double_sine_vertical` | DD |
| `ENERGYBASIC.RC1_STEP` | r (K/W), c (J/K), dt (s), t0, t_out (T), q (W) | `rm_energybasic_rc1_step` | T |
| `ENERGYBASIC.RC1_HEAT_FOR_SETPOINT` | r (K/W), c (J/K), dt (s), t0, t_out, t_set (T) | `rm_energybasic_rc1_heat_for_setpoint` | W |
| `ENERGYBASIC.ACH_FROM_DECAY` | c0, c1, c_out, dt (units: see the function help) | `rm_energybasic_ach_from_decay` | number |
| `ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION` | rate, conc, c_out, volume (units: see the function help) | `rm_energybasic_ach_from_constant_injection` | number |
| `ENERGYBASIC.HDD_SINGLE_TRIANGLE` | t_min, t_max, base (units: see the function help) | `rm_energybasic_hdd_single_triangle` | number |
| `ENERGYBASIC.CDD_SINGLE_TRIANGLE` | t_min, t_max, base (units: see the function help) | `rm_energybasic_cdd_single_triangle` | number |
| `ENERGYBASIC.HDD_DOUBLE_TRIANGLE` | t_min, t_max, t_min_next, base (units: see the function help) | `rm_energybasic_hdd_double_triangle` | number |
| `ENERGYBASIC.CDD_DOUBLE_TRIANGLE` | t_min, t_max, t_min_next, base (units: see the function help) | `rm_energybasic_cdd_double_triangle` | number |
| `ENERGYBASIC.HDD_MONTHLY_HITCHIN` | t_mean, base, k, days (units: see the function help) | `rm_energybasic_hdd_monthly_hitchin` | number |
| `ENERGYBASIC.CDD_MONTHLY_HITCHIN` | t_mean, base, k, days (units: see the function help) | `rm_energybasic_cdd_monthly_hitchin` | number |
| `ENERGYBASIC.WIND_SPEED_POWER_LAW` | speed_ref, z_ref, z, alpha (units: see the function help) | `rm_energybasic_wind_speed_power_law` | number |
| `ENERGYBASIC.WIND_SPEED_LOG_LAW` | speed_ref, z_ref, z, z0 (units: see the function help) | `rm_energybasic_wind_speed_log_law` | number |
| `ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT` | rho, cp, speed_ref, z_ref, z, alpha (units: see the function help) | `rm_energybasic_wind_pressure_at_height` | number |
| `ENERGYBASIC.WIND_SPEED_SITE` | speed_met, z_met, alpha_met, delta_met, z, alpha, delta (units: see the function help) | `rm_energybasic_wind_speed_site` | number |
| `ENERGYBASIC.ENHANCED_FLOW` | c (Q/Paⁿ), n (1), dt (ΔT), wind (m/s), c_stack (Paⁿ/Kⁿ), c_wind (Paⁿ/(m/s)²ⁿ), shelter (1) | `rm_energybasic_enhanced_flow` | Q |
| `ENERGYBASIC.POWER_LAW_FIT` | dp (Pa range), q (Q range) | `rm_energybasic_power_law_fit` | Row: c (Q/Paⁿ), n (1), R² (1) |
| `ENERGYBASIC.TWO_NODE_STEADY` | net (five cells), t_out (T), q_air, q_mass (W) | `rm_energybasic_two_node_steady` | Row: air, mass (T) |
| `ENERGYBASIC.TWO_NODE_TIME_CONSTANTS` | net (five cells) | `rm_energybasic_two_node_time_constants` | Row: long, short (s) |
| `ENERGYBASIC.TWO_NODE_STEP` | net (five cells), dt (s), state (two T cells), t_out (T), q_air, q_mass (W) | `rm_energybasic_two_node_step` | Row: air, mass (T) |
| `ENERGYBASIC.HDD_HOURLY` | temps (hourly T range), base (T) | `rm_energybasic_hdd_hourly` | DD |
| `ENERGYBASIC.CDD_HOURLY` | temps (hourly T range), base (T) | `rm_energybasic_cdd_hourly` | DD |
| `ENERGYBASIC.DEGREE_DAY_SUM` | days (two-column T range), base (T), kind, method (enum numbers) | `rm_energybasic_degree_day_sum` | DD |
| `ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION` | rate (Q), conc, c_out (one unit), volume (Q·s) | `rm_energybasic_ach_from_constant_injection` | 1/h |
| `ENERGYBASIC.ACH_FROM_DECAY` | c0, c1, c_out (one unit), dt (s) | `rm_energybasic_ach_from_decay` | 1/h |
| `ENERGYBASIC.HDD_SINGLE_TRIANGLE` | t_min, t_max, base (T) | `rm_energybasic_hdd_single_triangle` | DD |
| `ENERGYBASIC.CDD_SINGLE_TRIANGLE` | t_min, t_max, base (T) | `rm_energybasic_cdd_single_triangle` | DD |
| `ENERGYBASIC.HDD_DOUBLE_TRIANGLE` | t_min, t_max, t_min_next, base (T) | `rm_energybasic_hdd_double_triangle` | DD |
| `ENERGYBASIC.CDD_DOUBLE_TRIANGLE` | t_min, t_max, t_min_next, base (T) | `rm_energybasic_cdd_double_triangle` | DD |
| `ENERGYBASIC.HDD_MONTHLY_HITCHIN` | t_mean, base (T), k (1), days (d) | `rm_energybasic_hdd_monthly_hitchin` | DD |
| `ENERGYBASIC.CDD_MONTHLY_HITCHIN` | t_mean, base (T), k (1), days (d) | `rm_energybasic_cdd_monthly_hitchin` | DD |
| `ENERGYBASIC.WIND_SPEED_POWER_LAW` | speed_ref (m/s), z_ref, z (m), alpha (1) | `rm_energybasic_wind_speed_power_law` | m/s |
| `ENERGYBASIC.WIND_SPEED_LOG_LAW` | speed_ref (m/s), z_ref, z, z0 (m) | `rm_energybasic_wind_speed_log_law` | m/s |
| `ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT` | rho (kg/m³), cp (1), speed_ref (m/s), z_ref, z (m), alpha (1) | `rm_energybasic_wind_pressure_at_height` | Pa |
| `ENERGYBASIC.WIND_SPEED_SITE` | speed_met (m/s), z_met (m), alpha_met (1), delta_met (m), z (m), alpha (1), delta (m) | `rm_energybasic_wind_speed_site` | m/s |
| `ENERGYBASIC.ACH_FROM_DECAY_SERIES` | times (s), conc (one unit), c_out (same unit) | `rm_energybasic_ach_from_decay_series` | 1/h |
| `ENERGYBASIC.BIN_ENERGY` | bin_temps (T), hours (h), ua (W/K), balance (T), efficiency (1) | `rm_energybasic_bin_energy` | Wh |
| `ENERGYBASIC.DEGREE_DAYS_FROM_BINS` | bin_temps (T), hours (h), base (T), kind | `rm_energybasic_degree_days_from_bins` | T-days |
| `ENERGYBASIC.DEGREE_DAY_REGRESSION` | t_mean (T), energy, base (T), kind | `rm_energybasic_degree_day_regression` | Row: intercept, slope, R squared |
| `ENERGYBASIC.VARIABLE_BASE_FIT` | t_mean (T), energy, kind, base_lo (T), base_hi (T), steps | `rm_energybasic_variable_base_fit` | Row: base, intercept, slope, R squared |
| `ENERGYBASIC.DEGREE_DAYS_HITCHIN_MONTHS` | months (two columns: mean T, days), base (T), k (1), kind | `rm_energybasic_degree_days_hitchin_months` | T-days |
| `ENERGYBASIC.NEUTRAL_LEVEL` | leaks (three columns: z m, c, n), rho_out (kg/m3), g (m/s2), t_in (K), t_out (K) | `rm_energybasic_neutral_level` | m |
| `ENERGYBASIC.STACK_FLOWS` | leaks (three columns: z m, c, n), rho_out (kg/m3), g (m/s2), t_in (K), t_out (K) | `rm_energybasic_stack_flows` | Column: total inflow, then signed opening flows (volume/s) |
| `ENERGYBASIC.RC1_SIMULATE` | r (K/W), c (J/K), dt (s), t0 (T), t_out (T range), q (W range) | `rm_energybasic_rc1_simulate` | Column: temperatures (T) |
| `ENERGYBASIC.RC1_HEAT_FOR_SETPOINTS` | r (K/W), c (J/K), dt (s), t0 (T), t_out (T range), t_set (T range) | `rm_energybasic_rc1_heat_for_setpoints` | Column: heat (W) |
| `ENERGYBASIC.TWO_NODE_SIMULATE` | net (five cells), dt (s), state (two T cells), t_out (T range), q_air, q_mass (W ranges) | `rm_energybasic_two_node_simulate` | Rows: air, mass (T) per step |
| `ENERGYBASIC.TEMPERATURE_BINS` | temps (T range), lowest (T), width (T), hours (h range) | `rm_energybasic_temperature_bins` | Column: updated hours per bin |
| `ENERGYBASIC.ISO13790_5R1C_STEP_CN` | building (six cells: h_ve, h_is, h_w, h_ms, h_em in W/K, c_m in J/K), dt (s), mass (T), input (five cells: t_sup, t_ext in T, phi_air, phi_surface, phi_mass in W) | `rm_energybasic_iso13790_5r1c_step_cn` | Row: mass_end, mass_mean, surface, air (T) |
| `ENERGYBASIC.ISO13790_5R1C_STEP_EXACT` | building (six cells), dt (s), mass (T), input (five cells) | `rm_energybasic_iso13790_5r1c_step_exact` | Row: mass_end, mass_mean, surface, air (T) |
| `ENERGYBASIC.ISO13790_5R1C_DEMAND_CN` | building (six cells), dt (s), mass (T), input (five cells), set_air (T) | `rm_energybasic_iso13790_5r1c_demand_cn` | W |
| `ENERGYBASIC.ISO13790_GAIN_SPLIT` | phi_int, phi_sol (W), air_fraction (1), a_m, a_t (m2), h_w (W/K), h_surface (W/(m2 K)) | `rm_energybasic_iso13790_gain_split` | Row: air, surface, mass gains (W) |
| `ENERGYBASIC.RC_NETWORK_STEADY` | capacitance (n cells, J/K), g_out (n cells, W/K), g (n by n, W/K), t_out (T), heat (n cells, W) | `rm_energybasic_rc_network_steady` | Row: node temperatures (T) |
| `ENERGYBASIC.RC_NETWORK_TIME_CONSTANTS` | capacitance (n cells), g_out (n cells), g (n by n) | `rm_energybasic_rc_network_time_constants` | Row: time constants (s) |
| `ENERGYBASIC.RC_NETWORK_STEP_CN` | capacitance, g_out, g, dt (s), state (n cells, T), t_out (T), heat (n cells, W) | `rm_energybasic_rc_network_step_cn` | Row: node temperatures (T) |
| `ENERGYBASIC.RC_NETWORK_STEP_EXACT` | capacitance, g_out, g, dt (s), state (n cells, T), t_out (T), heat (n cells, W) | `rm_energybasic_rc_network_step_exact` | Row: node temperatures (T) |

`kind`: 0 = heating, 1 = cooling. `method`: 0 = mean, 1 = Met Office,
2 = single sine. Other numbers, including fractional selectors, are rejected.
`t_min_next` is the next day's minimum; `upper` is the upper temperature cutoff.

Ranges contain numeric cells only and are read in row order. `days` has one
minimum/maximum pair per row. The fit takes matching pressure and flow ranges.
`net` has five values in order: c_air, c_mass (J/K), g_air_out, g_air_mass,
g_mass_out (W/K). Set g_mass_out to zero for a 2R2C network. `state` has air,
mass temperatures in that order. Multi-value results occupy one horizontal row, except the series results (`RC1_SIMULATE`, `RC1_HEAT_FOR_SETPOINTS`, `TEMPERATURE_BINS`, `STACK_FLOWS`), which occupy one column, and `TWO_NODE_SIMULATE`, which has one row per step. A one-value result is a plain number. A result of more than 4096 cells gives #VALUE!.
An RC network has 1 to 8 nodes: `capacitance` and `g_out` have n cells and `g` has n by n cells, symmetric with a zero diagonal. `building` has six cells and `input` five cells, in the order of the table. Series ranges have equal nonzero lengths. A wrong range size, a text cell or an invalid number gives #NUM!. The 5R1C and network functions are in the Excel add-in under the names `FIVE_R1C_*` and `RC_NETWORK_*`.

## Range functions added

The XLL has 21 more functions that take ranges: `ACH_FROM_DECAY_SERIES`, `BIN_ENERGY`, `DEGREE_DAYS_FROM_BINS`, `DEGREE_DAY_REGRESSION`, `VARIABLE_BASE_FIT`, `DEGREE_DAYS_HITCHIN_MONTHS`, `NEUTRAL_LEVEL`, `STACK_FLOWS`, `RC1_SIMULATE`, `RC1_HEAT_FOR_SETPOINTS`, `TWO_NODE_SIMULATE`, `TEMPERATURE_BINS`, `ISO13790_5R1C_STEP_CN`, `ISO13790_5R1C_STEP_EXACT`, `ISO13790_5R1C_DEMAND_CN`, `ISO13790_GAIN_SPLIT`, `RC_NETWORK_STEADY`, `RC_NETWORK_TIME_CONSTANTS`, `RC_NETWORK_STEP_CN` and `RC_NETWORK_STEP_EXACT`. Units are in the function table. A range that has a text cell, a wrong size or an invalid number gives `#NUM!`, as does any input that the C function rejects. Excel cannot pass a callback across the C call, so none is used. An RC network has at most 8 nodes. The harness replays every row of the reference files for these functions and compares the result bits with the C library. It also tests one invalid input for each function that the reference rows do not reject. Example, with the real output of the C function behind it:

```text
=ENERGYBASIC.DEGREE_DAYS_FROM_BINS({10;20},{24;24},18,0)
8
=ENERGYBASIC.TEMPERATURE_BINS({-1;1;9},0,1,{0;0})
{1;2}   (a column)
=ENERGYBASIC.RC_NETWORK_STEADY({1000000;2000000},{10;0},{0,5;5,0},0,{100;0})
{10,10}   (a row)
=ENERGYBASIC.RC_NETWORK_STEADY({-1;2000000},{10;0},{0,5;5,0},0,{100;0})
#NUM!
```

## Uncertainty

The functions above are the plain calls and do not change. Beside each function that takes numbers there is a function with `_U` at the end of its name. The name is different because a cell holds one number. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is a row of three cells: value, std_dev and note. The value has the same bits as the plain call. The note cell is empty, or it has the text `near_limit: <input>`. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A refused call, such as a negative standard deviation, shows `#NUM!`. An XLL error cell cannot hold text, so the reason is not shown; use the Office add-in when the hover text is needed. See the section Uncertainty of the [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) page for a plain and an uncertain formula side by side. Existing formulas do not change.

The plain and the uncertain call, with a standard deviation of 0.5 on each input:

```text
=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)
4.125
=ENERGYBASIC.HDD_MET_OFFICE_U(5,20,15.5,0.5,0.5,0.5)
4.125   0.467707173347   (empty note)
```

These are the 42 registered `_U` UDFs. The C column names the propagating calculation.

| Excel name | Arguments | C function | Result |
|---|---|---|---|
| `ENERGYBASIC.BALANCE_POINT_U` | t_set, gains, ua, then t_set_sd, gains_sd, ua_sd | `rm_energybasic_balance_point_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.DEGREE_DAY_ENERGY_U` | ua, degree_days, efficiency, then ua_sd, degree_days_sd, efficiency_sd | `rm_energybasic_degree_day_energy_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.UA_FROM_ENERGY_U` | energy, degree_days, efficiency, then energy_sd, degree_days_sd, efficiency_sd | `rm_energybasic_ua_from_energy_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_MEAN_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_hdd_mean_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_MEAN_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_cdd_mean_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_MET_OFFICE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_hdd_met_office_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_MET_OFFICE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_cdd_met_office_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW_U` | ela, dt, wind, c_stack, c_wind, then ela_sd, dt_sd, wind_sd, c_stack_sd, c_wind_sd | `rm_energybasic_sherman_grimsrud_flow_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.ENHANCED_FLOW_U` | c, n, dt, wind, c_stack, c_wind, shelter, then c_sd, n_sd, dt_sd, wind_sd, c_stack_sd, c_wind_sd, shelter_sd | `rm_energybasic_enhanced_flow_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.AIR_CHANGES_PER_HOUR_U` | flow, volume, then flow_sd, volume_sd | `rm_energybasic_air_changes_per_hour_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_MONTHLY_ERBS_U` | t_mean, sigma, base, days, then t_mean_sd, sigma_sd, base_sd, days_sd | `rm_energybasic_hdd_monthly_erbs_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_MONTHLY_ERBS_U` | t_mean, sigma, base, days, then t_mean_sd, sigma_sd, base_sd, days_sd | `rm_energybasic_cdd_monthly_erbs_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.STACK_PRESSURE_U` | rho_out, g, height, t_in, t_out, then rho_out_sd, g_sd, height_sd, t_in_sd, t_out_sd | `rm_energybasic_stack_pressure_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.WIND_PRESSURE_U` | rho, cp, speed, then rho_sd, cp_sd, speed_sd | `rm_energybasic_wind_pressure_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.POWER_LAW_FLOW_U` | c, n, dp, then c_sd, n_sd, dp_sd | `rm_energybasic_power_law_flow_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.LEAKAGE_AREA_U` | c, n, dp_ref, rho, cd, then c_sd, n_sd, dp_ref_sd, rho_sd, cd_sd | `rm_energybasic_leakage_area_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.SUPERPOSE_FLOWS_U` | q_stack, q_wind, n, b, then q_stack_sd, q_wind_sd, n_sd, b_sd | `rm_energybasic_superpose_flows_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.RC1_TIME_CONSTANT_U` | r, c, then r_sd, c_sd | `rm_energybasic_rc1_time_constant_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.RC1_STEADY_U` | r, t_out, q, then r_sd, t_out_sd, q_sd | `rm_energybasic_rc1_steady_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.RC1_STEP_U` | r, c, dt, t0, t_out, q, then r_sd, c_sd, dt_sd, t0_sd, t_out_sd, q_sd | `rm_energybasic_rc1_step_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.RC1_HEAT_FOR_SETPOINT_U` | r, c, dt, t0, t_out, t_set, then r_sd, c_sd, dt_sd, t0_sd, t_out_sd, t_set_sd | `rm_energybasic_rc1_heat_for_setpoint_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_SINGLE_SINE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_hdd_single_sine_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_SINGLE_SINE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_cdd_single_sine_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_DOUBLE_SINE_U` | t_min, t_max, t_min_next, base, then t_min_sd, t_max_sd, t_min_next_sd, base_sd | `rm_energybasic_hdd_double_sine_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_DOUBLE_SINE_U` | t_min, t_max, t_min_next, base, then t_min_sd, t_max_sd, t_min_next_sd, base_sd | `rm_energybasic_cdd_double_sine_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL_U` | t_min, t_max, base, upper, then t_min_sd, t_max_sd, base_sd, upper_sd | `rm_energybasic_cdd_single_sine_horizontal_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL_U` | t_min, t_max, base, upper, then t_min_sd, t_max_sd, base_sd, upper_sd | `rm_energybasic_cdd_single_sine_vertical_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL_U` | t_min, t_max, t_min_next, base, upper, then t_min_sd, t_max_sd, t_min_next_sd, base_sd, upper_sd | `rm_energybasic_cdd_double_sine_horizontal_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL_U` | t_min, t_max, t_min_next, base, upper, then t_min_sd, t_max_sd, t_min_next_sd, base_sd, upper_sd | `rm_energybasic_cdd_double_sine_vertical_propagate` | Row: value, std_dev, note |
<<<<<<< HEAD
=======
| `ENERGYBASIC.ACH_FROM_DECAY_U` | c0, c1, c_out, dt, then c0_sd, c1_sd, c_out_sd, dt_sd | `rm_energybasic_ach_from_decay_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION_U` | rate, conc, c_out, volume, then rate_sd, conc_sd, c_out_sd, volume_sd | `rm_energybasic_ach_from_constant_injection_propagate` | Row: value, std_dev, note |
>>>>>>> origin/dev-003
| `ENERGYBASIC.HDD_SINGLE_TRIANGLE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_hdd_single_triangle_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_SINGLE_TRIANGLE_U` | t_min, t_max, base, then t_min_sd, t_max_sd, base_sd | `rm_energybasic_cdd_single_triangle_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.HDD_DOUBLE_TRIANGLE_U` | t_min, t_max, t_min_next, base, then t_min_sd, t_max_sd, t_min_next_sd, base_sd | `rm_energybasic_hdd_double_triangle_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_DOUBLE_TRIANGLE_U` | t_min, t_max, t_min_next, base, then t_min_sd, t_max_sd, t_min_next_sd, base_sd | `rm_energybasic_cdd_double_triangle_propagate` | Row: value, std_dev, note |
<<<<<<< HEAD
| `ENERGYBASIC.ACH_FROM_DECAY_U` | c0, c1, c_out, dt, then c0_sd, c1_sd, c_out_sd, dt_sd | `rm_energybasic_ach_from_decay_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION_U` | rate, conc, c_out, volume, then rate_sd, conc_sd, c_out_sd, volume_sd | `rm_energybasic_ach_from_constant_injection_propagate` | Row: value, std_dev, note |
=======
>>>>>>> origin/dev-003
| `ENERGYBASIC.HDD_MONTHLY_HITCHIN_U` | t_mean, base, k, days, then t_mean_sd, base_sd, k_sd, days_sd | `rm_energybasic_hdd_monthly_hitchin_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.CDD_MONTHLY_HITCHIN_U` | t_mean, base, k, days, then t_mean_sd, base_sd, k_sd, days_sd | `rm_energybasic_cdd_monthly_hitchin_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.WIND_SPEED_POWER_LAW_U` | speed_ref, z_ref, z, alpha, then speed_ref_sd, z_ref_sd, z_sd, alpha_sd | `rm_energybasic_wind_speed_power_law_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.WIND_SPEED_LOG_LAW_U` | speed_ref, z_ref, z, z0, then speed_ref_sd, z_ref_sd, z_sd, z0_sd | `rm_energybasic_wind_speed_log_law_propagate` | Row: value, std_dev, note |
<<<<<<< HEAD
| `ENERGYBASIC.WIND_SPEED_SITE_U` | speed_met, z_met, alpha_met, delta_met, z, alpha, delta, then speed_met_sd, z_met_sd, alpha_met_sd, delta_met_sd, z_sd, alpha_sd, delta_sd | `rm_energybasic_wind_speed_site_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT_U` | rho, cp, speed_ref, z_ref, z, alpha, then rho_sd, cp_sd, speed_ref_sd, z_ref_sd, z_sd, alpha_sd | `rm_energybasic_wind_pressure_at_height_propagate` | Row: value, std_dev, note |
=======
| `ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT_U` | rho, cp, speed_ref, z_ref, z, alpha, then rho_sd, cp_sd, speed_ref_sd, z_ref_sd, z_sd, alpha_sd | `rm_energybasic_wind_pressure_at_height_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.WIND_SPEED_SITE_U` | speed_met, z_met, alpha_met, delta_met, z, alpha, delta, then speed_met_sd, z_met_sd, alpha_met_sd, delta_met_sd, z_sd, alpha_sd, delta_sd | `rm_energybasic_wind_speed_site_propagate` | Row: value, std_dev, note |
| `ENERGYBASIC.ISO13790_GAIN_SPLIT_U` | phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface, then phi_int_sd, phi_sol_sd, air_fraction_sd, a_m_sd, a_t_sd, h_w_sd, h_surface_sd | `rm_energybasic_iso13790_gain_split_propagate` | Three rows, one for each output: value, std_dev, note |

New `_U` forms (triangle degree days, Hitchin monthly degree days, wind speed and pressure at height, tracer air change rate, and the gain split with three rows). A plain call, then the call with uncertainty:

```
=ENERGYBASIC.HDD_SINGLE_TRIANGLE(5,15,12)
=ENERGYBASIC.HDD_SINGLE_TRIANGLE_U(5,15,12,0.5,0.5,0.5)
=ENERGYBASIC.WIND_SPEED_POWER_LAW(4,10,30,0.2)
=ENERGYBASIC.WIND_SPEED_POWER_LAW_U(4,10,30,0.2,0.2,0,0,0.02)
```

`tools/check_xll_uncertain.py` runs in the gate. It fails when a function with an uncertainty form in the C header has no `_U` function in `excel-xll/`.
>>>>>>> origin/dev-003

## Errors

Core invalid input and no finite result map to `#NUM!`, including reversed daily
extrema, invalid selectors, malformed ranges and disconnected thermal networks.
Other C library failures map to `#VALUE!`. Excel can also reject an argument
before calling the UDF. The XLL returns worksheet errors rather than C detail
structs; consult the C API guide for the underlying input domains.

## Build

From the repository root run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`) and the installed Rust
`x86_64-pc-windows-gnu` target. Wine enables execution of the test harness on Linux.
The gate builds the static C library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-energy-basic-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-energy-basic-capi --lib --crate-type staticlib -- --print native-static-libs
```

It uses the reported native libraries when linking `excel-xll/src/xll.c` as a
shared library (`-static-libgcc -shared`) and `excel-xll/tests/harness.c` as an
executable. The outputs are `target/xll/ricemath_energybasic.xll` and
`target/xll/harness.exe`. No Excel installation or SDK is needed to build.
A gate that skips a missing tool does not prove that tool's check passed.

## Install and unblock (owner steps)

1. Build the XLL, or obtain the owner's build, and copy it to a trusted folder
   that you control on the Windows computer running 64-bit Excel.
2. For a downloaded file, right-click `ricemath_energybasic.xll`, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK** before
   adding it to Excel. If Unblock is absent, Windows has no unblock option for
   that file. If it came in an archive, unblock the archive before extracting,
   or unblock the extracted XLL.
3. In Excel select **File > Options > Add-ins**. Select **Excel Add-ins** in
   Manage, then **Go > Browse**, select the XLL and enable its checkbox.
4. Load only one ENERGYBASIC add-in route. Enter a formula from the example
   below to check that the functions are available.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. Follow the organization's add-in policy; unblocking a file
does not override that policy. There is no certificate to install or signing
step to perform. These installation actions belong to the owner, not the gate.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own minimal interface
text for the publicly described Excel C API, under the repository's
MIT OR Apache-2.0 licence. It is not a redistributed Microsoft SDK header.
No Microsoft SDK file is in the tree or fetched by the build. The declarations
cover only the types and callback constants used here; they are not a full SDK.
Their layout is pinned by compile-time checks: 8-byte pointers, 2-byte XCHAR,
32-byte XLOPER12, and xltype at offset 24. The harness also checks registration
signatures and lifecycle callbacks against these declarations. These checks
are not a claim of testing in every Excel version.

## Lint and tests

The cross build uses C11, `-O2`, and these GCC diagnostics as errors:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

The gate runs clang-tidy with `excel-xll/.clang-tidy` and the Windows GNU target,
and cppcheck with `--platform=win64`, `--std=c11`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Both check the XLL and harness; the harness includes
`replay.h` and `docs.h` so they are checked without another gate step.
An exception must use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The gate creates the reference result stream through the Rust fixture runner,
then runs the harness from the repository root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_energybasic.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml`. The harness checks registration, lifecycle, worksheet
errors and fixture replay, then requires exactly one table row for every
registered Excel name and compares the example below with actual exported-UDF
results. A mismatch reports the first differing line and exits unsuccessfully.
The complete gate must exit zero with `GATE GREEN` as its last line.

## Example

Enter these formulas with a leading `=` in Excel. They exercise daily, balance
and power-law modules, then an invalid daily input. Numeric results below use
12 significant digits (`%.12g`); trailing zeros are omitted. These are checked
example results, not hand-authored fixture data.

<!-- expected output of the XLL harness example -->
```text
ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5) = 4.125
ENERGYBASIC.BALANCE_POINT(20,300,100) = 17
ENERGYBASIC.WIND_PRESSURE(1.2,0.6,5) = 9
ENERGYBASIC.HDD_MET_OFFICE(20,5,15.5) = #NUM!
```
