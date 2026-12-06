# Excel Office.js add-in

Compute degree days, energy, infiltration and RC models through the [Rust library](../src/lib.rs) and [wasm](wasm.md).

## Status

Nothing is published (AppSource or npm). The native [Excel XLL chain](excel-xll.md) follows Office.js parts 1–5.

## Functions

Every name below has the prefix `ENERGYBASIC.` in Excel, for example `=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)`.
Computation uses **double precision only** (JavaScript numbers and Rust `f64`); there is no worksheet `f32` selector.

Use consistent units; no conversion is automatic. Temperatures and bases share a scale;
degree days are °C·day or °F·day. RC SI units are K/W, J/K, W, s and °C or K.
Stack temperatures, including `STACK_PRESSURE`'s `t_out`, must be finite positive K.
Caller-supplied flow, stack, wind, shelter and discharge coefficients must match their input units.

Arguments follow worksheet order; numeric inputs must be finite. Ranges flatten row by row.
Daily rows are `[minimum, maximum]`; openings are `[z, c, n]`, with at least one positive coefficient.
`net` is `[c_air, c_mass, g_air_out, g_air_mass, g_mass_out]`; `state` is exactly `[air, mass]`.
Simulation inputs and paired bin temperature/hour ranges need equal nonempty lengths.

