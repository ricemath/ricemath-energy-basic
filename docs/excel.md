# ricemath-energy-basic, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

This page is for Excel. Each function of the library is a worksheet function with the prefix `ENERGYBASIC.`. A person types a formula such as `=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)` in a cell. Excel shows the result in that cell.

## Install

The Excel part is in this repository only. It is in no package registry, no app store and no add-in store. You build it from a checkout of the repository. There are two ways to use the functions. Choose one. Load only one at a time. Both give the same function names.

- **Office add-in (Office.js).** Choose this one for Excel on the web, on a Mac or on Windows. It runs the library as a WebAssembly module (a small program that runs inside a web page). You serve that page from your own computer. It has all 68 functions of this page.
- **XLL add-in (native).** Choose this one for Excel for Windows on a desktop, 64-bit only. An XLL is an add-in file that Excel loads as a program. It needs no web server. It has 36 of the 68 functions. It is not signed. The page [Excel XLL](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel-xll.md) lists its functions and gives its install steps.

Install the Office add-in in these steps. You need Node 22, Rust with the `wasm32-unknown-unknown` target, and a certificate for `localhost` that Excel trusts.

1. Build the WebAssembly module: `cargo build --release --target wasm32-unknown-unknown -p ricemath-energy-basic-wasm`. Copy the `.wasm` file to `target/wasm/ricemath_energy_basic_wasm.wasm`.
2. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
3. Serve the folder `target/excel/dist` over HTTPS at `https://localhost:3000`.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/excel/manifest.xml`.
5. Type `=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)` in a cell. The result is `4.125`.

Supported: Excel with custom functions and a shared runtime (Office.js), or 64-bit Excel for Windows (XLL). There is no import line: the functions are in the namespace `ENERGYBASIC`. The full build text is under [Technical notes](#technical-notes).

## Quick start

A cell that gets a result. The heat loss coefficient is 100 W/K, the degree days are 4.125 and the efficiency is 0.9:

```text
=ENERGYBASIC.DEGREE_DAY_ENERGY(100,4.125,0.9)
11000.0000000
```

A cell that shows an error. The heat loss coefficient is 0, but it must be greater than 0. Excel shows `#NUM!`. Hover over the cell to read the cause:

```text
=ENERGYBASIC.BALANCE_POINT(21,600,0)
#NUM!: invalid_input (code 769): ua: must be finite and greater than 0
```

## Functions

Every name has the prefix `ENERGYBASIC.` in Excel. The table is the index. Each name links to its section.

Rules for all functions:

- Units are not converted. Use one unit system in all inputs. A temperature and a base share one scale. Degree days are in °C·day or °F·day.
- RC models use K/W, J/K, W, s and °C or K.
- A stack temperature must be a finite positive value in K.
- A coefficient for flow, stack, wind, shelter or discharge must match its input units. The library has no coefficient table. You supply each coefficient.
- Arguments follow the worksheet order. Each number must be finite. A range is read row by row.
- A daily row is `[minimum, maximum]`. An opening is `[z, c, n]` with at least one positive coefficient. `net` is `[c_air, c_mass, g_air_out, g_air_mass, g_mass_out]`. `state` is `[air, mass]`.
- A kind code is 0 for heating and 1 for cooling. A method code of `DEGREE_DAY_SUM` is 0 for mean, 1 for Met Office and 2 for single sine.
- A function with a range result fills several cells. The result spills to the cells next to the formula.

