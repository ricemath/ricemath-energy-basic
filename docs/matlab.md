# ricemath.energybasic, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

`ricemath.energybasic` is the MATLAB and Octave package of this library. It is a set of functions. All calls use real numbers. Each call works on one number or on whole arrays.

## Install

This package is in this repository only. It is in no package registry and it has no File Exchange upload. Build it from a checkout.

Supported:

- Octave 8 or later, with the Octave development tool `mkoctfile`. The gate builds and tests this way on Linux.
- MATLAB R2018a or later, with a configured C compiler. The gate does not run the MATLAB build.
- Rust and Python 3 for the build. A built package needs neither.
- The compiled gateway (a MEX file) is specific to one operating system, one processor type and one Octave version. Build it again for another host.

### Build with Octave

Run these commands from the checkout root. They build the C library and the gateway.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_energybasic_mex.mex
```

Then make the functions available in Octave. This is the import line:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.energybasic.version()
```

To build an Octave package archive and install it, run this from the checkout root:

```octave
addpath(fullfile(pwd, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_energybasic_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-energybasic');
```

`build_pkg` makes `ricemath-energybasic-0.1.1.tar.gz` in `out_dir`. Use an output folder outside the checkout. The install step needs no compiler. `pkg install -local` adds the package to your user package list.

### Build with MATLAB

Build the C library as above. On Linux, run this in MATLAB from the checkout root:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_energy_basic_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_energybasic_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Change the library names and link flags for other operating systems. MATLAB uses the checkout paths directly. The archive builder is for Octave only.

### Differences between MATLAB and Octave

- Octave: you can build a package archive with `build_pkg` and load it with `pkg load`. MATLAB has no archive. It uses `addpath`.
- Octave: the build tool is `mkoctfile --mex`. MATLAB: the build tool is `mex`.
- The gate runs the Octave build and the Octave tests. It does not run MATLAB.
- The functions, the results and the error identifiers are the same in both.

## Quick start

This program gets four results and a fit. The last call fails on purpose and shows the error struct. The file is `matlab/examples/example.m`. Set the paths above first. The tests check the program text and its output.

```matlab
% EXAMPLE Compute degree days, energy, air changes and a thermal step.
% Copyright (c) 2026 Kevin J. Rice
hdd = ricemath.energybasic.hdd_met_office(5, 20, 15.5);
fprintf('hdd_met_office %.12g\n', hdd);
energy = ricemath.energybasic.degree_day_energy(100, hdd, 0.9);
fprintf('degree_day_energy %.12g\n', energy);
ach = ricemath.energybasic.air_changes_per_hour(0.05, 300);
fprintf('air_changes_per_hour %.12g\n', ach);
temperature = ricemath.energybasic.rc1_step(0.1, 1000, 60, 20, 0, 200);
fprintf('rc1_step %.12g\n', temperature);
fit = ricemath.energybasic.power_law_fit([4, 16, 64], [4, 8, 16]);
fprintf('power_law_fit %.12g %.12g %.12g\n', fit);
[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18);
fprintf('error status=%.12g kind=%s field=%s reason=%s empty=%.12g\n', ...
        err.status, err.kind_name, err.field, err.reason, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
hdd_met_office 4.125
degree_day_energy 11000
air_changes_per_hour 0.6
rc1_step 20
power_law_fit 2 0.5 1
error status=513 kind=invalid_input field=t_max reason=must be at least t_min empty=1
```

The next program uses one output. A failed call then throws an error. The program catches it and prints its identifier:

```matlab
try
    ricemath.energybasic.hdd_mean(10, 5, 18);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:energybasic:invalid_input
```

## Functions

All calls use full real numeric inputs. The library does no unit conversion. Use consistent units. Use absolute temperatures (for example kelvin) for the stack equations. The [C API page](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) gives the limits of the core inputs.

- A scalar function takes arrays of any size. It broadcasts singleton dimensions, also empty ones. Its result has the broadcast shape.
- A slice function takes a list of values as a row or a column vector, with scalar parameters. It does not broadcast. Fixed-size and list results are columns.
- In the table, each calculation has a single-precision twin. MATLAB picks it for you (see Number types).

