# ricemath.energybasic, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

This page is for the package `ricemath.energybasic`. It gives MATLAB and Octave the same functions as the Rust library `ricemath-energy-basic`. Each function calls the compiled library and returns the same bits as the Rust function.

## Install

- **Where it is:** this repository only. It is in no package registry and not on MATLAB File Exchange. You build it from a checkout.
- **Versions:** the package is version 0.1.2. The Octave build needs Octave 8 or later with the development tools (`mkoctfile`), Rust and Python 3. The MATLAB build needs a C compiler that `mex` knows.
- **Platforms:** the Octave build is tested on Linux. For another operating system, adjust the library name and the link flags. The compiled gateway fits one host (operating system, processor type and Octave version).
- **Licence:** you need no MATLAB licence for the Octave build.
- **Import line:** after the build, add the paths and call the package by its full name, `ricemath.energybasic.<function>`.

### Build with Octave

Run these commands from the checkout root with Rust, Python 3, Octave 8 or later and the Octave development tools (`mkoctfile`) installed. The commands limit the build to two jobs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_energybasic_mex.mex
```

In Octave, make the checkout functions available with:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.energybasic.version()
```

To build and install an archive, still from the checkout root:

```octave
addpath(fullfile(pwd, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_energybasic_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-energybasic');
```

`build_pkg` creates `ricemath-energybasic-0.1.2.tar.gz` and temporary staging under `out_dir`, removes staging on exit, and rejects output directories inside the checkout (including paths through symlinks). It copies `matlab/src`, the generated `+ricemath` tree, the supplied MEX, `DESCRIPTION`, both
licence files, an MIT `COPYING` file, and an `INDEX` made from the generator's `--list`. Python is needed only while building this archive. Installation needs no compiler. The MEX is specific to the host OS, architecture and Octave ABI; rebuild it for another host. Use an output directory outside
this checkout. `pkg install -local` normally updates your user package list; the package test redirects both list and prefixes to temporary storage in a separate Octave process and removes them afterwards.

### Build with MATLAB

Build the C static library as above. On Linux, from the checkout root in MATLAB, compile the gateway with a configured C compiler:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_energy_basic_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_energybasic_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust native library names and system link flags for other operating systems. This MATLAB command has not been run by the gate. The Octave archive builder is an Octave utility; MATLAB users use the checkout paths directly. The owner runs MATLAB `checkcode` with a licensed installation (D54).

## Quick start

The first program gets results and one error. Run it after you set the paths above. It prints each number with 12 digits (`%.12g`). The test of this page runs the program and compares its output with the lines below.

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

The second program catches an error with `try` and `catch`. It prints the error identifier.

```matlab
try
    ricemath.energybasic.hdd_mean(10, 5, 18);
catch problem
    disp(problem.identifier);
end
```
```text
ricemath:energybasic:invalid_input
```

## Functions

Call each function as `ricemath.energybasic.<name>(...)`. There is one call for both number types: if any input is `single`, the call works in single precision and returns `single`. The library does not convert units: use one consistent set of units. Use absolute temperatures (K) in the stack equations.

The table is the index. Each name in the first column links to its section when the function has one. In the table each calculation export also has an `_f32` twin in the C library; the gateway chooses it for you.