| Function | What it does |
|---|---|
| [`ENERGYBASIC.BALANCE_POINT`](#balance_point) | Returns the balance-point temperature from set point and gains |
| [`ENERGYBASIC.DEGREE_DAY_ENERGY`](#degree_day_energy) | Estimates energy from degree days and a heat loss coefficient |
| [`ENERGYBASIC.UA_FROM_ENERGY`](#ua_from_energy) | Returns the heat loss coefficient from metered energy and degree days |
| [`ENERGYBASIC.HDD_SINGLE_TRIANGLE`](#hdd_single_triangle) | Returns heating degree days for a linear daily temperature profile |
| [`ENERGYBASIC.CDD_SINGLE_TRIANGLE`](#cdd_single_triangle) | Returns cooling degree days for a linear daily profile |
| [`ENERGYBASIC.HDD_DOUBLE_TRIANGLE`](#hdd_double_triangle) | Returns heating degree days for two linear half days |
| [`ENERGYBASIC.CDD_DOUBLE_TRIANGLE`](#cdd_double_triangle) | Returns cooling degree days for two linear half days |
| [`ENERGYBASIC.HDD_MEAN`](#hdd_mean) | Returns heating degree days from the daily mean |
| [`ENERGYBASIC.CDD_MEAN`](#cdd_mean) | Returns cooling degree days from the daily mean |
| [`ENERGYBASIC.HDD_MET_OFFICE`](#hdd_met_office) | Returns heating degree days by the Met Office method |
| [`ENERGYBASIC.CDD_MET_OFFICE`](#cdd_met_office) | Returns cooling degree days by the Met Office method |
| [`ENERGYBASIC.HDD_MONTHLY_ERBS`](#hdd_monthly_erbs) | Returns monthly heating degree days by Erbs |
| [`ENERGYBASIC.CDD_MONTHLY_ERBS`](#cdd_monthly_erbs) | Returns monthly cooling degree days by Erbs |
| [`ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW`](#sherman_grimsrud_flow) | Returns infiltration flow from effective leakage area |
| [`ENERGYBASIC.AIR_CHANGES_PER_HOUR`](#air_changes_per_hour) | Converts volume flow per second to air changes per hour |
| [`ENERGYBASIC.WIND_PRESSURE`](#wind_pressure) | Returns pressure from wind |
| [`ENERGYBASIC.POWER_LAW_FLOW`](#power_law_flow) | Returns signed flow at a pressure difference |
| [`ENERGYBASIC.POWER_LAW_FIT`](#power_law_fit) | Fits flow against pressure by least squares in logarithms |
| [`ENERGYBASIC.LEAKAGE_AREA`](#leakage_area) | Returns effective leakage area |
| [`ENERGYBASIC.SUPERPOSE_FLOWS`](#superpose_flows) | Combines stack and wind flows |
| [`ENERGYBASIC.NEUTRAL_LEVEL`](#neutral_level) | Returns the neutral height |
| [`ENERGYBASIC.STACK_FLOWS`](#stack_flows) | Returns inflow followed by per-opening outward flows |
| [`ENERGYBASIC.RC1_TIME_CONSTANT`](#rc1_time_constant) | Returns the one-node time constant |
| [`ENERGYBASIC.RC1_STEADY`](#rc1_steady) | Returns the steady node temperature |
| [`ENERGYBASIC.RC1_STEP`](#rc1_step) | Advances one thermal step |
| [`ENERGYBASIC.RC1_HEAT_FOR_SETPOINT`](#rc1_heat_for_setpoint) | Returns heat to reach a setpoint |
| [`ENERGYBASIC.RC1_SIMULATE`](#rc1_simulate) | Runs the one-node series; input ranges must have equal nonzero lengths |
| [`ENERGYBASIC.RC1_HEAT_FOR_SETPOINTS`](#rc1_heat_for_setpoints) | Runs the one-node series; input ranges must have equal nonzero lengths |
| [`ENERGYBASIC.TWO_NODE_STEADY`](#two_node_steady) | Evaluates the two-node thermal network |
| [`ENERGYBASIC.TWO_NODE_TIME_CONSTANTS`](#two_node_time_constants) | Evaluates the two-node thermal network |
| [`ENERGYBASIC.TWO_NODE_STEP`](#two_node_step) | Evaluates the two-node thermal network |
| [`ENERGYBASIC.TWO_NODE_SIMULATE`](#two_node_simulate) | Evaluates the two-node thermal network |
| [`ENERGYBASIC.HDD_SINGLE_SINE`](#hdd_single_sine) | Returns heating degree days by the single sine method |
| [`ENERGYBASIC.CDD_SINGLE_SINE`](#cdd_single_sine) | Returns cooling degree days by the single sine method |
| [`ENERGYBASIC.HDD_DOUBLE_SINE`](#hdd_double_sine) | Returns heating degree days by the double sine method |
| [`ENERGYBASIC.CDD_DOUBLE_SINE`](#cdd_double_sine) | Returns cooling degree days by the double sine method |
| [`ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL`](#cdd_single_sine_horizontal) | Returns cooling degree days by the single sine method with horizontal cutoff |
| [`ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL`](#cdd_single_sine_vertical) | Returns cooling degree days by the single sine method with vertical cutoff |
| [`ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL`](#cdd_double_sine_horizontal) | Returns cooling degree days by the double sine method with horizontal cutoff |
| [`ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL`](#cdd_double_sine_vertical) | Returns cooling degree days by the double sine method with vertical cutoff |
| [`ENERGYBASIC.HDD_HOURLY`](#hdd_hourly) | Sums hourly degree days |
| [`ENERGYBASIC.CDD_HOURLY`](#cdd_hourly) | Sums hourly degree days |
| [`ENERGYBASIC.DEGREE_DAY_SUM`](#degree_day_sum) | Sums daily degree days |
| [`ENERGYBASIC.TEMPERATURE_BINS`](#temperature_bins) | Adds samples to existing bin hours |
| [`ENERGYBASIC.DEGREE_DAYS_FROM_BINS`](#degree_days_from_bins) | Computes degree days from bins |
| [`ENERGYBASIC.BIN_ENERGY`](#bin_energy) | Computes heating energy from bins |
| [`ENERGYBASIC.ENHANCED_FLOW`](#enhanced_flow) | Returns enhanced infiltration flow |
| [`ENERGYBASIC.STACK_PRESSURE`](#stack_pressure) | Returns stack pressure |
| [`ENERGYBASIC.HDD_MONTHLY_HITCHIN`](#hdd_monthly_hitchin) | Returns monthly heating degree days by Hitchin |
| [`ENERGYBASIC.CDD_MONTHLY_HITCHIN`](#cdd_monthly_hitchin) | Returns monthly cooling degree days by Hitchin |
| [`ENERGYBASIC.WIND_SPEED_POWER_LAW`](#wind_speed_power_law) | Returns wind speed at a height using a power law |
| [`ENERGYBASIC.WIND_SPEED_LOG_LAW`](#wind_speed_log_law) | Returns wind speed at a height using a logarithmic law |
| [`ENERGYBASIC.WIND_SPEED_SITE`](#wind_speed_site) | Returns site wind speed from meteorological wind |
| [`ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT`](#wind_pressure_at_height) | Returns wind pressure at the target height |
| [`ENERGYBASIC.ACH_FROM_DECAY`](#ach_from_decay) | Returns air changes from tracer decay |
| [`ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION`](#ach_from_constant_injection) | Returns air changes from steady tracer injection |
| [`ENERGYBASIC.DEGREE_DAYS_HITCHIN_MONTHS`](#degree_days_hitchin_months) | Returns total Hitchin degree days for monthly rows |
| [`ENERGYBASIC.ACH_FROM_DECAY_SERIES`](#ach_from_decay_series) | Returns air changes from a tracer decay series |
| [`ENERGYBASIC.DEGREE_DAY_REGRESSION`](#degree_day_regression) | Fits energy against degree days at a fixed base |
| [`ENERGYBASIC.VARIABLE_BASE_FIT`](#variable_base_fit) | Fits the base temperature and energy regression |
| [`ENERGYBASIC.FIVE_R1C_STEP_CN`](#five_r1c_step_cn) | Steps the ISO 13790 5R1C model with the Crank-Nicolson scheme |
| [`ENERGYBASIC.FIVE_R1C_STEP_EXACT`](#five_r1c_step_exact) | Steps the ISO 13790 5R1C model with the exact mass node solution |
| [`ENERGYBASIC.FIVE_R1C_DEMAND_CN`](#five_r1c_demand_cn) | Returns the heat flow that holds the air at a set point over one Crank-Nicolson 5R1C step |
| [`ENERGYBASIC.ISO13790_GAIN_SPLIT`](#iso13790_gain_split) | Splits internal and solar gains into the air, surface and mass shares |
| [`ENERGYBASIC.RC_NETWORK_STEADY`](#rc_network_steady) | Returns the steady node temperatures of an N-node RC network |
| [`ENERGYBASIC.RC_NETWORK_TIME_CONSTANTS`](#rc_network_time_constants) | Returns the time constants of an N-node RC network |
| [`ENERGYBASIC.RC_NETWORK_STEP_EXACT`](#rc_network_step_exact) | Steps an N-node RC network with the exact solution |
| [`ENERGYBASIC.RC_NETWORK_STEP_CN`](#rc_network_step_cn) | Steps an N-node RC network with the Crank-Nicolson scheme |
| [`ENERGYBASIC.HEATING_ENERGY_YEAR`](#heating_energy_year) | Returns the heating energy of a building for a year in one row |
| [`ENERGYBASIC.HEATING_ENERGY_FROM_DEGREE_DAYS`](#heating_energy_from_degree_days) | Returns the heat and the energy of a year from its degree days |

### `BALANCE_POINT`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `=ENERGYBASIC.BALANCE_POINT(t_set, gains, ua)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_set` | number | the chosen temperature unit | Set temperature | finite |
  | `gains` | number | power units (for example W) | Mean gains | finite |
  | `ua` | number | power per degree | Heat loss coefficient | finite and greater than zero |

- **Result:** number. Balance temperature in the same temperature unit.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.BALANCE_POINT(21,600,50)
  9.00000000000
  ```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `DEGREE_DAY_ENERGY`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `=ENERGYBASIC.DEGREE_DAY_ENERGY(ua, degree_days, efficiency)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ua` | number | power per degree | Heat loss coefficient | finite and at least zero |
  | `degree_days` | number | the temperature unit of ua | Degree days | finite and at least zero |
  | `efficiency` | number | none | Dimensionless efficiency | finite and greater than zero; may exceed one |

- **Result:** number. Energy in the power unit times hours (Wh for W/K and kelvin days).
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.DEGREE_DAY_ENERGY(100,4.125,0.9)
  11000.0000000
  ```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `UA_FROM_ENERGY`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `=ENERGYBASIC.UA_FROM_ENERGY(energy, degree_days, efficiency)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | number | power units times hours (for example Wh) | Energy | finite and at least zero |
  | `degree_days` | number | none | Degree days | finite and greater than zero, for the same period as energy |
  | `efficiency` | number | none | Dimensionless efficiency | finite and greater than zero; may exceed one |

- **Result:** number. Heat loss coefficient in power per degree (W/K for Wh and kelvin days).
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.UA_FROM_ENERGY(11000,4.125,0.9)
  100.000000000
  ```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `HDD_SINGLE_TRIANGLE`

- **In plain words:** Returns heating degree days for a linear daily temperature profile.
- **Call:** `=ENERGYBASIC.HDD_SINGLE_TRIANGLE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same temperature unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same temperature unit | Heating base | finite |

- **Result:** number. Heating degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_SINGLE_TRIANGLE(5,20,15.5)
  3.67500000000
  ```

- **Method:** It returns heating degree days for a linear daily temperature profile.

### `CDD_SINGLE_TRIANGLE`

- **In plain words:** Returns cooling degree days for a linear daily profile.
- **Call:** `=ENERGYBASIC.CDD_SINGLE_TRIANGLE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_SINGLE_TRIANGLE(5,20,10)
  3.33333333333
  ```

- **Method:** It returns cooling degree days for a linear daily profile.

### `HDD_DOUBLE_TRIANGLE`

- **In plain words:** Returns heating degree days for two linear half days.
- **Call:** `=ENERGYBASIC.HDD_DOUBLE_TRIANGLE(t_min, t_max, t_min_next, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `t_min_next` | number | the same unit | Next minimum | finite and at most t_max |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_DOUBLE_TRIANGLE(5,20,7,15.5)
  3.22692307692
  ```

- **Method:** It returns heating degree days for two linear half days.

### `CDD_DOUBLE_TRIANGLE`

- **In plain words:** Returns cooling degree days for two linear half days.
- **Call:** `=ENERGYBASIC.CDD_DOUBLE_TRIANGLE(t_min, t_max, t_min_next, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `t_min_next` | number | the same unit | Next minimum | finite and at most t_max |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_DOUBLE_TRIANGLE(5,20,7,10)
  3.58974358974
  ```

- **Method:** It returns cooling degree days for two linear half days.

### `HDD_MEAN`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `=ENERGYBASIC.HDD_MEAN(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_MEAN(5,20,15.5)
  3.00000000000
  ```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `CDD_MEAN`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `=ENERGYBASIC.CDD_MEAN(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_MEAN(5,20,10)
  2.50000000000
  ```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `HDD_MET_OFFICE`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `=ENERGYBASIC.HDD_MET_OFFICE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)
  4.12500000000
  ```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `CDD_MET_OFFICE`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `=ENERGYBASIC.CDD_MET_OFFICE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | the chosen temperature unit | Daily minimum | finite |
  | `t_max` | number | the same unit | Daily maximum | finite and at least t_min |
  | `base` | number | the same unit | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_MET_OFFICE(5,20,10)
  3.75000000000
  ```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `HDD_MONTHLY_ERBS`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `=ENERGYBASIC.HDD_MONTHLY_ERBS(t_mean, sigma, base, days)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | the chosen temperature unit | Monthly mean | finite |
  | `sigma` | number | the same unit | Daily-mean standard deviation | finite and positive |
  | `base` | number | the same unit | Base temperature | finite |
  | `days` | number | none | Month length in days | finite and positive; a real number |

- **Result:** number. Monthly degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_MONTHLY_ERBS(5,3,15.5,31)
  342.543934337
  ```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `CDD_MONTHLY_ERBS`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `=ENERGYBASIC.CDD_MONTHLY_ERBS(t_mean, sigma, base, days)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | the chosen temperature unit | Monthly mean | finite |
  | `sigma` | number | the same unit | Daily-mean standard deviation | finite and positive |
  | `base` | number | the same unit | Base temperature | finite |
  | `days` | number | none | Month length in days | finite and positive; a real number |

- **Result:** number. Monthly degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_MONTHLY_ERBS(18,3,15.5,31)
  149.308883081
  ```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `SHERMAN_GRIMSRUD_FLOW`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `=ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW(ela, dt, wind, c_stack, c_wind)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ela` | number | none | Leakage area | finite and nonnegative; units match the coefficients |
  | `dt` | number | none | Temperature difference | finite, either sign; units match the coefficients |
  | `wind` | number | none | Wind speed | finite and nonnegative; units match the coefficients |
  | `c_stack` | number | none | Stack coefficient | finite and nonnegative; caller supplies consistent units |
  | `c_wind` | number | none | Wind coefficient | finite and nonnegative; caller supplies consistent units |

- **Result:** number. Flow in the volume/time unit of the coefficients.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.SHERMAN_GRIMSRUD_FLOW(0.05,10,3,0.01,0.02)
  0.0264575131106
  ```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `AIR_CHANGES_PER_HOUR`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `=ENERGYBASIC.AIR_CHANGES_PER_HOUR(flow, volume)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | number | none | Volume flow per second | finite and nonnegative |
  | `volume` | number | none | Volume in the same volume unit | finite and positive |

- **Result:** number. Air changes per hour.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.AIR_CHANGES_PER_HOUR(0.05,200)
  0.900000000000
  ```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `WIND_PRESSURE`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `=ENERGYBASIC.WIND_PRESSURE(rho, cp, speed)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | none | Density | finite and positive (for example kg/m^3) |
  | `cp` | number | none | Dimensionless pressure coefficient | finite, either sign |
  | `speed` | number | none | Wind speed | finite and nonnegative (for example m/s) |

- **Result:** number. Pressure in consistent units (Pa for SI inputs).
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.WIND_PRESSURE(1.2,0.6,5)
  9.00000000000
  ```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `POWER_LAW_FLOW`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `=ENERGYBASIC.POWER_LAW_FLOW(c, n, dp)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | none | Flow coefficient | finite and nonnegative; volume/time per pressure^n |
  | `n` | number | none | Dimensionless exponent | finite, greater than zero and at most one |
  | `dp` | number | none | Pressure difference | finite, either sign; units match c |

- **Result:** number. Signed volume flow per time, in the units of c.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.POWER_LAW_FLOW(0.01,0.65,4)
  0.0246228882669
  ```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `POWER_LAW_FIT`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `=ENERGYBASIC.POWER_LAW_FIT(dp, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | range | none | Pressure range | read row by row; at least two finite positive values (for example Pa) |
  | `q` | range | none | Flow range | read row by row; same length, finite positive values (for example m^3/s) |

- **Result:** range (spills over several cells). One row: c (flow at unit pressure), n (dimensionless), r_squared (dimensionless).
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.POWER_LAW_FIT({10;20;40},{0.4;0.6;0.9})
  0.104015363375, 0.584962500721, 1.00000000000
  ```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `LEAKAGE_AREA`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `=ENERGYBASIC.LEAKAGE_AREA(c, n, dp_ref, rho, cd)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | volume/time/pressure^n | Flow coefficient | finite and nonnegative |
  | `n` | number | none | Dimensionless exponent | finite, greater than zero and at most one |
  | `dp_ref` | number | Pa | Reference pressure | finite and positive |
  | `rho` | number | kg/m^3 | Density | finite and positive |
  | `cd` | number | none | Discharge coefficient | finite and positive, dimensionless |

- **Result:** number. Area in m^2 for SI inputs.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.LEAKAGE_AREA(0.01,0.65,4,1.2,0.6)
  0.0158940060322
  ```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `SUPERPOSE_FLOWS`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `=ENERGYBASIC.SUPERPOSE_FLOWS(q_stack, q_wind, n, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q_stack` | number | volume/time | Stack flow magnitude | finite and nonnegative |
  | `q_wind` | number | volume/time | Wind flow magnitude | finite and nonnegative |
  | `n` | number | none | Dimensionless exponent | finite, greater than zero and at most one |
  | `b` | number | none | Interaction factor | finite, dimensionless |

- **Result:** number. Volume flow per time.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.SUPERPOSE_FLOWS(0.1,0.05,0.65,1)
  0.153375479402
  ```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `NEUTRAL_LEVEL`

- **In plain words:** Returns the neutral height.
- **Call:** `=ENERGYBASIC.NEUTRAL_LEVEL(leaks, rho_out, g, t_in, t_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leaks` | range | none | Nonempty rows [z | c, n]: finite height, nonnegative coefficient, exponent in (0,1] |
  | `rho_out` | number | kg/m^3 | Outside density | finite and positive |
  | `g` | number | m/s^2 | Gravity | finite and positive |
  | `t_in` | number | K | Inside absolute temperature | finite and positive |
  | `t_out` | number | K | Outside absolute temperature | finite and positive |

- **Result:** number. Height in m.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.NEUTRAL_LEVEL({0,0.01,0.65;2.5,0.01,0.65;5,0.01,0.65},1.2,9.81,293.15,273.15)
  2.50000000000
  ```

- **Method:** It returns the neutral height.

### `STACK_FLOWS`

- **In plain words:** Returns inflow followed by per-opening outward flows.
- **Call:** `=ENERGYBASIC.STACK_FLOWS(leaks, rho_out, g, t_in, t_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leaks` | range | none | Nonempty rows [z | c, n]: finite height, nonnegative coefficient, exponent in (0,1] |
  | `rho_out` | number | kg/m^3 | Outside density | finite and positive |
  | `g` | number | m/s^2 | Gravity | finite and positive |
  | `t_in` | number | K | Inside absolute temperature | finite and positive |
  | `t_out` | number | K | Outside absolute temperature | finite and positive |

- **Result:** range (spills over several cells). Column: total inflow, then signed opening flows in volume/time.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.STACK_FLOWS({0,0.01,0.65;2.5,0.01,0.65;5,0.01,0.65},1.2,9.81,293.15,273.15)
  0.0157316665870; -0.0157316665870; 2.59000065808e-12; 0.0157316665870
  ```

- **Method:** It returns inflow followed by per-opening outward flows.

### `RC1_TIME_CONSTANT`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `=ENERGYBASIC.RC1_TIME_CONSTANT(r, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `c` | number | J/K | Capacity | finite and positive |

- **Result:** number. Time in s.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_TIME_CONSTANT(0.01,1000000)
  10000.0000000
  ```

- **Method:** It multiplies the resistance by the heat capacity.

### `RC1_STEADY`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `=ENERGYBASIC.RC1_STEADY(r, t_out, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `t_out` | number | degrees | Outside temperature | finite |
  | `q` | number | W | Heat input | finite |

- **Result:** number. Temperature in degrees.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_STEADY(0.01,5,500)
  10.0000000000
  ```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `RC1_STEP`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `=ENERGYBASIC.RC1_STEP(r, c, dt, t0, t_out, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `c` | number | J/K | Capacity | finite and positive |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `t0` | number | degrees | Initial temperature | finite |
  | `t_out` | number | degrees | Outside temperature | finite |
  | `q` | number | W | Heat input | finite |

- **Result:** number. Temperature in degrees.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_STEP(0.01,1000000,3600,20,5,500)
  16.9767632607
  ```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `RC1_HEAT_FOR_SETPOINT`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `=ENERGYBASIC.RC1_HEAT_FOR_SETPOINT(r, c, dt, t0, t_out, t_set)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `c` | number | J/K | Capacity | finite and positive |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `t0` | number | degrees | Initial temperature | finite |
  | `t_out` | number | degrees | Outside temperature | finite |
  | `t_set` | number | degrees | Set temperature | finite |

- **Result:** number. Heat input in W.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_HEAT_FOR_SETPOINT(0.01,1000000,3600,15,5,20)
  2653.85658854
  ```

- **Method:** It reverses the step formula to solve for the heat input.

### `RC1_SIMULATE`

- **In plain words:** Runs the one-node series; input ranges must have equal nonzero lengths.
- **Call:** `=ENERGYBASIC.RC1_SIMULATE(r, c, dt, t0, t_out, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `c` | number | J/K | Capacity | finite and positive |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `t0` | number | degrees | Initial temperature | finite |
  | `t_out` | range | degrees. Range read row by row | Outside temperature | finite |
  | `q` | range | W. Range read row by row | Heat input | finite |

- **Result:** range (spills over several cells). Column of temperatures in degrees.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_SIMULATE(0.01,1000000,3600,15,{5;6;7},{500;500;500})
  13.4883816304; 12.7360849537; 12.5135490462
  ```

- **Method:** Runs the one-node series; input ranges must have equal nonzero lengths.

### `RC1_HEAT_FOR_SETPOINTS`

- **In plain words:** Runs the one-node series; input ranges must have equal nonzero lengths.
- **Call:** `=ENERGYBASIC.RC1_HEAT_FOR_SETPOINTS(r, c, dt, t0, t_out, t_set)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | Resistance | finite and positive |
  | `c` | number | J/K | Capacity | finite and positive |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `t0` | number | degrees | Initial temperature | finite |
  | `t_out` | range | degrees. Range read row by row | Outside temperature | finite |
  | `t_set` | range | degrees. Range read row by row | Set temperature | finite |

- **Result:** range (spills over several cells). Column of heat inputs in W.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.RC1_HEAT_FOR_SETPOINTS(0.01,1000000,3600,15,{5;6;7},{20;20;20})
  2653.85658854; 1400.00000000; 1300.00000000
  ```

- **Method:** Runs the one-node series; input ranges must have equal nonzero lengths.

### `TWO_NODE_STEADY`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `=ENERGYBASIC.TWO_NODE_STEADY(net, t_out, q_air, q_mass)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | range | none | Five fields | c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite |
  | `t_out` | number | degrees | Outside temperature | finite |
  | `q_air` | number | W | Air heat input | finite |
  | `q_mass` | number | W | Mass heat input | finite |

- **Result:** range (spills over several cells). One row: air, mass temperatures in degrees.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.TWO_NODE_STEADY({1000000,5000000,100,200,50},5,500,0)
  8.57142857143, 7.85714285714
  ```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `TWO_NODE_TIME_CONSTANTS`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `=ENERGYBASIC.TWO_NODE_TIME_CONSTANTS(net)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | range | none | Five fields | c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite |

- **Result:** range (spills over several cells). One row: long, short time constants in s.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.TWO_NODE_TIME_CONSTANTS({1000000,5000000,100,200,50})
  46957.7516413, 3042.24835866
  ```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `TWO_NODE_STEP`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `=ENERGYBASIC.TWO_NODE_STEP(net, dt, state, t_out, q_air, q_mass)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | range | none | Five fields | c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `state` | range | none | One pair [air | mass], finite temperatures in degrees |
  | `t_out` | number | degrees | Outside temperature | finite |
  | `q_air` | number | W | Air heat input | finite |
  | `q_mass` | number | W | Mass heat input | finite |

- **Result:** range (spills over several cells). One row: air, mass temperatures in degrees.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.TWO_NODE_STEP({1000000,5000000,100,200,50},3600,{15,15},5,500,0)
  13.7933195846, 14.5779540694
  ```

- **Method:** It uses the exact solution of the two linked equations over the step.

### `TWO_NODE_SIMULATE`

- **In plain words:** Evaluates the two-node thermal network.
- **Call:** `=ENERGYBASIC.TWO_NODE_SIMULATE(net, dt, state, t_out, q_air, q_mass)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | range | none | Five fields | c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite |
  | `dt` | number | s | Time step | finite and nonnegative (positive for setpoints) |
  | `state` | range | none | One pair [air | mass], finite temperatures in degrees |
  | `t_out` | range | degrees. Range read row by row | Outside temperature | finite |
  | `q_air` | range | W. Range read row by row | Air heat input | finite |
  | `q_mass` | range | W. Range read row by row | Mass heat input | finite |

- **Result:** range (spills over several cells). Rows: air, mass temperatures in degrees for each step; equal nonempty input lengths.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.TWO_NODE_SIMULATE({1000000,5000000,100,200,50},3600,{15,15},{5;6;7},{500;500;500},{0;0;0})
  13.7933195846, 14.5779540694; 13.4162100777, 14.1651662182; 13.3449170416, 13.8273364631
  ```

- **Method:** Evaluates the two-node thermal network.

### `HDD_SINGLE_SINE`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `=ENERGYBASIC.HDD_SINGLE_SINE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_SINGLE_SINE(5,20,15.5)
  4.08098836314
  ```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `CDD_SINGLE_SINE`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `=ENERGYBASIC.CDD_SINGLE_SINE(t_min, t_max, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_SINGLE_SINE(5,20,10)
  3.77122441032
  ```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `HDD_DOUBLE_SINE`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `=ENERGYBASIC.HDD_DOUBLE_SINE(t_min, t_max, t_min_next, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `t_min_next` | number | degrees | Next minimum | finite and at most t_max |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_DOUBLE_SINE(5,20,7,15.5)
  3.62436988304
  ```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `CDD_DOUBLE_SINE`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `=ENERGYBASIC.CDD_DOUBLE_SINE(t_min, t_max, t_min_next, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `t_min_next` | number | degrees | Next minimum | finite and at most t_max |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_DOUBLE_SINE(5,20,7,10)
  3.94907971979
  ```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `CDD_SINGLE_SINE_HORIZONTAL`

- **In plain words:** Returns cooling degree days by the single sine method with horizontal cutoff.
- **Call:** `=ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL(t_min, t_max, base, upper)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `base` | number | degrees | Base temperature | finite |
  | `upper` | number | degrees | Upper cutoff | finite and greater than base |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_SINGLE_SINE_HORIZONTAL(5,20,10,18)
  3.45695528020
  ```

- **Method:** It returns cooling degree days by the single sine method with horizontal cutoff.

### `CDD_SINGLE_SINE_VERTICAL`

- **In plain words:** Returns cooling degree days by the single sine method with vertical cutoff.
- **Call:** `=ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL(t_min, t_max, base, upper)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `base` | number | degrees | Base temperature | finite |
  | `upper` | number | degrees | Upper cutoff | finite and greater than base |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_SINGLE_SINE_VERTICAL(5,20,10,18)
  1.55324736616
  ```

- **Method:** It returns cooling degree days by the single sine method with vertical cutoff.

### `CDD_DOUBLE_SINE_HORIZONTAL`

- **In plain words:** Returns cooling degree days by the double sine method with horizontal cutoff.
- **Call:** `=ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL(t_min, t_max, t_min_next, base, upper)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `t_min_next` | number | degrees | Next minimum | finite and at most t_max |
  | `base` | number | degrees | Base temperature | finite |
  | `upper` | number | degrees | Upper cutoff | finite and greater than base |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_DOUBLE_SINE_HORIZONTAL(5,20,7,10,18)
  3.62277903314
  ```

- **Method:** It returns cooling degree days by the double sine method with horizontal cutoff.

### `CDD_DOUBLE_SINE_VERTICAL`

- **In plain words:** Returns cooling degree days by the double sine method with vertical cutoff.
- **Call:** `=ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL(t_min, t_max, t_min_next, base, upper)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | degrees | Minimum | finite |
  | `t_max` | number | degrees | Maximum | finite and at least t_min |
  | `t_min_next` | number | degrees | Next minimum | finite and at most t_max |
  | `base` | number | degrees | Base temperature | finite |
  | `upper` | number | degrees | Upper cutoff | finite and greater than base |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_DOUBLE_SINE_VERTICAL(5,20,7,10,18)
  1.64454866413
  ```

- **Method:** It returns cooling degree days by the double sine method with vertical cutoff.

### `HDD_HOURLY`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `=ENERGYBASIC.HDD_HOURLY(temps, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | range | none | Nonempty finite hourly temperature range in degrees | read row by row |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_HOURLY({5;6;7;8},15.5)
  1.50000000000
  ```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `CDD_HOURLY`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `=ENERGYBASIC.CDD_HOURLY(temps, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | range | none | Nonempty finite hourly temperature range in degrees | read row by row |
  | `base` | number | degrees | Base temperature | finite |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_HOURLY({15;18;20;22},16)
  0.500000000000
  ```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `DEGREE_DAY_SUM`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `=ENERGYBASIC.DEGREE_DAY_SUM(days, base, kind, method)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `days` | range | none | Nonempty rows [minimum | maximum], finite degrees with maximum at least minimum |
  | `base` | number | degrees | Base temperature | finite |
  | `kind` | number | none | Kind code | 0 heating, 1 cooling; finite whole number |
  | `method` | number | none | Method code | 0 mean, 1 Met Office, 2 single sine; finite whole number |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.DEGREE_DAY_SUM({5,20;6,22;7,18},15.5,0,1)
  10.8750000000
  ```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `TEMPERATURE_BINS`

- **In plain words:** Adds samples to existing bin hours.
- **Call:** `=ENERGYBASIC.TEMPERATURE_BINS(temps, lowest, width, hours)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | range | none | Nonempty finite hourly temperature range in degrees | read row by row |
  | `lowest` | number | degrees | Lowest bin edge | finite |
  | `width` | number | degrees | Bin width | finite and positive |
  | `hours` | range | none | Nonempty finite nonnegative hour range | read row by row; bins retain existing counts |

- **Result:** range (spills over several cells). Column of updated hours.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.TEMPERATURE_BINS({5;6;7;12},0,5,{0;0;0})
  0.00000000000; 3.00000000000; 1.00000000000
  ```

- **Method:** Adds samples to existing bin hours.

### `DEGREE_DAYS_FROM_BINS`

- **In plain words:** Computes degree days from bins.
- **Call:** `=ENERGYBASIC.DEGREE_DAYS_FROM_BINS(bin_temps, hours, base, kind)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bin_temps` | range | none | Nonempty finite representative bin temperatures in degrees | same length as hours |
  | `hours` | range | none | Nonempty finite nonnegative hour range | read row by row; bins retain existing counts |
  | `base` | number | degrees | Base temperature | finite |
  | `kind` | number | none | Kind code | 0 heating, 1 cooling; finite whole number |

- **Result:** number. Degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.DEGREE_DAYS_FROM_BINS({2.5;7.5;12.5},{10;20;30},15.5,0)
  15.8333333333
  ```

- **Method:** Computes degree days from bins.

### `BIN_ENERGY`

- **In plain words:** Computes heating energy from bins.
- **Call:** `=ENERGYBASIC.BIN_ENERGY(bin_temps, hours, ua, balance, efficiency)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bin_temps` | range | none | Nonempty finite representative bin temperatures in degrees | same length as hours |
  | `hours` | range | none | Nonempty finite nonnegative hour range | read row by row; bins retain existing counts |
  | `ua` | number | W/K | Heat loss coefficient | finite and nonnegative |
  | `balance` | number | degrees | Balance temperature | finite |
  | `efficiency` | number | none | Efficiency | finite and positive, dimensionless |

- **Result:** number. Energy in Wh for SI inputs.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.BIN_ENERGY({2.5;7.5;12.5},{10;20;30},100,15.5,0.9)
  42222.2222222
  ```

- **Method:** Computes heating energy from bins.

### `ENHANCED_FLOW`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `=ENERGYBASIC.ENHANCED_FLOW(c, n, dt, wind, c_stack, c_wind, shelter)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | volume/time/pressure^n | Flow coefficient | finite and nonnegative |
  | `n` | number | none | Dimensionless exponent | finite, greater than zero and at most one |
  | `dt` | number | coefficient units | Temperature difference | finite, either sign |
  | `wind` | number | coefficient units | Wind speed | finite and nonnegative |
  | `c_stack` | number | consistent units | Stack coefficient | finite and nonnegative |
  | `c_wind` | number | consistent units | Wind coefficient | finite and nonnegative |
  | `shelter` | number | none | Shelter factor | finite and nonnegative, dimensionless |

- **Result:** number. Volume flow per time.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.ENHANCED_FLOW(0.1,0.65,10,3,0.01,0.02,0.8)
  0.00767539904074
  ```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `STACK_PRESSURE`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `=ENERGYBASIC.STACK_PRESSURE(rho_out, g, height, t_in, t_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_out` | number | kg/m^3 | Outside density | finite and positive |
  | `g` | number | m/s^2 | Gravity | finite and positive |
  | `height` | number | m | Height above neutral level | finite |
  | `t_in` | number | K | Inside absolute temperature | finite and positive |
  | `t_out` | number | degrees | Outside temperature | finite |

- **Result:** number. Pressure in Pa for SI inputs.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.STACK_PRESSURE(1.3,9.81,10,293.15,273.15)
  8.70066518847
  ```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `HDD_MONTHLY_HITCHIN`

- **In plain words:** Returns monthly heating degree days by Hitchin.
- **Call:** `=ENERGYBASIC.HDD_MONTHLY_HITCHIN(t_mean, base, k, days)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | degrees | Monthly mean | finite |
  | `base` | number | degrees | Base temperature | finite |
  | `k` | number | inverse degrees | Hitchin coefficient | finite and positive |
  | `days` | number | days | Month length | finite and positive |

- **Result:** number. Monthly degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.HDD_MONTHLY_HITCHIN(5,15.5,1,31)
  325.508963361
  ```

- **Method:** It returns monthly heating degree days by Hitchin.

### `CDD_MONTHLY_HITCHIN`

- **In plain words:** Returns monthly cooling degree days by Hitchin.
- **Call:** `=ENERGYBASIC.CDD_MONTHLY_HITCHIN(t_mean, base, k, days)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | degrees | Monthly mean | finite |
  | `base` | number | degrees | Base temperature | finite |
  | `k` | number | inverse degrees | Hitchin coefficient | finite and positive |
  | `days` | number | days | Month length | finite and positive |

- **Result:** number. Monthly degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.CDD_MONTHLY_HITCHIN(18,15.5,1,31)
  84.4304754621
  ```

- **Method:** It returns monthly cooling degree days by Hitchin.

### `WIND_SPEED_POWER_LAW`

- **In plain words:** Returns wind speed at a height using a power law.
- **Call:** `=ENERGYBASIC.WIND_SPEED_POWER_LAW(speed_ref, z_ref, z, alpha)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_ref` | number | m/s | Reference speed | finite and nonnegative |
  | `z_ref` | number | m | Reference height | finite and positive |
  | `z` | number | m | Target height | finite and positive |
  | `alpha` | number | none | Exponent | finite and nonnegative, dimensionless |

- **Result:** number. Wind speed in m/s.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.WIND_SPEED_POWER_LAW(5,10,30,0.25)
  6.58037006476
  ```

- **Method:** It returns wind speed at a height using a power law.

### `WIND_SPEED_LOG_LAW`

- **In plain words:** Returns wind speed at a height using a logarithmic law.
- **Call:** `=ENERGYBASIC.WIND_SPEED_LOG_LAW(speed_ref, z_ref, z, z0)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_ref` | number | m/s | Reference speed | finite and nonnegative |
  | `z_ref` | number | m | Reference height | finite and greater than z0 |
  | `z` | number | m | Target height | finite and greater than z0 |
  | `z0` | number | m | Roughness length | finite and positive |

- **Result:** number. Wind speed in m/s.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.WIND_SPEED_LOG_LAW(5,10,30,0.1)
  6.19280313680
  ```

- **Method:** It returns wind speed at a height using a logarithmic law.

### `WIND_SPEED_SITE`

- **In plain words:** Returns site wind speed from meteorological wind.
- **Call:** `=ENERGYBASIC.WIND_SPEED_SITE(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_met` | number | m/s | Measured speed | finite and nonnegative |
  | `z_met` | number | m | Measurement height | finite and positive |
  | `alpha_met` | number | none | Measurement exponent | finite and nonnegative, dimensionless |
  | `delta_met` | number | m | Measurement boundary height | finite and positive |
  | `z` | number | m | Site height | finite and positive |
  | `alpha` | number | none | Site exponent | finite and nonnegative, dimensionless |
  | `delta` | number | m | Site boundary height | finite and positive |

- **Result:** number. Wind speed in m/s.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.WIND_SPEED_SITE(5,10,0.14,270,30,0.25,460)
  4.00822218137
  ```

- **Method:** It returns site wind speed from meteorological wind.

### `WIND_PRESSURE_AT_HEIGHT`

- **In plain words:** Returns wind pressure at the target height.
- **Call:** `=ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT(rho, cp, speed_ref, z_ref, z, alpha)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m^3 | Density | finite and positive |
  | `cp` | number | none | Pressure coefficient | finite, dimensionless |
  | `speed_ref` | number | m/s | Reference speed | finite and nonnegative |
  | `z_ref` | number | m | Reference height | finite and positive |
  | `z` | number | m | Target height | finite and positive |
  | `alpha` | number | none | Exponent | finite and nonnegative, dimensionless |

- **Result:** number. Pressure in Pa.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.WIND_PRESSURE_AT_HEIGHT(1.2,0.6,5,10,30,0.25)
  15.5884572681
  ```

- **Method:** It returns wind pressure at the target height.

### `ACH_FROM_DECAY`

- **In plain words:** Returns air changes from tracer decay.
- **Call:** `=ENERGYBASIC.ACH_FROM_DECAY(c0, c1, c_out, dt)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c0` | number | consistent units | Initial concentration | finite and greater than c_out |
  | `c1` | number | the same units | Final concentration | finite and greater than c_out |
  | `c_out` | number | the same units | Background concentration | finite |
  | `dt` | number | hours for ACH | Elapsed time | finite and positive |

- **Result:** number. Air changes per time unit.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.ACH_FROM_DECAY(1000,600,400,1)
  1.09861228867
  ```

- **Method:** It returns air changes from tracer decay.

### `ACH_FROM_CONSTANT_INJECTION`

- **In plain words:** Returns air changes from steady tracer injection.
- **Call:** `=ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION(rate, conc, c_out, volume)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | number | concentration times volume/time | Injection rate | finite and positive |
  | `conc` | number | consistent units | Steady concentration | finite and greater than c_out |
  | `c_out` | number | the same units | Background concentration | finite |
  | `volume` | number | the volume unit of rate | Volume | finite and positive |

- **Result:** number. Air changes per time unit.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.ACH_FROM_CONSTANT_INJECTION(5,600,400,200)
  0.000125000000000
  ```

- **Method:** It returns air changes from steady tracer injection.

### `DEGREE_DAYS_HITCHIN_MONTHS`

- **In plain words:** Returns total Hitchin degree days for monthly rows.
- **Call:** `=ENERGYBASIC.DEGREE_DAYS_HITCHIN_MONTHS(months, base, k, kind)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `months` | range | none | Nonempty rows [mean | days], finite mean in degrees and positive days |
  | `base` | number | degrees | Base temperature | finite |
  | `k` | number | inverse degrees | Coefficient | finite and positive |
  | `kind` | number | none | Kind code | 0 heating, 1 cooling; finite whole number |

- **Result:** number. Total degree days in temperature-days.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.DEGREE_DAYS_HITCHIN_MONTHS({5,31;6,28;8,31},15.5,1,0)
  824.157538716
  ```

- **Method:** It returns total Hitchin degree days for monthly rows.

### `ACH_FROM_DECAY_SERIES`

- **In plain words:** Returns air changes from a tracer decay series.
- **Call:** `=ENERGYBASIC.ACH_FROM_DECAY_SERIES(times, conc, c_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `times` | range | none | At least two finite increasing times | in hours for ACH, read row by row |
  | `conc` | range | none | Matching concentrations | finite and greater than c_out, read row by row |
  | `c_out` | number | concentration units | Background concentration | finite |

- **Result:** number. Air changes per time unit.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.ACH_FROM_DECAY_SERIES({0;0.5;1;1.5},{1000;800;650;520},400)
  1.05966347331
  ```

- **Method:** It returns air changes from a tracer decay series.

### `DEGREE_DAY_REGRESSION`

- **In plain words:** Fits energy against degree days at a fixed base.
- **Call:** `=ENERGYBASIC.DEGREE_DAY_REGRESSION(t_mean, energy, base, kind)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | range | none | Nonempty finite temperature range in degrees | read row by row |
  | `energy` | range | none | Matching finite energy range in consistent units | read row by row |
  | `base` | number | degrees | Base temperature | finite |
  | `kind` | number | none | Kind code | 0 heating, 1 cooling; finite whole number |

- **Result:** range (spills over several cells). One row: intercept, slope, r_squared in energy, energy/degree and dimensionless units.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.DEGREE_DAY_REGRESSION({5;8;11;14},{900;700;500;300},15.5,0)
  200.000000000, 66.6666666667, 1.00000000000
  ```

- **Method:** Fits energy against degree days at a fixed base.

### `VARIABLE_BASE_FIT`

- **In plain words:** Fits the base temperature and energy regression.
- **Call:** `=ENERGYBASIC.VARIABLE_BASE_FIT(t_mean, energy, kind, base_lo, base_hi, steps)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | range | none | Nonempty finite temperature range in degrees | read row by row |
  | `energy` | range | none | Matching finite energy range in consistent units | read row by row |
  | `kind` | number | none | Kind code | 0 heating, 1 cooling; finite whole number |
  | `base_lo` | number | degrees | Lower base | finite |
  | `base_hi` | number | degrees | Upper base | finite and greater than base_lo |
  | `steps` | number | none | Positive whole number of grid intervals | see meaning |

- **Result:** range (spills over several cells). One row: base, intercept, slope, r_squared in degrees, energy, energy/degree and dimensionless units.
- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. An input is not finite or is outside the limits in the Inputs table, or the result is not finite. Correct the input in the cell. `#VALUE!` when a range has the wrong shape or a code is not a valid choice. Correct the range or the code.
- **Example:**

  ```text
  =ENERGYBASIC.VARIABLE_BASE_FIT({5;8;11;14},{900;700;500;300},0,12,18,7)
  15.4285714286, 204.761904762, 66.6666666667, 1.00000000000
  ```

- **Method:** Fits the base temperature and energy regression.

### `FIVE_R1C_STEP_CN`

- **In plain words:** Steps the ISO 13790 5R1C model with the Crank-Nicolson scheme.
- **Call:** `=ENERGYBASIC.FIVE_R1C_STEP_CN(building, dt, mass, input)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `building` | Six fields: h_ve, h_is, h_w, h_ms, h_em (W/K) and c_m (J/K). |
  | `dt` | Time step, finite and positive, in s. |
  | `mass` | Mass temperature at the start of the step, finite, in degrees. |
  | `input` | Five fields: t_sup, t_ext (degrees) and phi_air, phi_surface, phi_mass (W). |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.FIVE_R1C_STEP_CN({100,50,40,300,60,3600000},3600,20,{20,0,100,50,200})
  18.5125568852, 19.2562784426, 17.4827237485, 19.8275745828
  ```

### `FIVE_R1C_STEP_EXACT`

- **In plain words:** Steps the ISO 13790 5R1C model with the exact mass node solution.
- **Call:** `=ENERGYBASIC.FIVE_R1C_STEP_EXACT(building, dt, mass, input)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `building` | Six fields: h_ve, h_is, h_w, h_ms, h_em (W/K) and c_m (J/K). |
  | `dt` | Time step, finite and positive, in s. |
  | `mass` | Mass temperature at the start of the step, finite, in degrees. |
  | `input` | Five fields: t_sup, t_ext (degrees) and phi_air, phi_surface, phi_mass (W). |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.FIVE_R1C_STEP_EXACT({100,50,40,300,60,3600000},3600,20,{20,0,100,50,200})
  18.5142094560, 19.2423829525, 17.4715577297, 19.8238525766
  ```

### `FIVE_R1C_DEMAND_CN`

- **In plain words:** Returns the heat flow that holds the air at a set point over one Crank-Nicolson 5R1C step.
- **Call:** `=ENERGYBASIC.FIVE_R1C_DEMAND_CN(building, dt, mass, input, set_air)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `building` | Six fields: h_ve, h_is, h_w, h_ms, h_em (W/K) and c_m (J/K). |
  | `dt` | Time step, finite and positive, in s. |
  | `mass` | Mass temperature at the start of the step, finite, in degrees. |
  | `input` | Five fields: t_sup, t_ext (degrees) and phi_air, phi_surface, phi_mass (W). |
  | `set_air` | Air set temperature, finite, in degrees. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.FIVE_R1C_DEMAND_CN({100,50,40,300,60,3600000},3600,20,{20,0,100,50,200},21)
  167.533718690
  ```

### `ISO13790_GAIN_SPLIT`

- **In plain words:** Splits internal and solar gains into the air, surface and mass shares.
- **Call:** `=ENERGYBASIC.ISO13790_GAIN_SPLIT(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `phi_int` | Internal gains, finite, in W. |
  | `phi_sol` | Solar gains, finite, in W. |
  | `air_fraction` | Share of the internal gains that goes to the air, from 0 to 1. |
  | `a_m` | Effective mass area in m2. |
  | `a_t` | Total internal surface area in m2. |
  | `h_w` | Window conductance in W/K. |
  | `h_surface` | Coefficient that links the room air to the surface node for the gains, in W/(m2 K); the value for this input is 9.1 (Michalak, Energies 15(11):4175, Eq. 11), not 3.45, which is the coefficient from air to surface. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.ISO13790_GAIN_SPLIT(500,300,0.5,50,100,40,9.1)
  250.000000000, 250.824175824, 275.000000000
  ```

### `RC_NETWORK_STEADY`

- **In plain words:** Returns the steady node temperatures of an N-node RC network.
- **Call:** `=ENERGYBASIC.RC_NETWORK_STEADY(capacitance, g_out, g, t_out, heat)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `capacitance` | Node heat capacities, one row or column of 1 to 8 values, in J/K. |
  | `g_out` | Node conductances to outside, one row or column, in W/K. |
  | `g` | Symmetric node-to-node conductance matrix with zero diagonal, in W/K. |
  | `t_out` | Outside temperature, finite, in degrees. |
  | `heat` | Node heat inputs, one row or column, in W. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.RC_NETWORK_STEADY({1000000;2000000},{10;20},{0,30;30,0},0,{100;0})
  4.54545454545, 2.72727272727
  ```

### `RC_NETWORK_TIME_CONSTANTS`

- **In plain words:** Returns the time constants of an N-node RC network.
- **Call:** `=ENERGYBASIC.RC_NETWORK_TIME_CONSTANTS(capacitance, g_out, g)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `capacitance` | Node heat capacities, one row or column of 1 to 8 values, in J/K. |
  | `g_out` | Node conductances to outside, one row or column, in W/K. |
  | `g` | Symmetric node-to-node conductance matrix with zero diagonal, in W/K. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.RC_NETWORK_TIME_CONSTANTS({1000000;2000000},{10;20},{0,30;30,0})
  100000.000000, 18181.8181818
  ```

### `RC_NETWORK_STEP_EXACT`

- **In plain words:** Steps an N-node RC network with the exact solution.
- **Call:** `=ENERGYBASIC.RC_NETWORK_STEP_EXACT(capacitance, g_out, g, dt, state, t_out, heat)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `capacitance` | Node heat capacities, one row or column of 1 to 8 values, in J/K. |
  | `g_out` | Node conductances to outside, one row or column, in W/K. |
  | `g` | Symmetric node-to-node conductance matrix with zero diagonal, in W/K. |
  | `dt` | Time step, finite, in s. |
  | `state` | Node temperatures at the start of the step, one row or column, in degrees. |
  | `t_out` | Outside temperature, finite, in degrees. |
  | `heat` | Node heat inputs, one row or column, in W. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.RC_NETWORK_STEP_EXACT({1000000;2000000},{10;20},{0,30;30,0},3600,{10;10},0,{100;0})
  9.98200213457, 9.65540186755
  ```

### `RC_NETWORK_STEP_CN`

- **In plain words:** Steps an N-node RC network with the Crank-Nicolson scheme.
- **Call:** `=ENERGYBASIC.RC_NETWORK_STEP_CN(capacitance, g_out, g, dt, state, t_out, heat)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `capacitance` | Node heat capacities, one row or column of 1 to 8 values, in J/K. |
  | `g_out` | Node conductances to outside, one row or column, in W/K. |
  | `g` | Symmetric node-to-node conductance matrix with zero diagonal, in W/K. |
  | `dt` | Time step, finite, in s. |
  | `state` | Node temperatures at the start of the step, one row or column, in degrees. |
  | `t_out` | Outside temperature, finite, in degrees. |
  | `heat` | Node heat inputs, one row or column, in W. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.RC_NETWORK_STEP_CN({1000000;2000000},{10;20},{0,30;30,0},3600,{10;10},0,{100;0})
  9.98262396070, 9.65505344205
  ```

### `HEATING_ENERGY_YEAR`

- **In plain words:** Returns the heating energy of a building for a year in one row. The row has 29 values: base temperature, 12 monthly degree days, degree days of the year, 12 monthly energies, energy of the year, heat of the year (kWh) and mean power (W). It takes plain numbers. For measured inputs use `DEGREE_DAY_ENERGY_U`, `BALANCE_POINT_U` and `HDD_MONTHLY_ERBS_U`.
- **Call:** `=ENERGYBASIC.HEATING_ENERGY_YEAR(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `mean_temperatures` | Twelve monthly mean outside temperatures, one row or column, in degrees. |
  | `daily_sigmas` | Twelve monthly standard deviations of the daily mean, one row or column, nonnegative, in degrees. |
  | `leap_year` | Leap year flag: 0 or 1; finite whole number. |
  | `t_set` | Set temperature, finite, in degrees. |
  | `gains` | Mean gains, finite, in W. |
  | `ua` | Heat loss coefficient, finite and greater than zero, in W/K. |
  | `efficiency` | Dimensionless efficiency, finite and greater than zero; may exceed one. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value. `#VALUE!` when a range has the wrong shape.

- **Example:**

  ```text
  =ENERGYBASIC.HEATING_ENERGY_YEAR({0.5,1.5,5,9,14,17,19,18.5,14.5,9.5,4.5,1.5},{3,3,3,3,3,3,3,3,3,3,3,3},0,20,500,200,0.9)
  17.5000000000, 531.735565376, 452.201250499, 399.058679444, 278.113333405, 169.391020649, 108.308250158, 84.2028109450, 90.9734865809, 152.480880515, 275.368659881, 399.563237506, 501.783211132, 3443.18038609, 2835.92301534, 2411.74000266, 2128.31295703, 1483.27111149, 903.418776795, 577.644000841, 449.081658374, 485.191928431, 813.231362748, 1468.63285270, 2131.00393336, 2676.17712604, 18363.6287258, 16527.2658532, 1886.67418416
  ```

- **Method:** The base temperature is the set temperature less the gains over the heat loss coefficient. Each month has its degree days from the monthly mean and sigma. Energy is heat over efficiency.

### `HEATING_ENERGY_FROM_DEGREE_DAYS`

- **In plain words:** Returns the heat and the energy of a year from its degree days. It takes plain numbers.
- **Call:** `=ENERGYBASIC.HEATING_ENERGY_FROM_DEGREE_DAYS(degree_days_year, ua, efficiency)`
- **Inputs:**

  | Name | Meaning, unit and limits |
  |---|---|
  | `degree_days_year` | Degree days of the year, finite and at least zero, in K days. |
  | `ua` | Heat loss coefficient, finite and greater than zero, in W/K. |
  | `efficiency` | Dimensionless efficiency, finite and greater than zero; may exceed one. |

- **Errors:** `#NUM!` when an input is not valid or the result has no finite value.

- **Example:**

  ```text
  =ENERGYBASIC.HEATING_ENERGY_FROM_DEGREE_DAYS(3443.18038609,200,0.9)
  16527.2658532, 18363.6287258
  ```

## Uncertainty

Everything above is the plain call. It does not change. This section is only for people who measured their inputs and want to know how sure the result is.

Every function that takes numbers has a second function with `_U` at the end of its name. The name has to be different, because a cell holds one number and the plain function can give only one number. The arguments are the inputs in the same order, and then one standard deviation for each input in the same order. A standard deviation has the unit of its input. For a temperature it is a difference. An empty standard deviation cell counts as 0. A standard deviation of 0 means the input is exact.

The result is a row of three cells: the value, the standard deviation of the value (`std_dev`), and a note. The value has the same bits as the result of the plain function. The note cell is empty, or it has a warning as text. The warning `near_limit: base` means that an input, plus or minus 2 standard deviations, leaves its valid range. The full result is still given. A function with more than one output gives one row for each output. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A refused call, such as a standard deviation that is negative or not finite, shows the error that the add-in uses for bad input, and the hover message names `std_dev`.

The plain and the uncertain call side by side. The minimum is 5, the maximum is 20 and the base is 15.5, each with a standard deviation of 0.5:

```text
=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)
4.125
=ENERGYBASIC.HDD_MET_OFFICE_U(5,20,15.5,0.5,0.5,0.5)
4.125   0.467707173347   (empty note)
```

The functions are ``BALANCE_POINT`, `DEGREE_DAY_ENERGY`, `UA_FROM_ENERGY`, `HDD_SINGLE_TRIANGLE`, `CDD_SINGLE_TRIANGLE`, `HDD_DOUBLE_TRIANGLE`, `CDD_DOUBLE_TRIANGLE`, `HDD_MEAN`, `CDD_MEAN`, `HDD_MET_OFFICE`, `CDD_MET_OFFICE`, `SHERMAN_GRIMSRUD_FLOW`, `ENHANCED_FLOW`, `AIR_CHANGES_PER_HOUR`, `ACH_FROM_DECAY`, `ACH_FROM_CONSTANT_INJECTION`, `ISO13790_GAIN_SPLIT`, `HDD_MONTHLY_ERBS`, `CDD_MONTHLY_ERBS`, `HDD_MONTHLY_HITCHIN`, `CDD_MONTHLY_HITCHIN`, `STACK_PRESSURE`, `WIND_PRESSURE`, `WIND_SPEED_POWER_LAW`, `WIND_SPEED_LOG_LAW`, `WIND_SPEED_SITE`, `WIND_PRESSURE_AT_HEIGHT`, `POWER_LAW_FLOW`, `LEAKAGE_AREA`, `SUPERPOSE_FLOWS`, `RC1_TIME_CONSTANT`, `RC1_STEADY`, `RC1_STEP`, `RC1_HEAT_FOR_SETPOINT`, `HDD_SINGLE_SINE`, `CDD_SINGLE_SINE`, `HDD_DOUBLE_SINE`, `CDD_DOUBLE_SINE`, `CDD_SINGLE_SINE_HORIZONTAL`, `CDD_SINGLE_SINE_VERTICAL`, `CDD_DOUBLE_SINE_HORIZONTAL`, `CDD_DOUBLE_SINE_VERTICAL`` with the suffix `_U`. There are 42 of them. They are the functions of the sections above whose inputs are all numbers. The functions that take ranges or networks have no `_U` function. All of the functions of this library that the uncertainty scope marks as in scope exist in Excel, so none is missing here.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| Invalid input (`InvalidInput`, status kind 1) | `#NUM!` | The error message with the failing field and the reason. |
| No finite or defined result (`NoValue`, kind 2), including overflow | `#NUM!` | The error message with the reason. |
| Bad call (100), including a wrong row shape or an invalid kind or method code | `#VALUE!` | The error message with the field and the reason. |

Hover over the cell to read `status_name (code N): field: reason`. The check reports the first failing input in argument order. A network that is not connected, a fit with no pressure spread, or an overflow can fail even when each input is valid. No function gives `#N/A`.

## Number types

Excel passes each number as a double (64-bit floating point number). A range is a block of cells. The library reads the cells row by row. A range result spills into the cells next to the formula. The library has no single precision (32-bit) form in Excel. The results have the same bits as the Rust library for the same inputs.

## Accuracy

The library was compared with independent high-precision calculations and with the scipy and numpy packages. The Excel functions give the same bits as the Rust library. A test replays the compared cases through the Excel binding code and checks that the bits are equal. The full accuracy report is in the [validation report](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json).

## Release notes

Newest first. There is no dated Excel release. The Office add-in and the XLL are in this repository only, and in no package registry. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

- **Unreleased:** Excel: build it from a checkout, as the install steps show. The Office add-in has 60 functions. The XLL has 36 functions. Each function that takes numbers has a `_U` form with standard deviations; see Uncertainty.
- The Rust library 0.1.1 (2026-12-08) is the base of the Excel functions. The results have the same bits.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

These notes are for people who build or change the add-in. The page [Excel XLL](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel-xll.md) holds the notes for the native add-in.

### How it works

The shared runtime page `excel/src/functions.html` loads Office.js and compiled `register.js`.
After `Office.onReady`, registration loads the adjacent wasm module, calls `setEngine`, installs
`CustomFunctions.Error` and associates every id. Range adapters shape inputs for `engine().f64`.

`node excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from
`excel/src/` JSDoc; `--check` verifies it. The manifest provides namespace and resource URLs.
The build compiles TypeScript and copies the page, manifest, metadata, wrapper and wasm,
preserving relative paths. Rust calls pass through `wasm/`, `capi/` and the core crate's `libm`.
The wrapper copies results/errors from reused storage; one wasm instance serves one thread.

### Build and sideload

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

### Lint and tests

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

### Example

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

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