`kind` is 0 for heating, 1 for cooling. `method` is 0 for mean, 1 for Met Office, 2 for single sine. Selectors and `steps` are integer-valued numeric scalars. `net` is `[c_air c_mass g_air_out g_air_mass g_mass_out]`; `state` is `[air mass]`. `days` and `months` are flat adjacent `[minimum maximum]`
and `[mean days]` pairs; `leaks` is flat adjacent `[height coefficient exponent]` triples. Simulation slices have matching lengths. `temperature_bins` receives initial hours and returns updated hours without mutating the input.

The table is the index of all calls. Each name in the first column links to its section.

| Section | C export (double) | MATLAB call (arguments in order) | Result |
|---|---|---|---|

| table only | `rm_energybasic_degree_day_regression` | `ricemath.energybasic.degree_day_regression(t_mean, energy, base, kind)` | [intercept; slope; r_squared] |
| table only | `rm_energybasic_variable_base_fit` | `ricemath.energybasic.variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)` | [base; intercept; slope; r_squared] |
| table only | `rm_energybasic_ach_from_decay_series` | `ricemath.energybasic.ach_from_decay_series(times, conc, c_out)` | Scalar |
| table only | `rm_energybasic_degree_days_hitchin_months` | `ricemath.energybasic.degree_days_hitchin_months(months, base, k, kind)` | Scalar |
| [two_node_steady](#two_node_steady) | `rm_energybasic_two_node_steady` | `ricemath.energybasic.two_node_steady(net, t_out, q_air, q_mass)` | [air; mass] |
| [two_node_time_constants](#two_node_time_constants) | `rm_energybasic_two_node_time_constants` | `ricemath.energybasic.two_node_time_constants(net)` | [long; short] |
| [two_node_step](#two_node_step) | `rm_energybasic_two_node_step` | `ricemath.energybasic.two_node_step(net, dt, state, t_out, q_air, q_mass)` | [air; mass] |
| [power_law_fit](#power_law_fit) | `rm_energybasic_power_law_fit` | `ricemath.energybasic.power_law_fit(dp, q)` | [c; n; r_squared] (log-space fit) |
| [hdd_hourly](#hdd_hourly) | `rm_energybasic_hdd_hourly` | `ricemath.energybasic.hdd_hourly(temps, base)` | Scalar |
| [cdd_hourly](#cdd_hourly) | `rm_energybasic_cdd_hourly` | `ricemath.energybasic.cdd_hourly(temps, base)` | Scalar |
| [degree_day_sum](#degree_day_sum) | `rm_energybasic_degree_day_sum` | `ricemath.energybasic.degree_day_sum(days, base, kind, method)` | Scalar |
| [hdd_mean](#hdd_mean) | `rm_energybasic_hdd_mean` | `ricemath.energybasic.hdd_mean(t_min, t_max, base)` | Scalar |
| [cdd_mean](#cdd_mean) | `rm_energybasic_cdd_mean` | `ricemath.energybasic.cdd_mean(t_min, t_max, base)` | Scalar |
| [hdd_met_office](#hdd_met_office) | `rm_energybasic_hdd_met_office` | `ricemath.energybasic.hdd_met_office(t_min, t_max, base)` | Scalar |
| [cdd_met_office](#cdd_met_office) | `rm_energybasic_cdd_met_office` | `ricemath.energybasic.cdd_met_office(t_min, t_max, base)` | Scalar |
| [hdd_single_sine](#hdd_single_sine) | `rm_energybasic_hdd_single_sine` | `ricemath.energybasic.hdd_single_sine(t_min, t_max, base)` | Scalar |
| [cdd_single_sine](#cdd_single_sine) | `rm_energybasic_cdd_single_sine` | `ricemath.energybasic.cdd_single_sine(t_min, t_max, base)` | Scalar |
| [hdd_double_sine](#hdd_double_sine) | `rm_energybasic_hdd_double_sine` | `ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)` | Scalar |
| [cdd_double_sine](#cdd_double_sine) | `rm_energybasic_cdd_double_sine` | `ricemath.energybasic.cdd_double_sine(t_min, t_max, t_min_next, base)` | Scalar |
| table only | `rm_energybasic_cdd_single_sine_horizontal` | `ricemath.energybasic.cdd_single_sine_horizontal(t_min, t_max, base, upper)` | Scalar |
| table only | `rm_energybasic_cdd_single_sine_vertical` | `ricemath.energybasic.cdd_single_sine_vertical(t_min, t_max, base, upper)` | Scalar |
| table only | `rm_energybasic_cdd_double_sine_horizontal` | `ricemath.energybasic.cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)` | Scalar |
| table only | `rm_energybasic_cdd_double_sine_vertical` | `ricemath.energybasic.cdd_double_sine_vertical(t_min, t_max, t_min_next, base, upper)` | Scalar |
| [hdd_monthly_erbs](#hdd_monthly_erbs) | `rm_energybasic_hdd_monthly_erbs` | `ricemath.energybasic.hdd_monthly_erbs(t_mean, sigma, base, days)` | Scalar |
| [cdd_monthly_erbs](#cdd_monthly_erbs) | `rm_energybasic_cdd_monthly_erbs` | `ricemath.energybasic.cdd_monthly_erbs(t_mean, sigma, base, days)` | Scalar |
| [balance_point](#balance_point) | `rm_energybasic_balance_point` | `ricemath.energybasic.balance_point(t_set, gains, ua)` | Scalar |
| [degree_day_energy](#degree_day_energy) | `rm_energybasic_degree_day_energy` | `ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)` | Scalar |
| [ua_from_energy](#ua_from_energy) | `rm_energybasic_ua_from_energy` | `ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)` | Scalar |
| [rc1_time_constant](#rc1_time_constant) | `rm_energybasic_rc1_time_constant` | `ricemath.energybasic.rc1_time_constant(r, c)` | Scalar |
| [rc1_steady](#rc1_steady) | `rm_energybasic_rc1_steady` | `ricemath.energybasic.rc1_steady(r, t_out, q)` | Scalar |
| [rc1_step](#rc1_step) | `rm_energybasic_rc1_step` | `ricemath.energybasic.rc1_step(r, c, dt, t0, t_out, q)` | Scalar |
| [rc1_heat_for_setpoint](#rc1_heat_for_setpoint) | `rm_energybasic_rc1_heat_for_setpoint` | `ricemath.energybasic.rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)` | Scalar |
| [sherman_grimsrud_flow](#sherman_grimsrud_flow) | `rm_energybasic_sherman_grimsrud_flow` | `ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)` | Scalar |
| [enhanced_flow](#enhanced_flow) | `rm_energybasic_enhanced_flow` | `ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)` | Scalar |
| [air_changes_per_hour](#air_changes_per_hour) | `rm_energybasic_air_changes_per_hour` | `ricemath.energybasic.air_changes_per_hour(flow, volume)` | Scalar |
| [stack_pressure](#stack_pressure) | `rm_energybasic_stack_pressure` | `ricemath.energybasic.stack_pressure(rho_out, g, height, t_in, t_out)` | Scalar |
| [wind_pressure](#wind_pressure) | `rm_energybasic_wind_pressure` | `ricemath.energybasic.wind_pressure(rho, cp, speed)` | Scalar |
| [power_law_flow](#power_law_flow) | `rm_energybasic_power_law_flow` | `ricemath.energybasic.power_law_flow(c, n, dp)` | Scalar |
| [leakage_area](#leakage_area) | `rm_energybasic_leakage_area` | `ricemath.energybasic.leakage_area(c, n, dp_ref, rho, cd)` | Scalar |
| [superpose_flows](#superpose_flows) | `rm_energybasic_superpose_flows` | `ricemath.energybasic.superpose_flows(q_stack, q_wind, n, b)` | Scalar |
| table only | `rm_energybasic_hdd_single_triangle` | `ricemath.energybasic.hdd_single_triangle(t_min, t_max, base)` | Scalar |
| table only | `rm_energybasic_hdd_double_triangle` | `ricemath.energybasic.hdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| table only | `rm_energybasic_cdd_single_triangle` | `ricemath.energybasic.cdd_single_triangle(t_min, t_max, base)` | Scalar |
| table only | `rm_energybasic_cdd_double_triangle` | `ricemath.energybasic.cdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| table only | `rm_energybasic_ach_from_decay` | `ricemath.energybasic.ach_from_decay(c0, c1, c_out, dt)` | Scalar |
| table only | `rm_energybasic_ach_from_constant_injection` | `ricemath.energybasic.ach_from_constant_injection(rate, conc, c_out, volume)` | Scalar |
| table only | `rm_energybasic_hdd_monthly_hitchin` | `ricemath.energybasic.hdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| table only | `rm_energybasic_cdd_monthly_hitchin` | `ricemath.energybasic.cdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| table only | `rm_energybasic_wind_speed_power_law` | `ricemath.energybasic.wind_speed_power_law(speed_ref, z_ref, z, alpha)` | Scalar |
| table only | `rm_energybasic_wind_speed_log_law` | `ricemath.energybasic.wind_speed_log_law(speed_ref, z_ref, z, z0)` | Scalar |
| table only | `rm_energybasic_wind_speed_site` | `ricemath.energybasic.wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)` | Scalar |
| table only | `rm_energybasic_wind_pressure_at_height` | `ricemath.energybasic.wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)` | Scalar |
| table only | `rm_energybasic_neutral_level` | `ricemath.energybasic.neutral_level(leaks, rho_out, g, t_in, t_out)` | Scalar |
| table only | `rm_energybasic_degree_days_from_bins` | `ricemath.energybasic.degree_days_from_bins(bin_temps, hours, base, kind)` | Scalar |
| table only | `rm_energybasic_bin_energy` | `ricemath.energybasic.bin_energy(bin_temps, hours, ua, balance, efficiency)` | Scalar |
| table only | `rm_energybasic_rc1_simulate` | `ricemath.energybasic.rc1_simulate(r, c, dt, t0, t_out, q)` | temperature per step |
| table only | `rm_energybasic_rc1_heat_for_setpoints` | `ricemath.energybasic.rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set)` | heat per step |
| table only | `rm_energybasic_temperature_bins` | `ricemath.energybasic.temperature_bins(temps, lowest, width, out)` | updated hours per bin (column copy) |
| table only | `rm_energybasic_stack_flows` | `ricemath.energybasic.stack_flows(leaks, rho_out, g, t_in, t_out)` | [flow per opening; total inflow] |
| table only | `rm_energybasic_two_node_simulate` | `ricemath.energybasic.two_node_simulate(net, dt, state, t_out, q_air, q_mass)` | adjacent [air; mass] per step |
| table only | `rm_energybasic_version` | `ricemath.energybasic.version()` | Version text |

Calls marked "table only" are in the gateway. The Rust crate root does not export them. They follow the same rules for types, shapes and errors.

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `result = ricemath.energybasic.hdd_mean(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_mean(5, 15, 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
8
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `result = ricemath.energybasic.cdd_mean(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_mean(15, 25, 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
2
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `result = ricemath.energybasic.hdd_met_office(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_met_office(5, 20, 15.5);
fprintf('%s\n', mat2str(result, 12));
```

```text
4.125
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `result = ricemath.energybasic.cdd_met_office(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_met_office(15, 30, 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
5.25
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `result = ricemath.energybasic.hdd_single_sine(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_single_sine(5, 20, 15.5);
fprintf('%s\n', mat2str(result, 12));
```

```text
4.08098836314
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `result = ricemath.energybasic.cdd_single_sine(t_min, t_max, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | not below `t_min` |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_single_sine(15, 30, 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
5.08160675825
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `result = ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | finite |
| `t_min_next` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the next day | finite |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs.
- **Errors:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_double_sine(5, 20, 7, 15.5);
fprintf('%s\n', mat2str(result, 12));
```

```text
3.62436988304
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `result = ricemath.energybasic.cdd_double_sine(t_min, t_max, t_min_next, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the day | finite |
| `t_max` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | highest temperature of the day | finite |
| `t_min_next` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | lowest temperature of the next day | finite |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs.
- **Errors:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_double_sine(15, 30, 16, 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
5.20362089429
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `result = ricemath.energybasic.hdd_hourly(temps, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | real vector | temperature unit, one unit for all temperatures | hourly temperatures | at least one, all finite |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_hourly([10 12 15 20], 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.708333333333
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `result = ricemath.energybasic.cdd_hourly(temps, base)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | real vector | temperature unit, one unit for all temperatures | hourly temperatures | at least one, all finite |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_hourly([20 24 28 22], 18);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.916666666667
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `result = ricemath.energybasic.degree_day_sum(days, base, kind, method)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `days` | real vector, 2 elements per day | temperature unit | flat list of `[t_min t_max]` pairs, one pair for each day | at least one pair; t_max not below t_min; finite |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |
| `kind` | integer-valued scalar | none | 0 for heating, 1 for cooling | 0 or 1 |
| `method` | integer-valued scalar | none | 0 for mean, 1 for Met Office, 2 for single sine | 0, 1 or 2 |

- **Result:** real scalar or array with the broadcast shape of the inputs. The sum of the degree days of all days, in the unit of the inputs.
- **Errors:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.degree_day_sum([5 15 8 18], 18, 0, 1);
fprintf('%s\n', mat2str(result, 12));
```

```text
13
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `result = ricemath.energybasic.hdd_monthly_erbs(t_mean, sigma, base, days)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | mean temperature of the month | finite |
| `sigma` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |
| `days` | real vector, 2 elements per day | temperature unit | flat list of `[t_min t_max]` pairs, one pair for each day | at least one pair; t_max not below t_min; finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_monthly_erbs(8, 3, 15.5, 31);
fprintf('%s\n', mat2str(result, 12));
```

```text
262.526115314
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `result = ricemath.energybasic.cdd_monthly_erbs(t_mean, sigma, base, days)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | mean temperature of the month | finite |
| `sigma` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | base temperature | finite |
| `days` | real vector, 2 elements per day | temperature unit | flat list of `[t_min t_max]` pairs, one pair for each day | at least one pair; t_max not below t_min; finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_monthly_erbs(22, 3, 18, 31);
fprintf('%s\n', mat2str(result, 12));
```

```text
179.959632407
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `result = ricemath.energybasic.balance_point(t_set, gains, ua)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_set` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | wanted indoor temperature | finite |
| `gains` | real numeric scalar or array (double or single) | W | mean free heat from people | lights and sun, finite |
| `ua` | real numeric scalar or array (double or single) | W/K | heat loss coefficient | greater than 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. The balance point, in the temperature unit of `t_set`.
- **Errors:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.balance_point(20, 500, 250);
fprintf('%s\n', mat2str(result, 12));
```

```text
18
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `result = ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ua` | real numeric scalar or array (double or single) | W/K | heat loss coefficient | at least 0 |
| `degree_days` | real numeric scalar or array (double or single) | any consistent unit | degree days of the period | at least 0 |
| `efficiency` | real numeric scalar or array (double or single) | 0.9 | a plain number greater than 0 | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.degree_day_energy(250, 3000, 0.9);
fprintf('%s\n', mat2str(result, 12));
```

```text
20000000
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `result = ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | real numeric scalar or array (double or single) | Wh | energy used | at least 0 |
| `degree_days` | real numeric scalar or array (double or single) | any consistent unit | degree days of the same period | greater than 0 |
| `efficiency` | real numeric scalar or array (double or single) | none | a plain number greater than 0; it can be above 1 | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.ua_from_energy(20000, 800, 0.9);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.9375
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `result = ricemath.energybasic.stack_pressure(rho_out, g, height, t_in, t_out)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_out` | real numeric scalar or array (double or single) | kg/m^3 | outside air density | greater than 0 |
| `g` | real numeric scalar or array (double or single) | 9.81 m/s^2 | gravity | greater than 0 |
| `height` | real numeric scalar or array (double or single) | m | height above the neutral level | finite, can be negative |
| `t_in` | real numeric scalar or array (double or single) | kelvin | inside and outside absolute temperatures | greater than 0 |
| `t_out` | real numeric scalar or array (double or single) | kelvin | inside and outside absolute temperatures | greater than 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. A pressure difference, in pascals when you use the units above.
- **Errors:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.stack_pressure(1.2, 9.81, 5, 293.15, 273.15);
fprintf('%s\n', mat2str(result, 12));
```

```text
4.01569162545
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `result = ricemath.energybasic.wind_pressure(rho, cp, speed)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | real numeric scalar or array (double or single) | kg/m^3 | air density | greater than 0 |
| `cp` | real numeric scalar or array (double or single) | none | wind pressure coefficient | a plain number that you choose; it can be negative |
| `speed` | real numeric scalar or array (double or single) | m/s | wind speed | at least 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. A pressure difference, in pascals when you use the units above.
- **Errors:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.wind_pressure(1.2, 0.6, 5);
fprintf('%s\n', mat2str(result, 12));
```

```text
9
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `result = ricemath.energybasic.power_law_flow(c, n, dp)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real numeric scalar or array (double or single) | any consistent unit | flow coefficient | at least 0 |
| `n` | real numeric scalar or array (double or single) | none | exponent | greater than 0 and at most 1 |
| `dp` | real vector, at least 2 elements | Pa | pressure difference | finite, can be negative |

- **Result:** real scalar or array with the broadcast shape of the inputs. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.power_law_flow(0.05, 0.65, 4);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.123114441334
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `result = ricemath.energybasic.leakage_area(c, n, dp_ref, rho, cd)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real numeric scalar or array (double or single) | any consistent unit | flow coefficient | at least 0 |
| `n` | real numeric scalar or array (double or single) | none | exponent | greater than 0 and at most 1 |
| `dp_ref` | real numeric scalar or array (double or single) | 4 Pa | reference pressure difference | greater than 0 |
| `rho` | real numeric scalar or array (double or single) | any consistent unit | air density | greater than 0 |
| `cd` | real numeric scalar or array (double or single) | any consistent unit | discharge coefficient | greater than 0; use 1 for an effective leakage area |

- **Result:** real scalar or array with the broadcast shape of the inputs. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.leakage_area(0.05, 0.65, 4, 1.2, 1);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.0476820180966
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `result = ricemath.energybasic.superpose_flows(q_stack, q_wind, n, b)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_stack` | real numeric scalar or array (double or single) | any consistent unit | flow from the stack effect | at least 0 |
| `q_wind` | real numeric scalar or array (double or single) | any consistent unit | flow from the wind | at least 0, same unit |
| `n` | real numeric scalar or array (double or single) | none | flow exponent | greater than 0 and at most 1 |
| `b` | real numeric scalar or array (double or single) | none | interaction factor | finite, your own choice |

- **Result:** real scalar or array with the broadcast shape of the inputs. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.superpose_flows(0.03, 0.04, 0.65, 0.5);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.0636429015168
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `result = ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ela` | real numeric scalar or array (double or single) | any consistent unit | effective leakage area | at least 0 |
| `dt` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | indoor minus outdoor temperature | can be negative |
| `wind` | real numeric scalar or array (double or single) | any consistent unit | wind speed | at least 0 |
| `c_stack` | real numeric scalar or array (double or single) | any consistent unit | your coefficients for the stack and the wind effect | at least 0 |
| `c_wind` | real numeric scalar or array (double or single) | any consistent unit | your coefficients for the stack and the wind effect | at least 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. An air flow, in the flow unit of your coefficients.
- **Errors:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.sherman_grimsrud_flow(0.05, 10, 3, 0.0001, 0.0002);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.00264575131106
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `result = ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real numeric scalar or array (double or single) | any consistent unit | flow coefficient | at least 0 |
| `n` | real numeric scalar or array (double or single) | none | exponent | greater than 0 and at most 1 |
| `dt` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | indoor minus outdoor temperature | can be negative |
| `wind` | real numeric scalar or array (double or single) | any consistent unit | wind speed | at least 0 |
| `c_stack` | real numeric scalar or array (double or single) | any consistent unit | your coefficients | at least 0 |
| `c_wind` | real numeric scalar or array (double or single) | any consistent unit | your coefficients | at least 0 |
| `shelter` | real numeric scalar or array (double or single) | none | how much nearby objects slow the wind | at least 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. An air flow, in the flow unit of `c`.
- **Errors:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.enhanced_flow(0.05, 0.65, 10, 3, 0.0001, 0.0002, 0.5);
fprintf('%s\n', mat2str(result, 12));
```

```text
2.80318763443e-05
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `result = ricemath.energybasic.air_changes_per_hour(flow, volume)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | real numeric scalar or array (double or single) | m^3/s | air flow per second | at least 0 |
| `volume` | real numeric scalar or array (double or single) | m^3 | volume of the building | greater than 0, same volume unit |

- **Result:** real scalar or array with the broadcast shape of the inputs. Air changes per hour.
- **Errors:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.air_changes_per_hour(0.05, 300);
fprintf('%s\n', mat2str(result, 12));
```

```text
0.6
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `result = ricemath.energybasic.power_law_fit(dp, q)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | real vector, at least 2 elements | any consistent unit | measured pressure differences | at least 2, all finite and greater than 0, not all equal |
| `q` | real vector, same length as dp | any consistent unit | measured flows in the same order | same length, all finite and greater than 0 |

- **Result:** real column vector `[c; n; r_squared]` (3 elements). The fit is made in log space. `c` has the unit of `q`, `n` has no unit, `r_squared` is between 0 and 1.
- **Errors:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.power_law_fit([4 16 64], [4 8 16]);
fprintf('%s\n', mat2str(result, 12));
```

```text
[2;0.5;1]
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `result = ricemath.energybasic.rc1_time_constant(r, c)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric scalar or array (double or single) | K/W | thermal resistance | greater than 0 |
| `c` | real numeric scalar or array (double or single) | J/K | heat capacity | greater than 0 |

- **Result:** real scalar or array with the broadcast shape of the inputs. A time, in seconds when you use the units above.
- **Errors:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_time_constant(0.1, 1000);
fprintf('%s\n', mat2str(result, 12));
```

```text
100
```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `result = ricemath.energybasic.rc1_steady(r, t_out, q)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric scalar or array (double or single) | K/W | thermal resistance | greater than 0 |
| `t_out` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | outside temperature | finite |
| `q` | real vector, same length as dp | W | heat input | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. A temperature, in the unit of `t_out`.
- **Errors:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_steady(0.1, 0, 200);
fprintf('%s\n', mat2str(result, 12));
```

```text
20
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `result = ricemath.energybasic.rc1_step(r, c, dt, t0, t_out, q)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric scalar or array (double or single) | K/W | thermal resistance | greater than 0 |
| `c` | real numeric scalar or array (double or single) | J/K | heat capacity | greater than 0 |
| `dt` | real numeric scalar or array (double or single) | s | length of the step | at least 0 |
| `t0` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | start temperature | finite |
| `t_out` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | outside temperature | finite |
| `q` | real vector, same length as dp | W | heat input | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. The temperature at the end of the step, in the unit of `t0`.
- **Errors:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_step(0.1, 1000, 60, 20, 0, 200);
fprintf('%s\n', mat2str(result, 12));
```

```text
20
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `result = ricemath.energybasic.rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric scalar or array (double or single) | K/W | thermal resistance | greater than 0 |
| `c` | real numeric scalar or array (double or single) | J/K | heat capacity | greater than 0 |
| `dt` | real numeric scalar or array (double or single) | s | length of the step | greater than 0 |
| `t0` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | start temperature | finite |
| `t_out` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | outside temperature | finite |
| `t_set` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | wanted temperature at the end | finite |

- **Result:** real scalar or array with the broadcast shape of the inputs. A constant heat input, for example in W. A negative value means cooling.
- **Errors:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_heat_for_setpoint(0.1, 1000, 60, 20, 0, 21);
fprintf('%s\n', mat2str(result, 12));
```

```text
222.163692152
```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `result = ricemath.energybasic.two_node_steady(net, t_out, q_air, q_mass)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector, 5 elements | J/K for the capacities, W/K for the conductances | `[c_air c_mass g_air_out g_air_mass g_mass_out]`: the two-node model | c_air and c_mass greater than 0; the three conductances at least 0; each node has a path to the outside |
| `t_out` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | outside temperature | finite |
| `q_air` | real numeric scalar or array (double or single) | W | heat input to the air | finite |
| `q_mass` | real numeric scalar or array (double or single) | W | heat input to the mass | finite |

- **Result:** real column vector `[air; mass]` (2 elements), temperatures in the unit of `t_out`.
- **Errors:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
net = [1e6 5e6 50 100 20];
result = ricemath.energybasic.two_node_steady(net, 0, 200, 0);
fprintf('%s\n', mat2str(result, 12));
```

```text
[3;2.5]
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `result = ricemath.energybasic.two_node_time_constants(net)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector, 5 elements | J/K for the capacities, W/K for the conductances | `[c_air c_mass g_air_out g_air_mass g_mass_out]`: the two-node model | c_air and c_mass greater than 0; the three conductances at least 0; each node has a path to the outside |

- **Result:** real column vector `[long; short]` (2 elements), times in seconds when you use J/K and W/K.
- **Errors:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
net = [1e6 5e6 50 100 20];
result = ricemath.energybasic.two_node_time_constants(net);
fprintf('%s\n', mat2str(result, 12));
```

```text
[102662.064779;6087.9352207]
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `result = ricemath.energybasic.two_node_step(net, dt, state, t_out, q_air, q_mass)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector, 5 elements | J/K for the capacities, W/K for the conductances | `[c_air c_mass g_air_out g_air_mass g_mass_out]`: the two-node model | c_air and c_mass greater than 0; the three conductances at least 0; each node has a path to the outside |
| `dt` | real numeric scalar or array (double or single) | s | length of the step | at least 0 |
| `state` | real vector, 2 elements | unit of t_out | start temperatures `[air mass]` | finite |
| `t_out` | real numeric scalar or array (double or single) | temperature unit, one unit for all temperatures | outside temperature | finite |
| `q_air` | real numeric scalar or array (double or single) | W | heat inputs | finite |
| `q_mass` | real numeric scalar or array (double or single) | W | heat inputs | finite |

- **Result:** real column vector `[air; mass]` (2 elements), temperatures at the end of the step, in the unit of `t_out`.
- **Errors:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
net = [1e6 5e6 50 100 20];
result = ricemath.energybasic.two_node_step(net, 600, [20 18], 0, 200, 0);
fprintf('%s\n', mat2str(result, 12));
```

```text
[19.4255828618;17.977457585]
```

- **Method:** It uses the exact solution of the two linked equations over the step.

## Errors

With one output, a failed call throws an error. Its identifier is `ricemath:energybasic:<kind>`. The kinds are:

- `invalid_input`: an input is not valid (for example a value out of range).
- `no_value`: the input is valid but no result exists.
- `null_pointer`: an internal pointer was null.
- `panic`: the core stopped on an unexpected state.
- `unknown_error`: the status code has no known kind.

Catch it like this:

```matlab
try
    value = ricemath.energybasic.hdd_mean(10, 5, 18);
catch err
    disp(err.identifier);
end
```

With two outputs, `[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18)`, a native failure gives an empty `value` and an error struct. On success `err` is empty. The struct has these fields:

- `status`: the complete C status code.
- `kind_name`: the kind, as in the identifier.
- `field`: the name of the core input that is not valid.
- `reason`: the cause, in words.
- `message`: the full message.
- `position`: the zero-based argument position. It is present only when the C code gives one.
- `expected`, `found`, `index`, `expected_value`, `found_value`: present only when the core sets them.

The MATLAB wrapper finds an input of the wrong type and shapes that cannot broadcast. These throw `ricemath:energybasic:invalid_input` even with two outputs. A failed broadcast returns no partial result. See also the [C status codes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md#status-codes-and-storage-rules).

## Number types

- Inputs must be full real numeric arrays.
- If any input is `single`, every input becomes `single`. The single-precision C export runs, and the result is `single`.
- Otherwise the inputs and the result are `double`.
- There are no separate `_f32` names in MATLAB.

## Accuracy

The library has a validation report of 32 functions, in double and single precision. The report compares each function with high-precision reference values. The largest error in the report is 3.389 units of `eps * scale`. The limit is 16 units. The full report is at https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json

For this package, a test compares the result of every call with the result of the Rust library, bit for bit. This shows that the package gives the same numbers as the library. It does not prove the numbers on other MATLAB hosts.

## Release notes

Newest first. Only what a MATLAB or Octave user can see.

- **Unreleased.** The `ricemath.energybasic` functions are in this repository. They are in no package registry. Build them from a checkout, as the Install section shows. The Octave package archive has version 0.1.1.

The other releases (Rust 0.1.1 and 0.1.0, Python 0.1.1, JavaScript 0.1.1) did not change this package. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

This part is for maintainers.

### Status

The functions call the stateless C library through one MEX gateway. No MATLAB licence is needed for the Octave build or gate. MATLAB compilation and `checkcode` are owner steps (owner decision D54). The gate does not run them. `build_pkg` removes its staging on exit and rejects output folders inside the checkout, also through symlinks. It copies `matlab/src`, the generated `+ricemath` tree, the supplied MEX, `DESCRIPTION`, both licence files, an MIT `COPYING` file and an `INDEX` made from the generator's `--list`. The package test redirects the package list and prefixes to temporary storage in a separate Octave process and removes them afterwards.

### Bits

The gateway uses the core's single and double operations without recomputing the mathematics. The Octave replay compares every native fixture result's bits, status code and core error field with the public wrappers, using the native Rust `fixture_results` example. This tests binding agreement; the
independent core validation routes test mathematical accuracy. It is not a cross-host MATLAB validation claim. Build the reference and run all tests as the gate does:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

### Lint and tests

`tools/gate.sh` checks the generated bindings with `python3 -I tools/matlab/gen_mex.py --check`, runs miss_hit `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`, and lints the C gateway with the available compiler and C analysis tools. Never edit `matlab/generated/` by hand. Lint exceptions
use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. No exception is needed for these files.

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its Octave `%!test` blocks. `test_docs.m` compares the example source and captured output with this page, runs every function example of this page and compares its output with the block after it, names a mismatching output line, and checks every generator-listed call. `test_pkg.m` builds and installs into temporary
directories, loads the installed package with checkout bindings removed from the path, checks both precisions, uninstalls it, and uses `onCleanup` to remove the temporary directories. The tests finish in under one minute. Run the full project gate before handing in a change; its final line must be
`GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