| Excel name (id after namespace) | Arguments with units and ranges | Rust function |
|---|---|---|
| `ENERGYBASIC.BALANCE_POINT` | `t_set`: Set temperature, finite, in the chosen temperature unit.<br>`gains`: Mean gains, finite, in power units (for example W).<br>`ua`: Heat loss coefficient, finite and greater than zero, in power per degree. | [`balance::balance_point`](../src/balance.rs) |
| `ENERGYBASIC.DEGREE_DAY_ENERGY` | `ua`: Heat loss coefficient, finite and at least zero, in power per degree.<br>`degree_days`: Degree days, finite and at least zero, in the temperature unit of ua.<br>`efficiency`: Dimensionless efficiency, finite and greater than zero; may exceed one. | [`balance::degree_day_energy`](../src/balance.rs) |
| `ENERGYBASIC.UA_FROM_ENERGY` | `energy`: Energy, finite and at least zero, in power units times hours (for example Wh).<br>`degree_days`: Degree days, finite and greater than zero, for the same period as energy.<br>`efficiency`: Dimensionless efficiency, finite and greater than zero; may exceed one. | [`balance::ua_from_energy`](../src/balance.rs) |
| `ENERGYBASIC.HDD_SINGLE_TRIANGLE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same temperature unit.<br>`base`: Heating base, finite, in the same temperature unit. | [`daily::hdd_single_triangle`](../src/daily.rs) |
| `ENERGYBASIC.CDD_SINGLE_TRIANGLE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::cdd_single_triangle`](../src/daily.rs) |
| `ENERGYBASIC.HDD_DOUBLE_TRIANGLE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`t_min_next`: Next minimum, finite and at most t_max, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::hdd_double_triangle`](../src/daily.rs) |
| `ENERGYBASIC.CDD_DOUBLE_TRIANGLE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`t_min_next`: Next minimum, finite and at most t_max, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::cdd_double_triangle`](../src/daily.rs) |
| `ENERGYBASIC.HDD_MEAN` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::hdd_mean`](../src/daily.rs) |
| `ENERGYBASIC.CDD_MEAN` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::cdd_mean`](../src/daily.rs) |
| `ENERGYBASIC.HDD_MET_OFFICE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::hdd_met_office`](../src/daily.rs) |
| `ENERGYBASIC.CDD_MET_OFFICE` | `t_min`: Daily minimum, finite, in the chosen temperature unit.<br>`t_max`: Daily maximum, finite and at least t_min, in the same unit.<br>`base`: Base temperature, finite, in the same unit. | [`daily::cdd_met_office`](../src/daily.rs) |
| `ENERGYBASIC.HDD_MONTHLY_ERBS` | `t_mean`: Monthly mean, finite, in the chosen temperature unit.<br>`sigma`: Daily-mean standard deviation, finite and positive, in the same unit.<br>`base`: Base temperature, finite, in the same unit.<br>`days`: Month length in days, finite and positive; a real number. | [`monthly::hdd_monthly_erbs`](../src/monthly.rs) |
| `ENERGYBASIC.CDD_MONTHLY_ERBS` | `t_mean`: Monthly mean, finite, in the chosen temperature unit.<br>`sigma`: Daily-mean standard deviation, finite and positive, in the same unit.<br>`base`: Base temperature, finite, in the same unit.<br>`days`: Month length in days, finite and positive; a real number. | [`monthly::cdd_monthly_erbs`](../src/monthly.rs) |
| `ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW` | `ela`: Leakage area, finite and nonnegative; units match the coefficients.<br>`dt`: Temperature difference, finite, either sign; units match the coefficients.<br>`wind`: Wind speed, finite and nonnegative; units match the coefficients.<br>`c_stack`: Stack coefficient, finite and nonnegative; caller supplies consistent units.<br>`c_wind`: Wind coefficient, finite and nonnegative; caller supplies consistent units. | [`infiltration::sherman_grimsrud_flow`](../src/infiltration.rs) |
| `ENERGYBASIC.AIR_CHANGES_PER_HOUR` | `flow`: Volume flow per second, finite and nonnegative.<br>`volume`: Volume in the same volume unit, finite and positive. | [`infiltration::air_changes_per_hour`](../src/infiltration.rs) |
| `ENERGYBASIC.WIND_PRESSURE` | `rho`: Density, finite and positive (for example kg/m^3).<br>`cp`: Dimensionless pressure coefficient, finite, either sign.<br>`speed`: Wind speed, finite and nonnegative (for example m/s). | [`power_law::wind_pressure`](../src/power_law.rs) |
| `ENERGYBASIC.POWER_LAW_FLOW` | `c`: Flow coefficient, finite and nonnegative; volume/time per pressure^n.<br>`n`: Dimensionless exponent, finite, greater than zero and at most one.<br>`dp`: Pressure difference, finite, either sign; units match c. | [`power_law::power_law_flow`](../src/power_law.rs) |
| `ENERGYBASIC.POWER_LAW_FIT` | `dp`: Pressure range, read row by row; at least two finite positive values (for example Pa).<br>`q`: Flow range, read row by row; same length, finite positive values (for example m^3/s). | [`fit::power_law_fit`](../src/fit.rs) |
| `ENERGYBASIC.LEAKAGE_AREA` | `c`: Flow coefficient, finite and nonnegative, in volume/time/pressure^n.<br>`n`: Dimensionless exponent, finite, greater than zero and at most one.<br>`dp_ref`: Reference pressure, finite and positive, in Pa.<br>`rho`: Density, finite and positive, in kg/m^3.<br>`cd`: Discharge coefficient, finite and positive, dimensionless. | [`power_law::leakage_area`](../src/power_law.rs) |
| `ENERGYBASIC.SUPERPOSE_FLOWS` | `q_stack`: Stack flow magnitude, finite and nonnegative, in volume/time.<br>`q_wind`: Wind flow magnitude, finite and nonnegative, in volume/time.<br>`n`: Dimensionless exponent, finite, greater than zero and at most one.<br>`b`: Interaction factor, finite, dimensionless. | [`power_law::superpose_flows`](../src/power_law.rs) |
| `ENERGYBASIC.NEUTRAL_LEVEL` | `leaks`: Nonempty rows [z, c, n]: finite height, nonnegative coefficient, exponent in (0,1].<br>`rho_out`: Outside density, finite and positive, in kg/m^3.<br>`g`: Gravity, finite and positive, in m/s^2.<br>`t_in`: Inside absolute temperature, finite and positive, in K.<br>`t_out`: Outside absolute temperature, finite and positive, in K. | [`power_law::neutral_level`](../src/power_law.rs) |
| `ENERGYBASIC.STACK_FLOWS` | `leaks`: Nonempty rows [z, c, n]: finite height, nonnegative coefficient, exponent in (0,1].<br>`rho_out`: Outside density, finite and positive, in kg/m^3.<br>`g`: Gravity, finite and positive, in m/s^2.<br>`t_in`: Inside absolute temperature, finite and positive, in K.<br>`t_out`: Outside absolute temperature, finite and positive, in K. | [`power_law::stack_flows`](../src/power_law.rs) |
| `ENERGYBASIC.RC1_TIME_CONSTANT` | `r`: Resistance, finite and positive, in K/W.<br>`c`: Capacity, finite and positive, in J/K. | [`rc1::rc1_time_constant`](../src/rc1.rs) |
| `ENERGYBASIC.RC1_STEADY` | `r`: Resistance, finite and positive, in K/W.<br>`t_out`: Outside temperature, finite, in degrees.<br>`q`: Heat input, finite, in W. | [`rc1::rc1_steady`](../src/rc1.rs) |
| `ENERGYBASIC.RC1_STEP` | `r`: Resistance, finite and positive, in K/W.<br>`c`: Capacity, finite and positive, in J/K.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`t0`: Initial temperature, finite, in degrees.<br>`t_out`: Outside temperature, finite, in degrees.<br>`q`: Heat input, finite, in W. | [`rc1::rc1_step`](../src/rc1.rs) |
| `ENERGYBASIC.RC1_HEAT_FOR_SETPOINT` | `r`: Resistance, finite and positive, in K/W.<br>`c`: Capacity, finite and positive, in J/K.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`t0`: Initial temperature, finite, in degrees.<br>`t_out`: Outside temperature, finite, in degrees.<br>`t_set`: Set temperature, finite, in degrees. | [`rc1::rc1_heat_for_setpoint`](../src/rc1.rs) |
| `ENERGYBASIC.RC1_SIMULATE` | `r`: Resistance, finite and positive, in K/W.<br>`c`: Capacity, finite and positive, in J/K.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`t0`: Initial temperature, finite, in degrees.<br>`t_out`: Outside temperature, finite, in degrees. Range read row by row.<br>`q`: Heat input, finite, in W. Range read row by row. | [`rc1::rc1_simulate`](../src/rc1.rs) |
| `ENERGYBASIC.RC1_HEAT_FOR_SETPOINTS` | `r`: Resistance, finite and positive, in K/W.<br>`c`: Capacity, finite and positive, in J/K.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`t0`: Initial temperature, finite, in degrees.<br>`t_out`: Outside temperature, finite, in degrees. Range read row by row.<br>`t_set`: Set temperature, finite, in degrees. Range read row by row. | [`rc1::rc1_heat_for_setpoints`](../src/rc1.rs) |
| `ENERGYBASIC.TWO_NODE_STEADY` | `net`: Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.<br>`t_out`: Outside temperature, finite, in degrees.<br>`q_air`: Air heat input, finite, in W.<br>`q_mass`: Mass heat input, finite, in W. | [`rc2::two_node_steady`](../src/rc2.rs) |
| `ENERGYBASIC.TWO_NODE_TIME_CONSTANTS` | `net`: Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite. | [`rc2::two_node_time_constants`](../src/rc2.rs) |
| `ENERGYBASIC.TWO_NODE_STEP` | `net`: Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`state`: One pair [air, mass], finite temperatures in degrees.<br>`t_out`: Outside temperature, finite, in degrees.<br>`q_air`: Air heat input, finite, in W.<br>`q_mass`: Mass heat input, finite, in W. | [`rc2::two_node_step`](../src/rc2.rs) |
| `ENERGYBASIC.TWO_NODE_SIMULATE` | `net`: Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.<br>`dt`: Time step, finite and nonnegative (positive for setpoints), in s.<br>`state`: One pair [air, mass], finite temperatures in degrees.<br>`t_out`: Outside temperature, finite, in degrees. Range read row by row.<br>`q_air`: Air heat input, finite, in W. Range read row by row.<br>`q_mass`: Mass heat input, finite, in W. Range read row by row. | [`rc2::two_node_simulate`](../src/rc2.rs) |
| `ENERGYBASIC.HDD_SINGLE_SINE` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`base`: Base temperature, finite, in degrees. | [`sine::hdd_single_sine`](../src/sine.rs) |
| `ENERGYBASIC.CDD_SINGLE_SINE` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`base`: Base temperature, finite, in degrees. | [`sine::cdd_single_sine`](../src/sine.rs) |
| `ENERGYBASIC.HDD_DOUBLE_SINE` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`t_min_next`: Next minimum, finite and at most t_max, in degrees.<br>`base`: Base temperature, finite, in degrees. | [`sine::hdd_double_sine`](../src/sine.rs) |
| `ENERGYBASIC.CDD_DOUBLE_SINE` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`t_min_next`: Next minimum, finite and at most t_max, in degrees.<br>`base`: Base temperature, finite, in degrees. | [`sine::cdd_double_sine`](../src/sine.rs) |
| `ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`upper`: Upper cutoff, finite and greater than base, in degrees. | [`sine::cdd_single_sine_horizontal`](../src/sine.rs) |
| `ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`upper`: Upper cutoff, finite and greater than base, in degrees. | [`sine::cdd_single_sine_vertical`](../src/sine.rs) |
| `ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`t_min_next`: Next minimum, finite and at most t_max, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`upper`: Upper cutoff, finite and greater than base, in degrees. | [`sine::cdd_double_sine_horizontal`](../src/sine.rs) |
| `ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL` | `t_min`: Minimum, finite, in degrees.<br>`t_max`: Maximum, finite and at least t_min, in degrees.<br>`t_min_next`: Next minimum, finite and at most t_max, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`upper`: Upper cutoff, finite and greater than base, in degrees. | [`sine::cdd_double_sine_vertical`](../src/sine.rs) |
| `ENERGYBASIC.HDD_HOURLY` | `temps`: Nonempty finite hourly temperature range in degrees, read row by row.<br>`base`: Base temperature, finite, in degrees. | [`series::hdd_hourly`](../src/series.rs) |
| `ENERGYBASIC.CDD_HOURLY` | `temps`: Nonempty finite hourly temperature range in degrees, read row by row.<br>`base`: Base temperature, finite, in degrees. | [`series::cdd_hourly`](../src/series.rs) |
| `ENERGYBASIC.DEGREE_DAY_SUM` | `days`: Nonempty rows [minimum, maximum], finite degrees with maximum at least minimum.<br>`base`: Base temperature, finite, in degrees.<br>`kind`: Kind code: 0 heating, 1 cooling; finite whole number.<br>`method`: Method code: 0 mean, 1 Met Office, 2 single sine; finite whole number. | [`series::degree_day_sum`](../src/series.rs) |
| `ENERGYBASIC.TEMPERATURE_BINS` | `temps`: Nonempty finite hourly temperature range in degrees, read row by row.<br>`lowest`: Lowest bin edge, finite, in degrees.<br>`width`: Bin width, finite and positive, in degrees.<br>`hours`: Nonempty finite nonnegative hour range, read row by row; bins retain existing counts. | [`series::temperature_bins`](../src/series.rs) |
| `ENERGYBASIC.DEGREE_DAYS_FROM_BINS` | `bin_temps`: Nonempty finite representative bin temperatures in degrees, same length as hours.<br>`hours`: Nonempty finite nonnegative hour range, read row by row; bins retain existing counts.<br>`base`: Base temperature, finite, in degrees.<br>`kind`: Kind code: 0 heating, 1 cooling; finite whole number. | [`series::degree_days_from_bins`](../src/series.rs) |
| `ENERGYBASIC.BIN_ENERGY` | `bin_temps`: Nonempty finite representative bin temperatures in degrees, same length as hours.<br>`hours`: Nonempty finite nonnegative hour range, read row by row; bins retain existing counts.<br>`ua`: Heat loss coefficient, finite and nonnegative, in W/K.<br>`balance`: Balance temperature, finite, in degrees.<br>`efficiency`: Efficiency, finite and positive, dimensionless. | [`series::bin_energy`](../src/series.rs) |
| `ENERGYBASIC.ENHANCED_FLOW` | `c`: Flow coefficient, finite and nonnegative, in volume/time/pressure^n.<br>`n`: Dimensionless exponent, finite, greater than zero and at most one.<br>`dt`: Temperature difference, finite, either sign, in coefficient units.<br>`wind`: Wind speed, finite and nonnegative, in coefficient units.<br>`c_stack`: Stack coefficient, finite and nonnegative, in consistent units.<br>`c_wind`: Wind coefficient, finite and nonnegative, in consistent units.<br>`shelter`: Shelter factor, finite and nonnegative, dimensionless. | [`infiltration::enhanced_flow`](../src/infiltration.rs) |
| `ENERGYBASIC.STACK_PRESSURE` | `rho_out`: Outside density, finite and positive, in kg/m^3.<br>`g`: Gravity, finite and positive, in m/s^2.<br>`height`: Height above neutral level, finite, in m.<br>`t_in`: Inside absolute temperature, finite and positive, in K.<br>`t_out`: Outside absolute temperature, finite and positive, in K. | [`power_law::stack_pressure`](../src/power_law.rs) |
| `ENERGYBASIC.HDD_MONTHLY_HITCHIN` | `t_mean`: Monthly mean, finite, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`k`: Hitchin coefficient, finite and positive, in inverse degrees.<br>`days`: Month length, finite and positive, in days. | [`hitchin::hdd_monthly_hitchin`](../src/hitchin.rs) |
| `ENERGYBASIC.CDD_MONTHLY_HITCHIN` | `t_mean`: Monthly mean, finite, in degrees.<br>`base`: Base temperature, finite, in degrees.<br>`k`: Hitchin coefficient, finite and positive, in inverse degrees.<br>`days`: Month length, finite and positive, in days. | [`hitchin::cdd_monthly_hitchin`](../src/hitchin.rs) |
| `ENERGYBASIC.WIND_SPEED_POWER_LAW` | `speed_ref`: Reference speed, finite and nonnegative, in m/s.<br>`z_ref`: Reference height, finite and positive, in m.<br>`z`: Target height, finite and positive, in m.<br>`alpha`: Exponent, finite and nonnegative, dimensionless. | [`wind_profile::wind_speed_power_law`](../src/wind_profile.rs) |
| `ENERGYBASIC.WIND_SPEED_LOG_LAW` | `speed_ref`: Reference speed, finite and nonnegative, in m/s.<br>`z_ref`: Reference height, finite and greater than z0, in m.<br>`z`: Target height, finite and greater than z0, in m.<br>`z0`: Roughness length, finite and positive, in m. | [`wind_profile::wind_speed_log_law`](../src/wind_profile.rs) |
| `ENERGYBASIC.WIND_SPEED_SITE` | `speed_met`: Measured speed, finite and nonnegative, in m/s.<br>`z_met`: Measurement height, finite and positive, in m.<br>`alpha_met`: Measurement exponent, finite and nonnegative, dimensionless.<br>`delta_met`: Measurement boundary height, finite and positive, in m.<br>`z`: Site height, finite and positive, in m.<br>`alpha`: Site exponent, finite and nonnegative, dimensionless.<br>`delta`: Site boundary height, finite and positive, in m. | [`wind_profile::wind_speed_site`](../src/wind_profile.rs) |
| `ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT` | `rho`: Density, finite and positive, in kg/m^3.<br>`cp`: Pressure coefficient, finite, dimensionless.<br>`speed_ref`: Reference speed, finite and nonnegative, in m/s.<br>`z_ref`: Reference height, finite and positive, in m.<br>`z`: Target height, finite and positive, in m.<br>`alpha`: Exponent, finite and nonnegative, dimensionless. | [`wind_profile::wind_pressure_at_height`](../src/wind_profile.rs) |
| `ENERGYBASIC.ACH_FROM_DECAY` | `c0`: Initial concentration, finite and greater than c_out, in consistent units.<br>`c1`: Final concentration, finite and greater than c_out, in the same units.<br>`c_out`: Background concentration, finite and nonnegative, in the same units.<br>`dt`: Elapsed time, finite and positive, in hours for ACH. | [`tracer_gas::ach_from_decay`](../src/tracer_gas.rs) |
| `ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION` | `rate`: Injection rate, finite and positive, in concentration times volume/time.<br>`conc`: Steady concentration, finite and greater than c_out, in consistent units.<br>`c_out`: Background concentration, finite and nonnegative, in the same units.<br>`volume`: Volume, finite and positive, in the volume unit of rate. | [`tracer_gas::ach_from_constant_injection`](../src/tracer_gas.rs) |
| `ENERGYBASIC.DEGREE_DAYS_HITCHIN_MONTHS` | `months`: Nonempty rows [mean, days], finite mean in degrees and positive days.<br>`base`: Base temperature, finite, in degrees.<br>`k`: Coefficient, finite and positive, in inverse degrees.<br>`kind`: Kind code: 0 heating, 1 cooling; finite whole number. | [`hitchin::degree_days_hitchin_months`](../src/hitchin.rs) |
| `ENERGYBASIC.ACH_FROM_DECAY_SERIES` | `times`: At least two finite increasing times, in hours for ACH, read row by row.<br>`conc`: Matching concentrations, finite and greater than c_out, read row by row.<br>`c_out`: Background concentration, finite and nonnegative, in concentration units. | [`tracer_gas::ach_from_decay_series`](../src/tracer_gas.rs) |
| `ENERGYBASIC.DEGREE_DAY_REGRESSION` | `t_mean`: Nonempty finite temperature range in degrees, read row by row.<br>`energy`: Matching finite energy range in consistent units, read row by row.<br>`base`: Base temperature, finite, in degrees.<br>`kind`: Kind code: 0 heating, 1 cooling; finite whole number. | [`variable_base::degree_day_regression`](../src/variable_base.rs) |
| `ENERGYBASIC.VARIABLE_BASE_FIT` | `t_mean`: Nonempty finite temperature range in degrees, read row by row.<br>`energy`: Matching finite energy range in consistent units, read row by row.<br>`kind`: Kind code: 0 heating, 1 cooling; finite whole number.<br>`base_lo`: Lower base, finite, in degrees.<br>`base_hi`: Upper base, finite and greater than base_lo, in degrees.<br>`steps`: Positive whole number of grid intervals. | [`variable_base::variable_base_fit`](../src/variable_base.rs) |