| Function | C export (double) | MATLAB call (arguments in order) | Result |
|---|---|---|---|
| degree_day_regression | `rm_energybasic_degree_day_regression` | `ricemath.energybasic.degree_day_regression(t_mean, energy, base, kind)` | [intercept; slope; r_squared] |
| variable_base_fit | `rm_energybasic_variable_base_fit` | `ricemath.energybasic.variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)` | [base; intercept; slope; r_squared] |
| ach_from_decay_series | `rm_energybasic_ach_from_decay_series` | `ricemath.energybasic.ach_from_decay_series(times, conc, c_out)` | Scalar |
| degree_days_hitchin_months | `rm_energybasic_degree_days_hitchin_months` | `ricemath.energybasic.degree_days_hitchin_months(months, base, k, kind)` | Scalar |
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
| cdd_single_sine_horizontal | `rm_energybasic_cdd_single_sine_horizontal` | `ricemath.energybasic.cdd_single_sine_horizontal(t_min, t_max, base, upper)` | Scalar |
| cdd_single_sine_vertical | `rm_energybasic_cdd_single_sine_vertical` | `ricemath.energybasic.cdd_single_sine_vertical(t_min, t_max, base, upper)` | Scalar |
| cdd_double_sine_horizontal | `rm_energybasic_cdd_double_sine_horizontal` | `ricemath.energybasic.cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)` | Scalar |
| cdd_double_sine_vertical | `rm_energybasic_cdd_double_sine_vertical` | `ricemath.energybasic.cdd_double_sine_vertical(t_min, t_max, t_min_next, base, upper)` | Scalar |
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
| hdd_single_triangle | `rm_energybasic_hdd_single_triangle` | `ricemath.energybasic.hdd_single_triangle(t_min, t_max, base)` | Scalar |
| hdd_double_triangle | `rm_energybasic_hdd_double_triangle` | `ricemath.energybasic.hdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| cdd_single_triangle | `rm_energybasic_cdd_single_triangle` | `ricemath.energybasic.cdd_single_triangle(t_min, t_max, base)` | Scalar |
| cdd_double_triangle | `rm_energybasic_cdd_double_triangle` | `ricemath.energybasic.cdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| ach_from_decay | `rm_energybasic_ach_from_decay` | `ricemath.energybasic.ach_from_decay(c0, c1, c_out, dt)` | Scalar |
| ach_from_constant_injection | `rm_energybasic_ach_from_constant_injection` | `ricemath.energybasic.ach_from_constant_injection(rate, conc, c_out, volume)` | Scalar |
| hdd_monthly_hitchin | `rm_energybasic_hdd_monthly_hitchin` | `ricemath.energybasic.hdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| cdd_monthly_hitchin | `rm_energybasic_cdd_monthly_hitchin` | `ricemath.energybasic.cdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| wind_speed_power_law | `rm_energybasic_wind_speed_power_law` | `ricemath.energybasic.wind_speed_power_law(speed_ref, z_ref, z, alpha)` | Scalar |
| wind_speed_log_law | `rm_energybasic_wind_speed_log_law` | `ricemath.energybasic.wind_speed_log_law(speed_ref, z_ref, z, z0)` | Scalar |
| wind_speed_site | `rm_energybasic_wind_speed_site` | `ricemath.energybasic.wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)` | Scalar |
| wind_pressure_at_height | `rm_energybasic_wind_pressure_at_height` | `ricemath.energybasic.wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)` | Scalar |
| neutral_level | `rm_energybasic_neutral_level` | `ricemath.energybasic.neutral_level(leaks, rho_out, g, t_in, t_out)` | Scalar |
| degree_days_from_bins | `rm_energybasic_degree_days_from_bins` | `ricemath.energybasic.degree_days_from_bins(bin_temps, hours, base, kind)` | Scalar |
| bin_energy | `rm_energybasic_bin_energy` | `ricemath.energybasic.bin_energy(bin_temps, hours, ua, balance, efficiency)` | Scalar |
| rc1_simulate | `rm_energybasic_rc1_simulate` | `ricemath.energybasic.rc1_simulate(r, c, dt, t0, t_out, q)` | temperature per step |
| rc1_heat_for_setpoints | `rm_energybasic_rc1_heat_for_setpoints` | `ricemath.energybasic.rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set)` | heat per step |
| temperature_bins | `rm_energybasic_temperature_bins` | `ricemath.energybasic.temperature_bins(temps, lowest, width, out)` | updated hours per bin (column copy) |
| stack_flows | `rm_energybasic_stack_flows` | `ricemath.energybasic.stack_flows(leaks, rho_out, g, t_in, t_out)` | [flow per opening; total inflow] |
| two_node_simulate | `rm_energybasic_two_node_simulate` | `ricemath.energybasic.two_node_simulate(net, dt, state, t_out, q_air, q_mass)` | adjacent [air; mass] per step |
| iso13790_5r1c_step_cn | `rm_energybasic_iso13790_5r1c_step_cn` | `ricemath.energybasic.iso13790_5r1c_step_cn(building, dt, mass, input)` | [mass_end; mass_mean; surface; air] |
| iso13790_5r1c_step_exact | `rm_energybasic_iso13790_5r1c_step_exact` | `ricemath.energybasic.iso13790_5r1c_step_exact(building, dt, mass, input)` | [mass_end; mass_mean; surface; air] |
| iso13790_5r1c_demand_cn | `rm_energybasic_iso13790_5r1c_demand_cn` | `ricemath.energybasic.iso13790_5r1c_demand_cn(building, dt, mass, input, set_air)` | Scalar |
| iso13790_gain_split | `rm_energybasic_iso13790_gain_split` | `ricemath.energybasic.iso13790_gain_split(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface)` | [air; surface; mass] gains |
| rc_network_steady | `rm_energybasic_rc_network_steady` | `ricemath.energybasic.rc_network_steady(capacitance, g_out, g, t_out, heat)` | steady temperature per node |
| rc_network_time_constants | `rm_energybasic_rc_network_time_constants` | `ricemath.energybasic.rc_network_time_constants(capacitance, g_out, g)` | time constant per node |
| rc_network_step_exact | `rm_energybasic_rc_network_step_exact` | `ricemath.energybasic.rc_network_step_exact(capacitance, g_out, g, dt, state, t_out, heat)` | temperature per node |
| rc_network_step_cn | `rm_energybasic_rc_network_step_cn` | `ricemath.energybasic.rc_network_step_cn(capacitance, g_out, g, dt, state, t_out, heat)` | temperature per node |
| version | `rm_energybasic_version` | `ricemath.energybasic.version()` | Version text |

