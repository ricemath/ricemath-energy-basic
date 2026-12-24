# Building energy how-to guides

Compute building heating and cooling degree days (°C·day or °F·day), air leakage and infiltration flow, and RC thermal temperatures with the task guides below. Each page gives a runnable Rust example, input units and ranges, errors, and validation results.

## Degree days and energy

- [Compute daily heating and cooling degree days](daily-heating-and-cooling-degree-days.md): Choose mean, UK Met Office, Baskerville–Emin single sine, or Allen double sine from daily extrema.
- [Sum degree days from hourly or daily temperatures](degree-days-from-hourly-and-daily-temperatures.md): Sum hourly deficits or excesses, or daily minima and maxima with a method selector.
- [Estimate monthly degree days with Erbs](monthly-degree-days-erbs.md): Estimate monthly heating and cooling totals from the monthly mean and standard deviation of daily means.
- [Compute balance temperature and degree-day energy](balance-temperature-and-degree-day-energy.md): Convert gains and heat loss into a balance point, estimate energy, or recover UA from energy.

## Infiltration and air leakage

- [Compute infiltration and air changes per hour](infiltration-and-air-changes-per-hour.md): Use Sherman–Grimsrud (basic LBL) or enhanced infiltration, then convert flow to ACH.
- [Compute air leakage from stack and wind pressure](air-leakage-from-stack-and-wind-pressure.md): Compute pressures, signed power-law flow, reference leakage area, and Walker–Wilson superposition.
- [Fit a blower-door power law](blower-door-power-law-fit.md): Estimate a flow coefficient, exponent, and log-space R² from fan pressurization measurements.

## RC thermal models

- [Step a building RC thermal model](building-rc-thermal-model.md): Compute exact constant-input steps, steady temperatures, and time constants for 1R1C and two-node 2R2C / 3R2C networks.

## Numbers with an uncertainty

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a value and a `std_dev` for each input and get a result with a `std_dev`. Plain calls do not change.

## Which function do I need?

| Question or search term | Functions | Guide |
|---|---|---|
| Heating degree days (HDD) or cooling degree days (CDD) from minimum and maximum temperature? | `hdd_mean`, `cdd_mean`, `hdd_met_office`, `cdd_met_office` | [Daily degree days](daily-heating-and-cooling-degree-days.md) |
| Baskerville–Emin single sine or Allen double sine heat accumulation? | `hdd_single_sine`, `cdd_single_sine`, `hdd_double_sine`, `cdd_double_sine` | [Daily sine methods](daily-heating-and-cooling-degree-days.md) |
| Hourly temperature samples or several days of weather? | `hdd_hourly`, `cdd_hourly`, `degree_day_sum` | [Hourly and daily sums](degree-days-from-hourly-and-daily-temperatures.md) |
| Only monthly mean temperature and daily-mean standard deviation; Erbs, Klein and Beckman? | `hdd_monthly_erbs`, `cdd_monthly_erbs` | [Erbs monthly estimates](monthly-degree-days-erbs.md) |
| Balance point, base temperature, internal gains, heating energy in Wh, or heat loss coefficient UA? | `balance_point`, `degree_day_energy`, `ua_from_energy` | [Balance and energy](balance-temperature-and-degree-day-energy.md) |
| Effective leakage area (ELA), Sherman–Grimsrud, basic LBL, enhanced infiltration, or air changes per hour (ACH)? | `sherman_grimsrud_flow`, `enhanced_flow`, `air_changes_per_hour` | [Infiltration and ACH](infiltration-and-air-changes-per-hour.md) |
| Stack effect, wind pressure, signed leakage flow, equivalent leakage area at reference pressure, or Walker–Wilson interaction? | `stack_pressure`, `wind_pressure`, `power_law_flow`, `leakage_area`, `superpose_flows` | [Pressure-driven leakage](air-leakage-from-stack-and-wind-pressure.md) |
| Blower door, fan pressurization, ASTM E779 / ISO 9972 test context, flow exponent, or log-log regression? | `power_law_fit` | [Blower-door fitting](blower-door-power-law-fit.md) |
| One-node 1R1C temperature, thermal time constant, steady state, or heat to reach a setpoint? | `rc1_step`, `rc1_time_constant`, `rc1_steady`, `rc1_heat_for_setpoint` | [RC thermal models](building-rc-thermal-model.md) |
| Air and thermal mass, two-node 2R2C / 3R2C temperature or time constants? | `two_node_step`, `two_node_steady`, `two_node_time_constants` | [Two-node thermal models](building-rc-thermal-model.md) |

All task groups in the [README](../../README.md#what-you-can-compute) have pages. For the complete public API and shared error rules, see the [README function index](../../README.md#find-a-function). The [plan](../../PLAN.md#scope-of-release-01) distinguishes the implemented methods from later work; the [validation report](../validation-report.json) records fixture results rather than measured-building accuracy.