Scalar functions return one cell. `POWER_LAW_FIT` spills one row `[c, n, r_squared]` with dimensionless `n` and R²; `c`
has flow/pressureⁿ units. `STACK_FLOWS` spills a column with total inflow followed by signed outward opening flows.
`TWO_NODE_STEADY` and `TWO_NODE_STEP` spill `[air, mass]` temperatures; `TWO_NODE_TIME_CONSTANTS` spills `[long, short]`
times in seconds. `TWO_NODE_SIMULATE` spills one `[air, mass]` row per step. `RC1_SIMULATE` spills a column of
temperatures, `RC1_HEAT_FOR_SETPOINTS` a column of heat inputs, and `TEMPERATURE_BINS` a column of updated hours. Leave
the destination cells empty. `DEGREE_DAY_REGRESSION` spills `[intercept, slope, r_squared]`;
`VARIABLE_BASE_FIT` spills `[base, intercept, slope, r_squared]`. Monthly Hitchin
inputs are rows `[mean, days]`; regression and tracer ranges flatten row by row.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| Invalid input (`InvalidInput`, status kind 1) | `#NUM!` | Wasm error message with the failing field and reason. |
| No finite or defined result (`NoValue`, kind 2), including overflow | `#NUM!` | Wasm error message with the reason. |
| Bad call (100), including a wrong row shape or invalid selector; other `EnergyBasicError` kinds | `#VALUE!` | Wasm error message with the field and reason when supplied. |