`kind` is 0 for heating, 1 for cooling. `method` is 0 for mean, 1 for Met Office, 2 for single sine. Selectors and `steps` are whole numbers in a numeric scalar. `net` is `[c_air c_mass g_air_out g_air_mass g_mass_out]`. `state` is `[air mass]`. `days` and `months` are flat adjacent `[minimum maximum]` and `[mean days]` pairs. `leaks` is flat adjacent `[height coefficient exponent]` triples. A simulation function takes slices of the same length. `temperature_bins` takes the start hours and returns the new hours. It does not change its input.

Functions without a section below have no plain-language text yet. Their call and result are in the table. The [C API](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) page gives their limits.

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `ricemath.energybasic.hdd_mean(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_mean(5, 20, 15.5);
fprintf('%.12g\n', result);
```
```text
3
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `ricemath.energybasic.cdd_mean(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_mean(10, 30, 18);
fprintf('%.12g\n', result);
```
```text
2
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `ricemath.energybasic.hdd_met_office(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_met_office(5, 20, 15.5);
fprintf('%.12g\n', result);
```
```text
4.125
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `ricemath.energybasic.cdd_met_office(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_met_office(10, 30, 18);
fprintf('%.12g\n', result);
```
```text
4
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `ricemath.energybasic.hdd_single_sine(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_single_sine(5, 20, 15.5);
fprintf('%.12g\n', result);
```
```text
4.08098836314
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `ricemath.energybasic.cdd_single_sine(t_min, t_max, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day, not below `t_min` | not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_single_sine(10, 30, 18);
fprintf('%.12g\n', result);
```
```text
4.24697563863
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day | finite |
| `t_min_next` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the next day | finite |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs.
- **Errors:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_double_sine(5, 20, 8, 15.5);
fprintf('%.12g\n', result);
```
```text
3.4004238151
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `ricemath.energybasic.cdd_double_sine(t_min, t_max, t_min_next, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the day | finite |
| `t_max` | real double scalar | temperature (K or degC, one unit for all) | highest temperature of the day | finite |
| `t_min_next` | real double scalar | temperature (K or degC, one unit for all) | lowest temperature of the next day | finite |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs.
- **Errors:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_double_sine(10, 30, 12, 18);
fprintf('%.12g\n', result);
```
```text
4.38622246551
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `ricemath.energybasic.hdd_hourly(temps, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | real vector | temperature (K or degC, one unit for all) | hourly temperatures, at least one, all finite | at least one, |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature, finite | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_hourly([10 12 14 16 18 20], 15.5);
fprintf('%.12g\n', result);
```
```text
0.4375
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `ricemath.energybasic.cdd_hourly(temps, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | real vector | temperature (K or degC, one unit for all) | hourly temperatures, at least one, all finite | at least one, |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature, finite | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_hourly([10 12 14 16 18 20], 15.5);
fprintf('%.12g\n', result);
```
```text
0.3125
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `ricemath.energybasic.degree_day_sum(days, base, kind, method)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `days` | real vector of 2 per day | days | flat adjacent [t_min t_max] pairs | at least one, not below `t_min` |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature | finite |
| `kind` | integer-valued scalar: 0 = heating, 1 = cooling | same unit family as the other inputs | selector | 0 or 1 |
| `method` | integer-valued scalar: 0 = mean, 1 = Met Office, 2 = single sine | same unit family as the other inputs | selector | 0, 1 or 2 |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The sum of the degree days of all days, in the unit of the inputs.
- **Errors:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.degree_day_sum([5 20 3 12 8 18], 15.5, 0, 1);
fprintf('%.12g\n', result);
```
```text
15.25
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `ricemath.energybasic.hdd_monthly_erbs(t_mean, sigma, base, days)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | real double scalar | temperature (K or degC, one unit for all) | mean temperature of the month, finite | finite |
| `sigma` | real double scalar | same as the temperatures | standard deviation of the daily mean temperatures, greater than 0 | greater than 0 |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature, finite | finite |
| `days` | real vector of 2 per day | days | flat adjacent [t_min t_max] pairs | greater than 0 |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.hdd_monthly_erbs(8, 4, 15.5, 31);
fprintf('%.12g\n', result);
```
```text
288.735415688
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `ricemath.energybasic.cdd_monthly_erbs(t_mean, sigma, base, days)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | real double scalar | temperature (K or degC, one unit for all) | mean temperature of the month, finite | finite |
| `sigma` | real double scalar | same as the temperatures | standard deviation of the daily mean temperatures, greater than 0 | greater than 0 |
| `base` | real double scalar | temperature (K or degC, one unit for all) | base temperature, finite | finite |
| `days` | real vector of 2 per day | days | flat adjacent [t_min t_max] pairs | greater than 0 |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Degree days for the whole month, in the unit of the temperatures.
- **Errors:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.cdd_monthly_erbs(22, 3, 18, 31);
fprintf('%.12g\n', result);
```
```text
179.959632407
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `ricemath.energybasic.balance_point(t_set, gains, ua)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_set` | real double scalar | temperature (K or degC, one unit for all) | wanted indoor temperature, finite | finite |
| `gains` | real double scalar | W | mean free heat from people, lights and sun, finite, for example in W | finite |
| `ua` | real double scalar | W/K | heat loss coefficient, greater than 0, for example in W/K | greater than 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The balance point, in the temperature unit of `t_set`.
- **Errors:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.balance_point(20, 500, 250);
fprintf('%.12g\n', result);
```
```text
18
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ua` | real double scalar | W/K | heat loss coefficient, at least 0, for example in W/K | at least 0, |
| `degree_days` | real double scalar | same unit family as the other inputs | degree days of the period, at least 0 | at least 0 |
| `efficiency` | real double scalar | none (plain number) | a plain number greater than 0, for example 0.9; it can be above 1 | greater than 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.degree_day_energy(250, 3000, 0.9);
fprintf('%.12g\n', result);
```
```text
20000000
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | real double scalar | Wh | energy used, at least 0, for example in Wh | at least 0, |
| `degree_days` | real double scalar | same unit family as the other inputs | degree days of the same period, greater than 0 | greater than 0 |
| `efficiency` | real double scalar | none (plain number) | a plain number greater than 0; it can be above 1 | greater than 0; |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.ua_from_energy(750000, 3000, 0.9);
fprintf('%.12g\n', result);
```
```text
9.375
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `ricemath.energybasic.stack_pressure(rho_out, g, height, t_in, t_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_out` | real double scalar | kg/m3 | outside air density, greater than 0, for example in kg/m^3 | greater than 0, |
| `g` | real double scalar | m/s2 | gravity, greater than 0, for example 9.81 m/s^2 | greater than 0, |
| `height` | real double scalar | m | height above the neutral level, finite, can be negative, for example in m | finite |
| `t_in` | real double scalar | temperature (K or degC, one unit for all) | inside and outside absolute temperatures, greater than 0, for example in kelvin | greater than 0, |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | inside and outside absolute temperatures, greater than 0, for example in kelvin | greater than 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. A pressure difference, in pascals when you use the units above.
- **Errors:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.stack_pressure(1.2, 9.81, 5, 293.15, 273.15);
fprintf('%.12g\n', result);
```
```text
4.01569162545
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `ricemath.energybasic.wind_pressure(rho, cp, speed)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | real double scalar | kg/m3 | air density, greater than 0, for example in kg/m^3 | greater than 0, |
| `cp` | real double scalar | same unit family as the other inputs | wind pressure coefficient, a plain number that you choose; it can be negative | finite |
| `speed` | real double scalar | m/s | wind speed, at least 0, for example in m/s | at least 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. A pressure difference, in pascals when you use the units above.
- **Errors:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.wind_pressure(1.2, 0.6, 5);
fprintf('%.12g\n', result);
```
```text
9
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `ricemath.energybasic.power_law_flow(c, n, dp)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real double scalar | same unit family as the other inputs | flow coefficient, at least 0 | at least 0 |
| `n` | real double scalar | same unit family as the other inputs | exponent, greater than 0 and at most 1 | greater than 0 |
| `dp` | real vector | Pa | pressure difference, finite, can be negative, for example in Pa | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.power_law_flow(0.05, 0.65, 4);
fprintf('%.12g\n', result);
```
```text
0.123114441334
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `ricemath.energybasic.leakage_area(c, n, dp_ref, rho, cd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real double scalar | same unit family as the other inputs | flow coefficient, at least 0 | at least 0 |
| `n` | real double scalar | same unit family as the other inputs | exponent, greater than 0 and at most 1 | greater than 0 |
| `dp_ref` | real double scalar | same unit family as the other inputs | reference pressure difference, greater than 0, for example 4 Pa | greater than 0, |
| `rho` | real double scalar | kg/m3 | air density, greater than 0 | greater than 0 |
| `cd` | real double scalar | same unit family as the other inputs | discharge coefficient, greater than 0; use 1 for an effective leakage area | greater than 0; |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.leakage_area(0.05, 0.65, 4, 1.2, 0.6);
fprintf('%.12g\n', result);
```
```text
0.079470030161
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `ricemath.energybasic.superpose_flows(q_stack, q_wind, n, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_stack` | real double scalar | same unit family as the other inputs | flow from the stack effect, at least 0 | at least 0 |
| `q_wind` | real double scalar | same unit family as the other inputs | flow from the wind, at least 0, same unit | at least 0, |
| `n` | real double scalar | same unit family as the other inputs | flow exponent, greater than 0 and at most 1 | greater than 0 |
| `b` | real double scalar | same unit family as the other inputs | interaction factor, finite, your own choice | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.superpose_flows(0.03, 0.04, 0.65, 0.5);
fprintf('%.12g\n', result);
```
```text
0.0636429015168
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ela` | real double scalar | m2 | effective leakage area, at least 0 | at least 0 |
| `dt` | real double scalar | s | indoor minus outdoor temperature, can be negative | finite |
| `wind` | real double scalar | same unit family as the other inputs | wind speed, at least 0 | at least 0 |
| `c_stack` | real double scalar | same unit family as the other inputs | your coefficients for the stack and the wind effect, at least 0 | at least 0 |
| `c_wind` | real double scalar | same unit family as the other inputs | your coefficients for the stack and the wind effect, at least 0 | at least 0 |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. An air flow, in the flow unit of your coefficients.
- **Errors:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.sherman_grimsrud_flow(0.02, 10, 4, 0.000145, 0.000104);
fprintf('%.12g\n', result);
```
```text
0.00111606451426
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real double scalar | same unit family as the other inputs | flow coefficient, at least 0 | at least 0 |
| `n` | real double scalar | same unit family as the other inputs | exponent, greater than 0 and at most 1 | greater than 0 |
| `dt` | real double scalar | s | indoor minus outdoor temperature, can be negative | finite |
| `wind` | real double scalar | same unit family as the other inputs | wind speed, at least 0 | at least 0 |
| `c_stack` | real double scalar | same unit family as the other inputs | your coefficients, at least 0 | at least 0 |
| `c_wind` | real double scalar | same unit family as the other inputs | your coefficients, at least 0 | at least 0 |
| `shelter` | real double scalar | same unit family as the other inputs | how much nearby objects slow the wind, at least 0 | at least 0 |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. An air flow, in the flow unit of `c`.
- **Errors:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.enhanced_flow(0.05, 0.65, 10, 4, 0.000145, 0.000104, 0.5);
fprintf('%.12g\n', result);
```
```text
3.48238374987e-05
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `ricemath.energybasic.air_changes_per_hour(flow, volume)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | real double scalar | m3/s | air flow per second, at least 0, for example in m^3/s | at least 0, |
| `volume` | real double scalar | m3 | volume of the building, greater than 0, same volume unit, for example in m^3 | greater than 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. Air changes per hour.
- **Errors:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.air_changes_per_hour(0.05, 300);
fprintf('%.12g\n', result);
```
```text
0.6
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `ricemath.energybasic.power_law_fit(dp, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | real vector | Pa | measured pressure differences, at least 2, all finite and greater than 0, not all equal | at least 2,, greater than 0, |
| `q` | real vector | m3/s or W (as the function says) | measured flows in the same order, same length, all finite and greater than 0 | greater than 0 |

- **Result:** real double column `[c; n; r_squared]`. A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
- **Errors:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.power_law_fit([4 16 64], [4 8 16]);
fprintf('%.12g\n', result);
```
```text
2
0.5
1
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `ricemath.energybasic.rc1_time_constant(r, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real double scalar | K/W | thermal resistance, greater than 0, for example in K/W | greater than 0, |
| `c` | real double scalar | J/K | heat capacity, greater than 0, for example in J/K | greater than 0, |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. A time, in seconds when you use the units above.
- **Errors:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_time_constant(0.1, 1000);
fprintf('%.12g\n', result);
```
```text
100
```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `ricemath.energybasic.rc1_steady(r, t_out, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real double scalar | K/W | thermal resistance, greater than 0, for example in K/W | greater than 0, |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | outside temperature, finite | finite |
| `q` | real vector | m3/s or W (as the function says) | heat input, finite, for example in W; negative means cooling | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. A temperature, in the unit of `t_out`.
- **Errors:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_steady(0.1, 0, 200);
fprintf('%.12g\n', result);
```
```text
20
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `ricemath.energybasic.rc1_step(r, c, dt, t0, t_out, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real double scalar | K/W | thermal resistance, greater than 0, for example in K/W | greater than 0, |
| `c` | real double scalar | J/K | heat capacity, greater than 0, for example in J/K | greater than 0, |
| `dt` | real double scalar | s | length of the step, at least 0, for example in s | at least 0, |
| `t0` | real double scalar | temperature (K or degC, one unit for all) | start temperature | finite |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | outside temperature | finite |
| `q` | real vector | m3/s or W (as the function says) | heat input, for example in W | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. The temperature at the end of the step, in the unit of `t0`.
- **Errors:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_step(0.1, 1000, 60, 20, 0, 200);
fprintf('%.12g\n', result);
```
```text
20
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `ricemath.energybasic.rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real double scalar | K/W | thermal resistance, greater than 0, for example in K/W | greater than 0, |
| `c` | real double scalar | J/K | heat capacity, greater than 0, for example in J/K | greater than 0, |
| `dt` | real double scalar | s | length of the step, greater than 0, for example in s | greater than 0, |
| `t0` | real double scalar | temperature (K or degC, one unit for all) | start temperature | finite |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | outside temperature | finite |
| `t_set` | real double scalar | temperature (K or degC, one unit for all) | wanted temperature at the end | finite |

- **Result:** real double (`single` if an input is `single`), with the broadcast shape of the inputs. A constant heat input, for example in W. A negative value means cooling.
- **Errors:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.rc1_heat_for_setpoint(0.1, 1000, 60, 20, 0, 21);
fprintf('%.12g\n', result);
```
```text
222.163692152
```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `ricemath.energybasic.two_node_steady(net, t_out, q_air, q_mass)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector of 5 | same unit family as the other inputs | [c_air c_mass g_air_out g_air_mass g_mass_out] | finite |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | outside temperature | finite |
| `q_air` | real double scalar | W | heat input to the air, for example in W | finite |
| `q_mass` | real double scalar | W | heat input to the mass, for example in W | finite |

- **Result:** real double column `[air; mass]`. A pair `[air, mass]` of temperatures, in the unit of `t_out`.
- **Errors:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.two_node_steady([1e6 5e6 50 100 20], 0, 200, 0);
fprintf('%.12g\n', result);
```
```text
3
2.5
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `ricemath.energybasic.two_node_time_constants(net)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector of 5 | same unit family as the other inputs | [c_air c_mass g_air_out g_air_mass g_mass_out] | finite |

- **Result:** real double column `[long; short]`. A pair `[long, short]` of times, in seconds when you use J/K and W/K.
- **Errors:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.two_node_time_constants([1e6 5e6 50 100 20]);
fprintf('%.12g\n', result);
```
```text
102662.064779
6087.9352207
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `ricemath.energybasic.two_node_step(net, dt, state, t_out, q_air, q_mass)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | real vector of 5 | same unit family as the other inputs | [c_air c_mass g_air_out g_air_mass g_mass_out] | finite |
| `dt` | real double scalar | s | length of the step, at least 0, for example in s | at least 0, |
| `state` | real vector of 2 | same unit family as the other inputs | [air mass] start temperatures | finite |
| `t_out` | real double scalar | temperature (K or degC, one unit for all) | outside temperature | finite |
| `q_air` | real double scalar | W | heat inputs, for example in W | finite |
| `q_mass` | real double scalar | W | heat inputs, for example in W | finite |

- **Result:** real double column `[air; mass]`. A pair `[air, mass]` of temperatures at the end of the step.
- **Errors:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Error identifier: `ricemath:energybasic:invalid_input` for a bad input value (see [Errors](#errors)). Correct the input that `err.field` names, then call again.
- **Single precision:** if any input is `single`, the function works in single precision. The result is `single`. The limits are the same.
- **Example:**

```matlab
result = ricemath.energybasic.two_node_step([1e6 5e6 50 100 20], 60, [20 20], 0, 200, 0);
fprintf('%.12g\n', result);
```
```text
19.9522009461
19.9951747486
```

- **Method:** It uses the exact solution of the two linked equations over the step.

## Optional uncertainty calls

Use this section only when an input has a measured standard deviation. Plain calls do not change: their names, argument order, errors, return types and result bits stay as shown above. Each function that takes real numbers and returns one number or a few numbers also accepts a scalar struct with the fields `value` and `std_dev` in place of any number, mixed with plain numbers. The call then returns a struct with `value`, `std_dev`, `gradient` (one row for each output and one column for each input, in argument order) and `unavailable` (a cell with the reason for each output that has no result, or an empty text). The standard deviation is in the unit of the value; for a temperature it is a difference. A struct input must be a scalar: a struct array is refused. Arrays of plain numbers keep their plain meaning and are not mixed with structs.

The plain call and the call with a measured input side by side. The calls treat the inputs as independent. A plain number is an exact input.

```matlab
plain = ricemath.energybasic.balance_point(18, -100, 50);
r = ricemath.energybasic.balance_point(18, -100, struct('value', 50, 'std_dev', 1));
printf('plain %.10g\nmeasured %.10g +/- %.4g\nsame value: %d\n', plain, r.value, r.std_dev, plain == r.value);
```

```text
plain 20
measured 20 +/- 0.04
same value: 1
```

If inputs are correlated, use the gradient. The variance is the sum of g(i) g(j) u(i) u(j) rho(i, j) over all pairs. This example gives two inputs a correlation of 0.5:

```matlab
r = ricemath.energybasic.balance_point(struct('value', 18, 'std_dev', 0.5), ...
                                       struct('value', -100, 'std_dev', 10), 50);
g = r.gradient;
u = [0.5 10];
rho = 0.5;
independent = sqrt((g(1) * u(1))^2 + (g(2) * u(2))^2);
correlated = sqrt(independent^2 + 2 * rho * g(1) * u(1) * g(2) * u(2));
printf('independent %.6f\nfrom std_dev %.6f\ncorrelated %.6f\n', independent, r.std_dev, correlated);
```

```text
independent 0.538516
from std_dev 0.538516
correlated 0.435890
```

A negative, infinite or NaN `std_dev` raises `ricemath:energybasic:invalid_input` and names `std_dev`. A struct array raises the same identifier and says that struct arrays are not supported. When two standard deviations bring an input to a limit or a formula seam, the call returns the full result and warns with the identifier `ricemath:energybasic:near_limit` and the input name. When an output has no finite uncertainty (a jump across a seam), that output is NaN and its reason is in `unavailable`; the other outputs stay normal, and the call raises an error when no output is left.

A RiceMath Uncertain handle that was stored as a plain double cannot be recognized. MATLAB and Octave pass such a handle to the function as an ordinary number, with nothing to tell it from a measurement, so the call treats it as an exact input. Pass a struct with `value` and `std_dev` instead.

## Errors

A call that fails in the library throws an error. The identifier is `ricemath:energybasic:<kind>`. The kinds are `invalid_input`, `no_value`, `null_pointer`, `panic` and `unknown_error`.

- **One output:** `value = ricemath.energybasic.hdd_mean(0, 10, 18)` throws. Catch it with `try` and `catch`, and read `problem.identifier` and `problem.message`.
- **Two outputs:** `[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18)` does not throw for a library failure. `value` is empty. `err` is a struct. On success `err` is empty.
- **Fields of `err`:** `status` (the full C code), `kind_name`, `field` (the name of the input that is wrong), `reason` and `message`. `position` is there only when the C code gives a zero-based argument position. `expected`, `found`, `index`, `expected_value` or `found_value` are there when the library sets them.
- **Checked in MATLAB code:** an input of a wrong type and shapes that do not fit together throw `ricemath:energybasic:invalid_input` even with two outputs. A failed broadcast returns no partial result.
- **What to do:** read `err.field` and `err.reason`. Correct that input. See the [C status codes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md#status-codes-and-storage-rules).

## Number types

- **Class:** every input is a full real numeric array. `double` is the normal type. A complex, sparse or non-numeric input throws `ricemath:energybasic:invalid_input`.
- **Single precision:** if any input is `single`, every numeric input becomes `single` and the C `_f32` export runs. The result is `single`. There are no separate `_f32` names in MATLAB.
- **Array size:** scalar functions broadcast singleton dimensions, also empty ones, and return the broadcast shape. Slice functions take a row or a column vector and scalar settings. They do not broadcast. A function with a fixed or buffer result returns a column.
- **Selectors:** `kind`, `method` and `steps` are whole numbers in a numeric scalar.

## Accuracy

The Rust library was compared with independent calculations: high-precision arithmetic (mpmath, 70 digits) and the scipy and numpy packages. The comparison used 2,286 test rows for each number type, for the 32 functions of the first release, in both `f64` and `f32` (the report has 8 more functions with their own tolerances). For these 32 functions the largest error is 3.389 for `f64` and 2.139 for `f32`. The unit is machine epsilon times the size of the test value. The allowed error is 16 in that unit.

The MATLAB and Octave functions return the same bits as the Rust functions. A test replays every Rust test result through the public MATLAB functions and compares the bits, the status code and the name of the wrong input. The largest difference between the MATLAB result and the Rust result is 0. This is not a test of MATLAB on other computers.

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are here.

### Unreleased

- The MATLAB and Octave package is in this repository only. It is in no package registry. Build it from a checkout, as the Install section shows.
- The Rust library 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) is on crates.io. The functions of this page come from it.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

These notes are for the people who maintain the binding.

### Status

The `ricemath.energybasic` functions are not published. This checkout builds a platform-specific Octave package; there is no File Exchange upload. The functions call the stateless C library through one MEX gateway. No MATLAB licence is needed for the Octave build or gate. MATLAB compilation and
`checkcode` are owner steps (owner decision D54), and are not run by the gate.

### Archive builder

To build and install an Octave archive, from the checkout root:

```octave
addpath(fullfile(pwd, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_energybasic_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-energybasic');
```

`build_pkg` creates `ricemath-energybasic-0.1.2.tar.gz` and temporary staging under `out_dir`, removes staging on exit, and rejects output directories inside the checkout (including paths through symlinks). It copies `matlab/src`, the generated `+ricemath` tree, the supplied MEX, `DESCRIPTION`, both
licence files, an MIT `COPYING` file, and an `INDEX` made from the generator's `--list`. Python is needed only while building this archive. Installation needs no compiler. The MEX is specific to the host OS, architecture and Octave ABI; rebuild it for another host. Use an output directory outside
this checkout. `pkg install -local` normally updates your user package list; the package test redirects both list and prefixes to temporary storage in a separate Octave process and removes them afterwards.

### Heating energy for a year

`ricemath.energybasic.heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)` calls `rm_energybasic_heating_energy_year` (or its `_f32` twin).
Give twelve monthly means in degC, twelve positive daily standard deviations in K, a leap-year selector (0 or 1), the indoor set point in degC, free gains in W, a positive heat-loss coefficient in W/K, and a positive efficiency (or heat-pump coefficient of performance).
The result is a 29-element column: base temperature; twelve monthly degree days; yearly degree days; twelve monthly energy values in kWh; yearly energy in kWh; yearly heat in kWh; and mean heat power in W. Months start with January. The call joins `balance_point`, `hdd_monthly_erbs` and `degree_day_energy` without changing their arithmetic.

`ricemath.energybasic.heating_energy_from_degree_days(degree_days_year, ua, efficiency)` calls `rm_energybasic_heating_energy_from_degree_days` (or its `_f32` twin). Give nonnegative yearly degree days in K d, a positive heat-loss coefficient in W/K and a positive efficiency. The result is a two-element column: heat in kWh, then energy in kWh.

Both calls take scalar parameters without broadcasting; the yearly call accepts row or column monthly vectors. Inputs must be finite and satisfy the ranges above. Errors retain the C argument name, including the length argument for an incorrectly sized vector. These calls take plain numbers; for measured inputs use the separate measured `balance_point`, `hdd_monthly_erbs` and `degree_day_energy` calls.

### Details of the call

All calls below use full real numeric inputs. If any input is `single`, every numeric input is converted to single and the `_f32` C export is used; otherwise inputs and results use `double`. There are no separate MATLAB `_f32` names. Scalar functions broadcast singleton dimensions, including empty
dimensions. Slice functions take row or column vectors and scalar parameters without broadcasting; fixed-size and buffer results are columns. No unit conversions are performed: use consistent units, and absolute temperatures for stack equations. The [C API](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) and generated function help give
core input constraints.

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

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its Octave `%!test` blocks. `test_docs.m` compares the example source and captured output with this page, names a mismatching output line, and checks every generator-listed call. `test_pkg.m` builds and installs into temporary
directories, loads the installed package with checkout bindings removed from the path, checks both precisions, uninstalls it, and uses `onCleanup` to remove the temporary directories. The tests finish in under one minute. Run the full project gate before handing in a change; its final line must be
`GATE GREEN`.

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