Hover over the cell for `status_name (code N): field: reason`, with empty parts omitted. Checks report the first failing
input in argument order. Disconnected networks, fits without pressure spread and overflow can fail even with
individually valid inputs. The runtime uses `CustomFunctions.Error`; Node's default factory carries the same code and
text in an ordinary `Error`. No current mapping emits `#N/A`. Other errors, including wasm panic traps, propagate to the
host without a promised custom cell mapping.

## How it works

The shared runtime page `excel/src/functions.html` loads Office.js and compiled `register.js`.
After `Office.onReady`, registration loads the adjacent wasm module, calls `setEngine`, installs
`CustomFunctions.Error` and associates every id. Range adapters shape inputs for `engine().f64`.

`node excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from
`excel/src/` JSDoc; `--check` verifies it. The manifest provides namespace and resource URLs.
The build compiles TypeScript and copies the page, manifest, metadata, wrapper and wasm,
preserving relative paths. Rust calls pass through `wasm/`, `capi/` and the core crate's `libm`.
The wrapper copies results/errors from reused storage; one wasm instance serves one thread.

## Build and sideload

These are **owner steps**, not run by the gate as a sideload procedure. Use Node 22 with TypeScript stripping, Rust with
`wasm32-unknown-unknown`, and the host tools below. The gate checks the local build; HTTPS hosting, upload, online
validation and publication are owner actions.

1. Run `nice -n 10 tools/gate.sh` from the repository root to build
   `target/wasm/ricemath_energy_basic_wasm.wasm`; a missing module causes a `SKIPPED:` copy.
2. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate trusted by Excel.
   The `https://localhost:3000` URLs are placeholders; preserve `/excel/src/` and `/excel/generated/`
   or update your manifest. The runtime URL is `https://localhost:3000/excel/src/functions.html`.
4. In Excel with CustomFunctionsRuntime and SharedRuntime support, select
   **Insert > Add-ins > Upload My Add-in**, then `target/excel/dist/excel/manifest.xml`.
   The owner checks host support and upload availability, then enters an example formula.
5. With the tool installed, run the online owner check
   `office-addin-manifest validate target/excel/dist/excel/manifest.xml` outside the gate.
   The gate checks XML, namespace, versions and referenced resources locally.

## Lint and tests

Install host tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
nice -n 10 tools/gate.sh
```

`RICEMATH_JS_TOOLS` selects the host prefix. No runtime npm dependency or gate install is needed. Excel steps check:

- `functions.json` against JSDoc.
- `tsc --strict --noEmit` for source and, with `@types/node`, tests.
- Strict `typescript-eslint`, `prettier --check excel`, and lint exception syntax.
- The manifest locally.
- Every `excel/tests/*.test.ts` under `node:test` over the built wasm: dispatch, errors,
  fixture replay with equal bits, range/selector cases, build and documentation checks.
- The add-in build to `target/excel/dist`.

Missing optional tools or the wasm target produce `SKIPPED:` lines; install them and confirm these steps ran. Exceptions
use only `// eslint-disable-next-line <rule> -- <reason>`.

## Example

From the repository root after the wasm build:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_energy_basic_wasm.wasm
```

Node loads the module from its first argument and evaluates five formulas plus two errors without Excel.
Values use 12 significant digits; Excel formatting controls display. The fit spills horizontally.
English separators are commas for arguments/columns and semicolons for array rows; adapt to your locale.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (12 significant digits; spilled rows separated by semicolons)
=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5) | 4.12500000000
=ENERGYBASIC.DEGREE_DAY_ENERGY(100,4.125,0.9) | 11000.0000000
=ENERGYBASIC.ENHANCED_FLOW(0.1,0.65,10,3,0.01,0.02,0.8) | 0.00767539904074
=ENERGYBASIC.POWER_LAW_FIT({10;20;40},{0.4;0.6;0.9}) | 0.104015363375, 0.584962500721, 1.00000000000
=ENERGYBASIC.RC1_STEP(0.01,1000000,3600,20,5,500) | 16.9767632607
=ENERGYBASIC.BALANCE_POINT(21,600,0) | #NUM!: invalid_input (code 769): ua: must be finite and greater than 0
=ENERGYBASIC.DEGREE_DAY_SUM({5,20,7},15.5,0,1) | #VALUE!: bad_call (code 100): expected pairs
```

The checked source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import {
  hdd_met_office,
  degree_day_energy,
  enhanced_flow,
  power_law_fit,
  rc1_step,
  balance_point,
  degree_day_sum,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: example.ts <wasm module>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number | number[][]): void {
  let value: string;
  try {
    const result = calculate();
    value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
            .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    value = error.message;
  }
  console.log(`${formula} | ${value}`);
}

console.log("Formula | Result (12 significant digits; spilled rows separated by semicolons)");
cell("=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)", (): number => hdd_met_office(5, 20, 15.5));
cell("=ENERGYBASIC.DEGREE_DAY_ENERGY(100,4.125,0.9)", (): number =>
  degree_day_energy(100, 4.125, 0.9),
);
cell("=ENERGYBASIC.ENHANCED_FLOW(0.1,0.65,10,3,0.01,0.02,0.8)", (): number =>
  enhanced_flow(0.1, 0.65, 10, 3, 0.01, 0.02, 0.8),
);
cell("=ENERGYBASIC.POWER_LAW_FIT({10;20;40},{0.4;0.6;0.9})", (): number[][] =>
  power_law_fit([[10], [20], [40]], [[0.4], [0.6], [0.9]]),
);
cell("=ENERGYBASIC.RC1_STEP(0.01,1000000,3600,20,5,500)", (): number =>
  rc1_step(0.01, 1e6, 3600, 20, 5, 500),
);
cell("=ENERGYBASIC.BALANCE_POINT(21,600,0)", (): number => balance_point(21, 600, 0));
cell("=ENERGYBASIC.DEGREE_DAY_SUM({5,20,7},15.5,0,1)", (): number =>
  degree_day_sum([[5, 20, 7]], 15.5, 0, 1),
);
```
