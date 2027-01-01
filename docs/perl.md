# Math::RiceMath::EnergyBasic, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

## Yearly heating

The plain functions are `heating_energy_year` and `heating_energy_from_degree_days`.

`heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)`
takes two array references with twelve monthly values, January first. Means and the setpoint are
in degC; daily sigmas are positive K; gains are nonnegative W; `ua` is positive W/K;
efficiency is positive. Set `leap_year` to 0 or 1. The result is a hash with `base_temperature`,
`degree_days` (twelve K d), `degree_days_year`, `energy_kwh_months` (twelve kWh),
`energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.

`heating_energy_from_degree_days(degree_days_year, ua, efficiency)` returns a hash with
`heat_kwh` and `energy_kwh`. Degree days (K d) and `ua` (W/K) must be nonnegative;
efficiency must be positive. Both functions accept plain numbers and throw the standard errors
with the input name. See `docs/methods/whole_task.md` for the derived methods.

## Install

`Math::RiceMath::EnergyBasic` is in the `perl/` folder of this repository. The CPAN release is published from a release tag. Install it with `cpanm` as shown below, or build it from a checkout.

- **Perl:** version 5.20 or later.
- **Platforms:** Linux (shared library `.so`) and macOS (`.dylib`). The loader uses Unix shared library names. Windows is not supported.
- **Perl module needed:** `FFI::Platypus` version 2.00 or later. The tests also need `Test2::V0`.
- **C library needed:** `libricemath_energy_basic_capi.so` (or `.dylib` on macOS). Use a prebuilt file from the releases page, or build it once with Rust.

### Install from CPAN

Install the module with `cpanm`. The module page is on MetaCPAN: [https://metacpan.org/pod/Math::RiceMath::EnergyBasic](https://metacpan.org/pod/Math::RiceMath::EnergyBasic).

```sh
cpanm Math::RiceMath::EnergyBasic
```

The CPAN tarball does not contain the C library. Get the library first, then set its path:

1. Download the prebuilt C library for your platform from [https://github.com/ricemath/ricemath-energy-basic/releases](https://github.com/ricemath/ricemath-energy-basic/releases).
2. Either install the library in a system directory, or set `RICEMATH_ENERGYBASIC_LIB` to its absolute path:

```sh
export RICEMATH_ENERGYBASIC_LIB=/absolute/path/to/libricemath_energy_basic_capi.so
```

### Build from source

Rust is needed only to build the C library once. A built library needs no Rust.

From the repository root, build the C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
PERL5LIB=perl/lib perl perl/examples/example.pl
```

The module looks for `target/release/libricemath_energy_basic_capi.so` (or `.dylib` on macOS) in the checkout. Set `RICEMATH_ENERGY_BASIC_LIB` to the path of the shared library to use another file. A path that you set always wins, also when the file is missing. Use an absolute path when you install the module outside the checkout: the module does not hold the library. The library is looked up on the first calculation.

To install the module, run `perl Makefile.PL`, `make` and `make install` in `perl/`, with the absolute library path set.

The import line. Nothing is exported by default, so name each function:

```text
use Math::RiceMath::EnergyBasic qw(balance_point hdd_met_office);
```

## Quick start

This program calls five functions and catches one error. The source is [perl/examples/example.pl](https://github.com/ricemath/ricemath-energy-basic/blob/main/perl/examples/example.pl). Run it with the command above.

```perl
package main;
use strict;
use warnings;
use Carp                        qw(croak);
use Math::RiceMath::EnergyBasic qw(
    hdd_met_office balance_point air_changes_per_hour rc1_step power_law_fit
);

printf "hdd_met_office %.3f\n",       hdd_met_office( 5, 20, 15.5 );
printf "balance_point %.3f\n",        balance_point( 20, 200, 100 );
printf "air_changes_per_hour %.3f\n", air_changes_per_hour( 0.05, 300 );
printf "rc1_step %.3f\n",             rc1_step( 0.01, 1_000_000, 3600, 20, 5, 1500 );
my $fit = power_law_fit( [ 1, 4, 9 ], [ 2, 4, 6 ] );
printf "power_law_fit c=%.3f n=%.3f r_squared=%.3f\n", @{$fit}{qw(c n r_squared)};

my $ok = eval { hdd_met_office( 20, 5, 15.5 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::EnergyBasic::Error::InvalidInput');
    printf "error kind=%s field=%s position=%d\n",
        $error->kind_name, $error->field, $error->position;
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
hdd_met_office 4.125
balance_point 18.000
air_changes_per_hour 0.600
rc1_step 20.000
power_law_fit c=2.000 n=0.500 r_squared=1.000
error kind=invalid_input field=t_max position=1
```

This second program shows an error. The highest temperature (5) is below the lowest (20), so the call throws an object. The program catches it with `eval` and prints three fields:

```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(hdd_met_office);

my $ok = eval { hdd_met_office( 20, 5, 15.5 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::EnergyBasic::Error');
    printf "%s %s %d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
invalid_input t_max 1
```

## Functions

Each row is one function and its single-precision twin. Click a name to go to its section. All results are Perl numbers unless the row says reference.

| Function | Single precision | Arguments | Result |
|---|---|---|---|
| [`balance_point`](#balance_point) | `balance_point_f32` | `t_set, gains, ua` | Balance temperature: setpoint minus gains / ua |
| [`degree_day_energy`](#degree_day_energy) | `degree_day_energy_f32` | `ua, degree_days, efficiency` | Input energy: 24 ua degree_days / efficiency |
| [`ua_from_energy`](#ua_from_energy) | `ua_from_energy_f32` | `energy, degree_days, efficiency` | Heat loss coefficient, inverse of energy |
| [`hdd_single_triangle`](#hdd_single_triangle) | `hdd_single_triangle_f32` | `t_min, t_max, base` | Single-triangle heating degree days |
| [`hdd_double_triangle`](#hdd_double_triangle) | `hdd_double_triangle_f32` | `t_min, t_max, t_min_next, base` | Double-triangle heating degree days |
| [`hdd_mean`](#hdd_mean) | `hdd_mean_f32` | `t_min, t_max, base` | Heating degree days, mean method |
| [`hdd_met_office`](#hdd_met_office) | `hdd_met_office_f32` | `t_min, t_max, base` | Heating degree days, four-case method |
| [`cdd_single_triangle`](#cdd_single_triangle) | `cdd_single_triangle_f32` | `t_min, t_max, base` | Single-triangle cooling degree days |
| [`cdd_double_triangle`](#cdd_double_triangle) | `cdd_double_triangle_f32` | `t_min, t_max, t_min_next, base` | Double-triangle cooling degree days |
| [`cdd_mean`](#cdd_mean) | `cdd_mean_f32` | `t_min, t_max, base` | Cooling degree days, mean method |
| [`cdd_met_office`](#cdd_met_office) | `cdd_met_office_f32` | `t_min, t_max, base` | Cooling degree days, four-case method |
| [`power_law_fit`](#power_law_fit) | `power_law_fit_f32` | `dp, q` | Hash reference: `c`, `n`, `r_squared` (log space) |
| [`degree_day_regression`](#degree_day_regression) | `degree_day_regression_f32` | `t_mean, energy, base, kind` | Hash reference: `intercept`, `slope`, `r_squared` |
| [`variable_base_fit`](#variable_base_fit) | `variable_base_fit_f32` | `t_mean, energy, kind, base_lo, base_hi, steps` | Hash reference: `base`, `intercept`, `slope`, `r_squared` |
| [`sherman_grimsrud_flow`](#sherman_grimsrud_flow) | `sherman_grimsrud_flow_f32` | `ela, dt, wind, c_stack, c_wind` | Basic infiltration flow |
| [`enhanced_flow`](#enhanced_flow) | `enhanced_flow_f32` | `c, n, dt, wind, c_stack, c_wind, shelter` | Enhanced infiltration flow |
| [`air_changes_per_hour`](#air_changes_per_hour) | `air_changes_per_hour_f32` | `flow, volume` | 3600 flow / volume |
| [`ach_from_decay`](#ach_from_decay) | `ach_from_decay_f32` | `c0, c1, c_out, dt` | Decay rate per unit of dt |
| [`ach_from_decay_series`](#ach_from_decay_series) | `ach_from_decay_series_f32` | `times, conc, c_out` | Decay rate per unit of times |
| [`ach_from_constant_injection`](#ach_from_constant_injection) | `ach_from_constant_injection_f32` | `rate, conc, c_out, volume` | Constant-injection air change rate |
| [`hdd_monthly_erbs`](#hdd_monthly_erbs) | `hdd_monthly_erbs_f32` | `t_mean, sigma, base, days` | Monthly heating degree days, Erbs |
| [`hdd_monthly_hitchin`](#hdd_monthly_hitchin) | `hdd_monthly_hitchin_f32` | `t_mean, base, k, days` | Hitchin heating degree days |
| [`cdd_monthly_erbs`](#cdd_monthly_erbs) | `cdd_monthly_erbs_f32` | `t_mean, sigma, base, days` | Monthly cooling degree days, Erbs |
| [`cdd_monthly_hitchin`](#cdd_monthly_hitchin) | `cdd_monthly_hitchin_f32` | `t_mean, base, k, days` | Hitchin cooling degree days |
| [`degree_days_hitchin_months`](#degree_days_hitchin_months) | `degree_days_hitchin_months_f32` | `months, base, k, kind` | Sum over n adjacent [mean temperature, days] pairs |
| [`stack_pressure`](#stack_pressure) | `stack_pressure_f32` | `rho_out, g, height, t_in, t_out` | Signed stack pressure difference |
| [`wind_pressure`](#wind_pressure) | `wind_pressure_f32` | `rho, cp, speed` | Signed wind pressure difference |
| [`wind_speed_power_law`](#wind_speed_power_law) | `wind_speed_power_law_f32` | `speed_ref, z_ref, z, alpha` | Power-law wind profile |
| [`wind_speed_log_law`](#wind_speed_log_law) | `wind_speed_log_law_f32` | `speed_ref, z_ref, z, z0` | Logarithmic wind profile |
| [`wind_speed_site`](#wind_speed_site) | `wind_speed_site_f32` | `speed_met, z_met, alpha_met, delta_met, z, alpha, delta` | Site wind profile |
| [`wind_pressure_at_height`](#wind_pressure_at_height) | `wind_pressure_at_height_f32` | `rho, cp, speed_ref, z_ref, z, alpha` | Wind pressure at height |
| [`power_law_flow`](#power_law_flow) | `power_law_flow_f32` | `c, n, dp` | Signed flow: sign(dp) c abs(dp)^n |
| [`leakage_area`](#leakage_area) | `leakage_area_f32` | `c, n, dp_ref, rho, cd` | Leakage area at reference pressure |
| [`superpose_flows`](#superpose_flows) | `superpose_flows_f32` | `q_stack, q_wind, n, b` | Combined stack and wind flow |
| [`neutral_level`](#neutral_level) | `neutral_level_f32` | `leaks, rho_out, g, t_in, t_out` | Neutral level from leakage triples [z, c, n] |
| [`stack_flows`](#stack_flows) | `stack_flows_f32` | `leaks, rho_out, g, t_in, t_out, out` | Scalar total inflow; fills caller `out` with signed opening flows |
| [`rc1_time_constant`](#rc1_time_constant) | `rc1_time_constant_f32` | `r, c` | Time constant r c |
| [`rc1_steady`](#rc1_steady) | `rc1_steady_f32` | `r, t_out, q` | Steady temperature |
| [`rc1_step`](#rc1_step) | `rc1_step_f32` | `r, c, dt, t0, t_out, q` | Temperature after exact constant-input step |
| [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint) | `rc1_heat_for_setpoint_f32` | `r, c, dt, t0, t_out, t_set` | Constant heat input to reach setpoint |
| [`rc1_simulate`](#rc1_simulate) | `rc1_simulate_f32` | `r, c, dt, t0, t_out, q, out` | Caller `out` array reference: temperatures after each step |
| [`rc1_heat_for_setpoints`](#rc1_heat_for_setpoints) | `rc1_heat_for_setpoints_f32` | `r, c, dt, t0, t_out, t_set, out` | Caller `out` array reference: heat inputs for each setpoint |
| [`two_node_steady`](#two_node_steady) | `two_node_steady_f32` | `net, t_out, q_air, q_mass` | Array reference: [air, mass] steady temperatures |
| [`two_node_time_constants`](#two_node_time_constants) | `two_node_time_constants_f32` | `net` | Array reference: [long, short] time constants |
| [`two_node_step`](#two_node_step) | `two_node_step_f32` | `net, dt, state, t_out, q_air, q_mass` | Array reference: [air, mass] temperatures after step |
| [`two_node_simulate`](#two_node_simulate) | `two_node_simulate_f32` | `net, dt, state, t_out, q_air, q_mass, out` | Caller `out` array reference of [air, mass] temperature pairs |
| [`hdd_single_sine`](#hdd_single_sine) | `hdd_single_sine_f32` | `t_min, t_max, base` | Heating degree days, daily sine |
| [`cdd_single_sine`](#cdd_single_sine) | `cdd_single_sine_f32` | `t_min, t_max, base` | Cooling degree days, daily sine |
| [`hdd_double_sine`](#hdd_double_sine) | `hdd_double_sine_f32` | `t_min, t_max, t_min_next, base` | Mean of two heating single sines |
| [`cdd_double_sine`](#cdd_double_sine) | `cdd_double_sine_f32` | `t_min, t_max, t_min_next, base` | Mean of two cooling single sines |
| [`cdd_single_sine_horizontal`](#cdd_single_sine_horizontal) | `cdd_single_sine_horizontal_f32` | `t_min, t_max, base, upper` | Cooling degree days, temperature capped at `upper` |
| [`cdd_single_sine_vertical`](#cdd_single_sine_vertical) | `cdd_single_sine_vertical_f32` | `t_min, t_max, base, upper` | Cooling degree days, no contribution above `upper` |
| [`cdd_double_sine_horizontal`](#cdd_double_sine_horizontal) | `cdd_double_sine_horizontal_f32` | `t_min, t_max, t_min_next, base, upper` | Mean of two horizontal cutoffs |
| [`cdd_double_sine_vertical`](#cdd_double_sine_vertical) | `cdd_double_sine_vertical_f32` | `t_min, t_max, t_min_next, base, upper` | Mean of two vertical cutoffs |
| [`hdd_hourly`](#hdd_hourly) | `hdd_hourly_f32` | `temps, base` | Sum of hourly heating deficits divided by 24 |
| [`cdd_hourly`](#cdd_hourly) | `cdd_hourly_f32` | `temps, base` | Sum of hourly cooling excesses divided by 24 |
| [`degree_day_sum`](#degree_day_sum) | `degree_day_sum_f32` | `days, base, kind, method` | Sum of selected daily degree days |
| [`temperature_bins`](#temperature_bins) | `temperature_bins_f32` | `temps, lowest, width, hours` | Caller `hours` array reference, updated bin counts |
| [`degree_days_from_bins`](#degree_days_from_bins) | `degree_days_from_bins_f32` | `bin_temps, hours, base, kind` | Degree days from temperature bins |
| [`bin_energy`](#bin_energy) | `bin_energy_f32` | `bin_temps, hours, ua, balance, efficiency` | Heating energy from bins |

Arrays are array references, without a length argument. `kind` is `0` (heating) or `1` (cooling). `method` is `0` (mean), `1` (Met Office) or `2` (single sine).

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `balance_point( $t_set, $gains, $ua )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `balance_point_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_set` | number | same unit as the other inputs | wanted indoor temperature | finite |
  | `gains` | number | W | mean free heat from people | lights and sun; finite |
  | `ua` | number | W/K | heat loss coefficient | greater than 0 |

- **Result:** The balance point, in the temperature unit of `t_set`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(balance_point);

  printf "%.3f\n", balance_point( 20, 200, 100 );
  ```

  ```text
  18.000
  ```
- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `degree_day_energy( $ua, $degree_days, $efficiency )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `degree_day_energy_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ua` | number | W/K | heat loss coefficient | at least 0 |
  | `degree_days` | number | same unit as the other inputs | degree days of the period | at least 0 |
  | `efficiency` | number | same unit as the other inputs | a plain number greater than 0 | for example 0.9; it can be above 1 |

- **Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(degree_day_energy);

  printf "%.3f\n", degree_day_energy( 100, 2500, 0.9 );
  ```

  ```text
  6666666.667
  ```
- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `ua_from_energy( $energy, $degree_days, $efficiency )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `ua_from_energy_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | number | Wh | energy used | at least 0 |
  | `degree_days` | number | same unit as the other inputs | degree days of the same period | greater than 0 |
  | `efficiency` | number | same unit as the other inputs | a plain number greater than 0; it can be above 1 | finite number |

- **Result:** The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(ua_from_energy);

  printf "%.3f\n", ua_from_energy( 6000000, 2500, 0.9 );
  ```

  ```text
  90.000
  ```
- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `hdd_single_triangle`

- **In plain words:** Gives the single-triangle heating degree days. Use the same units for all inputs.
- **Call:** `hdd_single_triangle( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_single_triangle_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Single-triangle heating degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Single-triangle heating degree days.

### `hdd_double_triangle`

- **In plain words:** Gives the double-triangle heating degree days. Use the same units for all inputs.
- **Call:** `hdd_double_triangle( $t_min, $t_max, $t_min_next, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_double_triangle_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_min_next` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Double-triangle heating degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Double-triangle heating degree days.

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `hdd_mean( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_mean_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_mean);

  printf "%.3f\n", hdd_mean( 5, 15, 18 );
  ```

  ```text
  8.000
  ```
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `hdd_met_office( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_met_office_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_met_office);

  printf "%.3f\n", hdd_met_office( 5, 20, 15.5 );
  ```

  ```text
  4.125
  ```
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_single_triangle`

- **In plain words:** Gives the single-triangle cooling degree days. Use the same units for all inputs.
- **Call:** `cdd_single_triangle( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_single_triangle_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Single-triangle cooling degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Single-triangle cooling degree days.

### `cdd_double_triangle`

- **In plain words:** Gives the double-triangle cooling degree days. Use the same units for all inputs.
- **Call:** `cdd_double_triangle( $t_min, $t_max, $t_min_next, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_double_triangle_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_min_next` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Double-triangle cooling degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Double-triangle cooling degree days.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `cdd_mean( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_mean_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_mean);

  printf "%.3f\n", cdd_mean( 20, 30, 18 );
  ```

  ```text
  7.000
  ```
- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `cdd_met_office( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_met_office_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_met_office);

  printf "%.3f\n", cdd_met_office( 12, 28, 18 );
  ```

  ```text
  3.500
  ```
- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `power_law_fit( $dp, $q )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `power_law_fit_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | array reference | same unit as the other inputs | measured pressure differences | at least 2; all finite and greater than 0; not all equal |
  | `q` | array reference | same unit as the other inputs | measured flows in the same order | same length; all finite and greater than 0 |

- **Result:** A hash reference with the keys `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: there are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(power_law_fit);

  my $fit = power_law_fit( [ 1, 4, 9 ], [ 2, 4, 6 ] );
  printf "c=%.3f n=%.3f r_squared=%.3f\n", @{$fit}{qw(c n r_squared)};
  ```

  ```text
  c=2.000 n=0.500 r_squared=1.000
  ```
- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `degree_day_regression`

- **In plain words:** Gives the hash reference: `intercept`, `slope`, `r_squared`. Use the same units for all inputs.
- **Call:** `degree_day_regression( $t_mean, $energy, $base, $kind )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `degree_day_regression_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `energy` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `kind` | integer | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Hash reference: `intercept`, `slope`, `r_squared`. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Hash reference: `intercept`, `slope`, `r_squared`.

### `variable_base_fit`

- **In plain words:** Gives the hash reference: `base`, `intercept`, `slope`, `r_squared`. Use the same units for all inputs.
- **Call:** `variable_base_fit( $t_mean, $energy, $kind, $base_lo, $base_hi, $steps )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `variable_base_fit_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `energy` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `kind` | integer | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base_lo` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base_hi` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `steps` | integer | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Hash reference: `base`, `intercept`, `slope`, `r_squared`. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Hash reference: `base`, `intercept`, `slope`, `r_squared`.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `sherman_grimsrud_flow( $ela, $dt, $wind, $c_stack, $c_wind )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `sherman_grimsrud_flow_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ela` | number | same unit as the other inputs | effective leakage area | at least 0 |
  | `dt` | number | same unit as the other inputs | indoor minus outdoor temperature | can be negative |
  | `wind` | number | same unit as the other inputs | wind speed | at least 0 |
  | `c_stack` | number | same unit as the other inputs | your coefficients for the stack and the wind effect | at least 0 |
  | `c_wind` | number | same unit as the other inputs | your coefficients for the stack and the wind effect | at least 0 |

- **Result:** An air flow, in the flow unit of your coefficients.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(sherman_grimsrud_flow);

  printf "%.6f\n", sherman_grimsrud_flow( 0.05, 20, 4, 0.000145, 0.000104 );
  ```

  ```text
  0.003378
  ```
- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `enhanced_flow( $c, $n, $dt, $wind, $c_stack, $c_wind, $shelter )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `enhanced_flow_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | same unit as the other inputs | flow coefficient | at least 0 |
  | `n` | number | same unit as the other inputs | exponent | greater than 0 and at most 1 |
  | `dt` | number | same unit as the other inputs | indoor minus outdoor temperature | can be negative |
  | `wind` | number | same unit as the other inputs | wind speed | at least 0 |
  | `c_stack` | number | same unit as the other inputs | your coefficients | at least 0 |
  | `c_wind` | number | same unit as the other inputs | your coefficients | at least 0 |
  | `shelter` | number | same unit as the other inputs | how much nearby objects slow the wind | at least 0 |

- **Result:** An air flow, in the flow unit of `c`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(enhanced_flow);

  printf "%.6f\n", enhanced_flow( 0.02, 0.65, 20, 4, 0.000145, 0.000104, 0.8 );
  ```

  ```text
  0.000022
  ```
- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `air_changes_per_hour( $flow, $volume )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `air_changes_per_hour_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | number | m^3/s | air flow per second | at least 0 |
  | `volume` | number | m^3 | volume of the building | greater than 0; same volume unit |

- **Result:** Air changes per hour.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(air_changes_per_hour);

  printf "%.3f\n", air_changes_per_hour( 0.05, 300 );
  ```

  ```text
  0.600
  ```
- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `ach_from_decay`

- **In plain words:** Gives the decay rate per unit of dt. Use the same units for all inputs.
- **Call:** `ach_from_decay( $c0, $c1, $c_out, $dt )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `ach_from_decay_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c0` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c1` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `dt` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Decay rate per unit of dt. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Decay rate per unit of dt.

### `ach_from_decay_series`

- **In plain words:** Gives the decay rate per unit of times. Use the same units for all inputs.
- **Call:** `ach_from_decay_series( $times, $conc, $c_out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `ach_from_decay_series_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `times` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `conc` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Decay rate per unit of times. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Decay rate per unit of times.

### `ach_from_constant_injection`

- **In plain words:** Gives the constant-injection air change rate. Use the same units for all inputs.
- **Call:** `ach_from_constant_injection( $rate, $conc, $c_out, $volume )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `ach_from_constant_injection_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `conc` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `volume` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Constant-injection air change rate. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Constant-injection air change rate.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `hdd_monthly_erbs( $t_mean, $sigma, $base, $days )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_monthly_erbs_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | same unit as the other inputs | mean temperature of the month | finite |
  | `sigma` | number | same unit as the other inputs | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | number | same unit as the other inputs | base temperature | finite |
  | `days` | number | same unit as the other inputs | number of days in the month | greater than 0 |

- **Result:** Degree days for the whole month, in the unit of the temperatures.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_monthly_erbs);

  printf "%.3f\n", hdd_monthly_erbs( 2, 4, 15.5, 31 );
  ```

  ```text
  442.922
  ```
- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `hdd_monthly_hitchin`

- **In plain words:** Gives the hitchin heating degree days. Use the same units for all inputs.
- **Call:** `hdd_monthly_hitchin( $t_mean, $base, $k, $days )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_monthly_hitchin_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `k` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `days` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Hitchin heating degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Hitchin heating degree days.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `cdd_monthly_erbs( $t_mean, $sigma, $base, $days )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_monthly_erbs_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | same unit as the other inputs | mean temperature of the month | finite |
  | `sigma` | number | same unit as the other inputs | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | number | same unit as the other inputs | base temperature | finite |
  | `days` | number | same unit as the other inputs | number of days in the month | greater than 0 |

- **Result:** Degree days for the whole month, in the unit of the temperatures.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_monthly_erbs);

  printf "%.3f\n", cdd_monthly_erbs( 24, 3, 18, 31 );
  ```

  ```text
  225.447
  ```
- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `cdd_monthly_hitchin`

- **In plain words:** Gives the hitchin cooling degree days. Use the same units for all inputs.
- **Call:** `cdd_monthly_hitchin( $t_mean, $base, $k, $days )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_monthly_hitchin_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `k` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `days` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Hitchin cooling degree days. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Hitchin cooling degree days.

### `degree_days_hitchin_months`

- **In plain words:** Gives the sum over n adjacent [mean temperature, days] pairs. Use the same units for all inputs.
- **Call:** `degree_days_hitchin_months( $months, $base, $k, $kind )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `degree_days_hitchin_months_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `months` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `k` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `kind` | integer | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Sum over n adjacent [mean temperature, days] pairs. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Sum over n adjacent [mean temperature, days] pairs.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `stack_pressure( $rho_out, $g, $height, $t_in, $t_out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `stack_pressure_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_out` | number | kg/m^3 | outside air density | greater than 0 |
  | `g` | number | same unit as the other inputs | gravity | greater than 0; for example 9.81 m/s^2 |
  | `height` | number | m | height above the neutral level | finite; can be negative |
  | `t_in` | number | kelvin | inside and outside absolute temperatures | greater than 0 |
  | `t_out` | number | kelvin | inside and outside absolute temperatures | greater than 0 |

- **Result:** A pressure difference, in pascals when you use the units above.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(stack_pressure);

  printf "%.3f\n", stack_pressure( 1.2, 9.81, 10, 293.15, 273.15 );
  ```

  ```text
  8.031
  ```
- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `wind_pressure( $rho, $cp, $speed )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `wind_pressure_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m^3 | air density | greater than 0 |
  | `cp` | number | same unit as the other inputs | wind pressure coefficient | a plain number that you choose; it can be negative |
  | `speed` | number | m/s | wind speed | at least 0 |

- **Result:** A pressure difference, in pascals when you use the units above.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(wind_pressure);

  printf "%.3f\n", wind_pressure( 1.2, 0.6, 5 );
  ```

  ```text
  9.000
  ```
- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `wind_speed_power_law`

- **In plain words:** Gives the power-law wind profile. Use the same units for all inputs.
- **Call:** `wind_speed_power_law( $speed_ref, $z_ref, $z, $alpha )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `wind_speed_power_law_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `alpha` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Power-law wind profile. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Power-law wind profile.

### `wind_speed_log_law`

- **In plain words:** Gives the logarithmic wind profile. Use the same units for all inputs.
- **Call:** `wind_speed_log_law( $speed_ref, $z_ref, $z, $z0 )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `wind_speed_log_law_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z0` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Logarithmic wind profile. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Logarithmic wind profile.

### `wind_speed_site`

- **In plain words:** Gives the site wind profile. Use the same units for all inputs.
- **Call:** `wind_speed_site( $speed_met, $z_met, $alpha_met, $delta_met, $z, $alpha, $delta )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `wind_speed_site_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed_met` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z_met` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `alpha_met` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `delta_met` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `alpha` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `delta` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Site wind profile. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Site wind profile.

### `wind_pressure_at_height`

- **In plain words:** Gives the wind pressure at height. Use the same units for all inputs.
- **Call:** `wind_pressure_at_height( $rho, $cp, $speed_ref, $z_ref, $z, $alpha )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `wind_pressure_at_height_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `cp` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `speed_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z_ref` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `z` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `alpha` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Wind pressure at height. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Wind pressure at height.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `power_law_flow( $c, $n, $dp )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `power_law_flow_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | same unit as the other inputs | flow coefficient | at least 0 |
  | `n` | number | same unit as the other inputs | exponent | greater than 0 and at most 1 |
  | `dp` | number | Pa | pressure difference | finite; can be negative |

- **Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(power_law_flow);

  printf "%.3f\n", power_law_flow( 0.02, 0.65, 25 );
  ```

  ```text
  0.162
  ```
- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `leakage_area( $c, $n, $dp_ref, $rho, $cd )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `leakage_area_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | same unit as the other inputs | flow coefficient | at least 0 |
  | `n` | number | same unit as the other inputs | exponent | greater than 0 and at most 1 |
  | `dp_ref` | number | same unit as the other inputs | reference pressure difference | greater than 0; for example 4 Pa |
  | `rho` | number | same unit as the other inputs | air density | greater than 0 |
  | `cd` | number | same unit as the other inputs | discharge coefficient | greater than 0; use 1 for an effective leakage area |

- **Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(leakage_area);

  printf "%.3f\n", leakage_area( 0.02, 0.65, 4, 1.2, 1 );
  ```

  ```text
  0.019
  ```
- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `superpose_flows( $q_stack, $q_wind, $n, $b )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `superpose_flows_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q_stack` | number | same unit as the other inputs | flow from the stack effect | at least 0 |
  | `q_wind` | number | same unit as the other inputs | flow from the wind | at least 0; same unit |
  | `n` | number | same unit as the other inputs | flow exponent | greater than 0 and at most 1 |
  | `b` | number | same unit as the other inputs | interaction factor | finite; your own choice |

- **Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(superpose_flows);

  printf "%.3f\n", superpose_flows( 0.04, 0.03, 0.65, 0.1 );
  ```

  ```text
  0.057
  ```
- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `neutral_level`

- **In plain words:** Gives the neutral level from leakage triples [z, c, n]. Use the same units for all inputs.
- **Call:** `neutral_level( $leaks, $rho_out, $g, $t_in, $t_out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `neutral_level_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leaks` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `rho_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `g` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_in` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Neutral level from leakage triples [z, c, n]. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Neutral level from leakage triples [z, c, n].

### `stack_flows`

- **In plain words:** Gives the scalar total inflow; fills caller `out` with signed opening flows. Use the same units for all inputs.
- **Call:** `stack_flows( $leaks, $rho_out, $g, $t_in, $t_out, $out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `stack_flows_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leaks` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `rho_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `g` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_in` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_out` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Scalar total inflow; fills caller `out` with signed opening flows. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Scalar total inflow; fills caller `out` with signed opening flows.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `rc1_time_constant( $r, $c )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_time_constant_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0 |
  | `c` | number | J/K | heat capacity | greater than 0 |

- **Result:** A time, in seconds when you use the units above.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(rc1_time_constant);

  printf "%.3f\n", rc1_time_constant( 0.01, 1000000 );
  ```

  ```text
  10000.000
  ```
- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `rc1_steady( $r, $t_out, $q )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_steady_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0 |
  | `t_out` | number | same unit as the other inputs | outside temperature | finite |
  | `q` | number | W | heat input | finite |

- **Result:** A temperature, in the unit of `t_out`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(rc1_steady);

  printf "%.3f\n", rc1_steady( 0.01, 5, 1500 );
  ```

  ```text
  20.000
  ```
- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `rc1_step( $r, $c, $dt, $t0, $t_out, $q )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_step_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0 |
  | `c` | number | J/K | heat capacity | greater than 0 |
  | `dt` | number | s | length of the step | at least 0 |
  | `t0` | number | same unit as the other inputs | start temperature | finite number |
  | `t_out` | number | same unit as the other inputs | outside temperature | finite number |
  | `q` | number | W | heat input | finite number |

- **Result:** The temperature at the end of the step, in the unit of `t0`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(rc1_step);

  printf "%.3f\n", rc1_step( 0.01, 1000000, 3600, 20, 5, 1500 );
  ```

  ```text
  20.000
  ```
- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `rc1_heat_for_setpoint( $r, $c, $dt, $t0, $t_out, $t_set )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_heat_for_setpoint_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0 |
  | `c` | number | J/K | heat capacity | greater than 0 |
  | `dt` | number | s | length of the step | greater than 0 |
  | `t0` | number | same unit as the other inputs | start temperature | finite number |
  | `t_out` | number | same unit as the other inputs | outside temperature | finite number |
  | `t_set` | number | same unit as the other inputs | wanted temperature at the end | finite number |

- **Result:** A constant heat input, for example in W. A negative value means cooling.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(rc1_heat_for_setpoint);

  printf "%.3f\n", rc1_heat_for_setpoint( 0.01, 1000000, 3600, 18, 5, 20 );
  ```

  ```text
  1961.543
  ```
- **Method:** It reverses the step formula to solve for the heat input.

### `rc1_simulate`

- **In plain words:** Gives the caller `out` array reference: temperatures after each step. Use the same units for all inputs.
- **Call:** `rc1_simulate( $r, $c, $dt, $t0, $t_out, $q, $out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_simulate_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `dt` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t0` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `q` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Caller `out` array reference: temperatures after each step. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Caller `out` array reference: temperatures after each step.

### `rc1_heat_for_setpoints`

- **In plain words:** Gives the caller `out` array reference: heat inputs for each setpoint. Use the same units for all inputs.
- **Call:** `rc1_heat_for_setpoints( $r, $c, $dt, $t0, $t_out, $t_set, $out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc1_heat_for_setpoints_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `c` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `dt` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t0` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_set` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Caller `out` array reference: heat inputs for each setpoint. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Caller `out` array reference: heat inputs for each setpoint.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `two_node_steady( $net, $t_out, $q_air, $q_mass )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `two_node_steady_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | J/K and W/K | hash reference with `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` | capacities greater than 0; conductances at least 0 |
  | `t_out` | number | same unit as the other inputs | outside temperature | finite number |
  | `q_air` | number | W | heat input to the air | finite number |
  | `q_mass` | number | W | heat input to the mass | finite number |

- **Result:** An array reference `[air, mass]` of temperatures, in the unit of `t_out`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(two_node_steady);

  my $net = { c_air => 2000000, c_mass => 10000000, g_air_out => 50, g_air_mass => 200, g_mass_out => 10 };
  printf "%.3f %.3f\n", @{ two_node_steady( $net, 5, 1000, 0 ) };
  ```

  ```text
  21.800 21.000
  ```
- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `two_node_time_constants( $net )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `two_node_time_constants_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | J/K and W/K | hash reference with `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` | capacities greater than 0; conductances at least 0 |

- **Result:** An array reference `[long, short]` of times, in seconds when you use J/K and W/K.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: a field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(two_node_time_constants);

  my $net = { c_air => 2000000, c_mass => 10000000, g_air_out => 50, g_air_mass => 200, g_mass_out => 10 };
  printf "%.3f %.3f\n", @{ two_node_time_constants( $net ) };
  ```

  ```text
  226537.140 7062.860
  ```
- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `two_node_step( $net, $dt, $state, $t_out, $q_air, $q_mass )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `two_node_step_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | J/K and W/K | hash reference with `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` | capacities greater than 0; conductances at least 0 |
  | `dt` | number | s | length of the step | at least 0 |
  | `state` | array reference of 2 numbers | unit of `t_out` | start temperatures `[air, mass]` | finite |
  | `t_out` | number | same unit as the other inputs | outside temperature | finite number |
  | `q_air` | number | W | heat inputs | finite number |
  | `q_mass` | number | W | heat inputs | finite number |

- **Result:** An array reference `[air, mass]` of temperatures at the end of the step.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(two_node_step);

  my $net = { c_air => 2000000, c_mass => 10000000, g_air_out => 50, g_air_mass => 200, g_mass_out => 10 };
  printf "%.3f %.3f\n", @{ two_node_step( $net, 600, [ 18, 18 ], 5, 1000, 0 ) };
  ```

  ```text
  18.101 17.993
  ```
- **Method:** It uses the exact solution of the two linked equations over the step.

### `two_node_simulate`

- **In plain words:** Gives the caller `out` array reference of [air, mass] temperature pairs. Use the same units for all inputs.
- **Call:** `two_node_simulate( $net, $dt, $state, $t_out, $q_air, $q_mass, $out )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `two_node_simulate_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `dt` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `state` | array reference of 2 numbers | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `q_air` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `q_mass` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `out` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Caller `out` array reference of [air, mass] temperature pairs. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Caller `out` array reference of [air, mass] temperature pairs.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `hdd_single_sine( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_single_sine_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_single_sine);

  printf "%.3f\n", hdd_single_sine( 5, 20, 15.5 );
  ```

  ```text
  4.081
  ```
- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `cdd_single_sine( $t_min, $t_max, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_single_sine_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_single_sine);

  printf "%.3f\n", cdd_single_sine( 12, 28, 18 );
  ```

  ```text
  3.626
  ```
- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `hdd_double_sine( $t_min, $t_max, $t_min_next, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_double_sine_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | finite number |
  | `t_min_next` | number | same unit as the other inputs | lowest temperature of the next day | finite number |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_double_sine);

  printf "%.3f\n", hdd_double_sine( 5, 20, 3, 15.5 );
  ```

  ```text
  4.546
  ```
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `cdd_double_sine( $t_min, $t_max, $t_min_next, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_double_sine_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | same unit as the other inputs | lowest temperature of the day | finite number |
  | `t_max` | number | same unit as the other inputs | highest temperature of the day | finite number |
  | `t_min_next` | number | same unit as the other inputs | lowest temperature of the next day | finite number |
  | `base` | number | same unit as the other inputs | base temperature | finite number |

- **Result:** Degree days, in the unit of the inputs.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: an input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_double_sine);

  printf "%.3f\n", cdd_double_sine( 12, 28, 14, 18 );
  ```

  ```text
  3.781
  ```
- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_single_sine_horizontal`

- **In plain words:** Gives the cooling degree days, temperature capped at `upper`. Use the same units for all inputs.
- **Call:** `cdd_single_sine_horizontal( $t_min, $t_max, $base, $upper )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_single_sine_horizontal_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `upper` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Cooling degree days, temperature capped at `upper`. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Cooling degree days, temperature capped at `upper`.

### `cdd_single_sine_vertical`

- **In plain words:** Gives the cooling degree days, no contribution above `upper`. Use the same units for all inputs.
- **Call:** `cdd_single_sine_vertical( $t_min, $t_max, $base, $upper )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_single_sine_vertical_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `upper` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Cooling degree days, no contribution above `upper`. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Cooling degree days, no contribution above `upper`.

### `cdd_double_sine_horizontal`

- **In plain words:** Gives the mean of two horizontal cutoffs. Use the same units for all inputs.
- **Call:** `cdd_double_sine_horizontal( $t_min, $t_max, $t_min_next, $base, $upper )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_double_sine_horizontal_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_min_next` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `upper` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Mean of two horizontal cutoffs. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Mean of two horizontal cutoffs.

### `cdd_double_sine_vertical`

- **In plain words:** Gives the mean of two vertical cutoffs. Use the same units for all inputs.
- **Call:** `cdd_double_sine_vertical( $t_min, $t_max, $t_min_next, $base, $upper )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_double_sine_vertical_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_max` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `t_min_next` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `upper` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Mean of two vertical cutoffs. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Mean of two vertical cutoffs.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `hdd_hourly( $temps, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `hdd_hourly_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | array reference | same unit as the other inputs | hourly temperatures | at least one; all finite |
  | `base` | number | same unit as the other inputs | base temperature | finite |

- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: the list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(hdd_hourly);

  printf "%.3f\n", hdd_hourly( [ 2, 3, 5, 8, 10, 12 ], 15.5 );
  ```

  ```text
  2.208
  ```
- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `cdd_hourly( $temps, $base )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `cdd_hourly_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | array reference | same unit as the other inputs | hourly temperatures | at least one; all finite |
  | `base` | number | same unit as the other inputs | base temperature | finite |

- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: the list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(cdd_hourly);

  printf "%.3f\n", cdd_hourly( [ 20, 22, 25, 27, 24, 21 ], 18 );
  ```

  ```text
  1.292
  ```
- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `degree_day_sum( $days, $base, $kind, $method )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `degree_day_sum_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `days` | array reference | same unit as `base` | list of pairs `[t_min, t_max]` | at least one pair; `t_max` not below `t_min` |
  | `base` | number | same unit as the other inputs | base temperature | finite number |
  | `kind` | integer | none | `0` heating or `1` cooling | `0` or `1` |
  | `method` | integer | none | `0` mean, `1` Met Office, `2` single sine | `0`, `1` or `2` |

  `days` is an array reference of `[t_min, t_max]` pairs. The temperatures are finite and in one unit; each `t_max` is not below its `t_min`.

- **Result:** The sum of the degree days of all days, in the unit of the inputs.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` or `...::NoValue`. Cause: the list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Correct the input so that it follows the limits in the table above.
- **Example:**

  ```perl
  use strict;
  use warnings;
  use Math::RiceMath::EnergyBasic qw(degree_day_sum);

  printf "%.3f\n", degree_day_sum( [ [ 5, 15 ], [ 2, 12 ], [ 8, 20 ] ], 15.5, 0, 1 );
  ```

  ```text
  16.625
  ```
- **Method:** It calls the daily function that you chose for each day and adds the results.

### `temperature_bins`

- **In plain words:** Gives the caller `hours` array reference, updated bin counts. Use the same units for all inputs.
- **Call:** `temperature_bins( $temps, $lowest, $width, $hours )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `temperature_bins_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `lowest` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `width` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `hours` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Caller `hours` array reference, updated bin counts. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Caller `hours` array reference, updated bin counts.

### `degree_days_from_bins`

- **In plain words:** Gives the degree days from temperature bins. Use the same units for all inputs.
- **Call:** `degree_days_from_bins( $bin_temps, $hours, $base, $kind )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `degree_days_from_bins_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bin_temps` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `hours` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `base` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `kind` | integer | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Degree days from temperature bins. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Degree days from temperature bins.

### `bin_energy`

- **In plain words:** Gives the heating energy from bins. Use the same units for all inputs.
- **Call:** `bin_energy( $bin_temps, $hours, $ua, $balance, $efficiency )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `bin_energy_f32`; it takes the same arguments in the same order, rounds them to single precision and returns the single-precision value as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bin_temps` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `hours` | array reference | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `ua` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `balance` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |
  | `efficiency` | number | one consistent set of units | see the sentence below the table | finite numbers; shapes as described below |

  The short rules for arrays, hashes and the `kind` and `method` codes are in [Number types](#number-types).

- **Result:** Heating energy from bins. Numbers are plain Perl numbers; array and hash results are references.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` when an input is not finite or is outside its domain, and `...::NoValue` when the inputs are valid but no finite result exists. Correct the input that `field` names.
- **Example:** Call it as in the **Call** line, with values from the same units. This page checks a printed result only for the functions that the library root exports. The calculation is in the table row above.
- **Method:** Heating energy from bins.

## 5R1C building model and N-node networks

These eight functions and their `_f32` twins take plain numbers. They have no `{ value, std_dev }` form in Perl; use the C `_propagate` export for uncertainty. Units: W/K for conductances, J/K for capacitances, W for heat, seconds for `dt`, one temperature scale.

| Function | Call | Result |
|---|---|---|
| `iso13790_5r1c_step_cn` | `($building, $dt, $mass, $input)` | hash reference with `mass_end`, `mass_mean`, `surface`, `air` |
| `iso13790_5r1c_step_exact` | `($building, $dt, $mass, $input)` | same hash reference, exact step |
| `iso13790_5r1c_demand_cn` | `($building, $dt, $mass, $input, $set_air)` | heat demand in W for the air setpoint |
| `iso13790_gain_split` | `($phi_int, $phi_sol, $air_fraction, $a_m, $a_t, $h_w, $h_surface)` | array reference `[air, surface, mass]` in W |
| `rc_network_steady` | `($capacitance, $g_out, $g, $t_out, $heat)` | array reference of node temperatures |
| `rc_network_time_constants` | `($capacitance, $g_out, $g)` | array reference of time constants in s |
| `rc_network_step_exact` | `($capacitance, $g_out, $g, $dt, $state, $t_out, $heat)` | array reference of node temperatures after the step |
| `rc_network_step_cn` | `($capacitance, $g_out, $g, $dt, $state, $t_out, $heat)` | same, Crank-Nicolson step |

`$building` is a hash reference with `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and `c_m` (J/K). `$input` has `t_sup`, `t_ext`, `phi_air`, `phi_surface` and `phi_mass`. In a network, `$capacitance`, `$g_out`, `$state` and `$heat` are array references of one value for each node (1 to 8). `$g` is an array reference of n rows with n numbers each, symmetric with a zero diagonal. A wrong length or a bad value throws `Math::RiceMath::EnergyBasic::Error::InvalidInput`; its `field` names the input.

```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(iso13790_5r1c_step_cn rc_network_steady);
my %building = ( h_ve => 60, h_is => 1500, h_w => 25, h_ms => 1100, h_em => 90, c_m => 16.5e6 );
my %input = ( t_sup => -5, t_ext => -5, phi_air => 200, phi_surface => 0, phi_mass => 0 );
my $step = iso13790_5r1c_step_cn( \%building, 3600, 18, \%input );
printf "%.4f %.4f\n", $step->{mass_end}, $step->{air};
my $t = rc_network_steady( [ 200000, 4000000 ], [ 50, 0 ], [ [ 0, 300 ], [ 300, 0 ] ], -5, [ 500, 0 ] );
printf "%.4f %.4f\n", @{$t};
```

```text
17.2157 15.5030
5.0000 5.0000
```

### `iso13790_5r1c_step_cn`

- **In plain words:** Moves the 5R1C model of ISO 13790 forward one Crank-Nicolson step. `$building` is a hash reference with `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and `c_m` (J/K); `$input` has `t_sup`, `t_ext`, `phi_air`, `phi_surface`, `phi_mass` (W); `$dt` is in seconds; `$mass` is the mass node temperature at the start. Returns a hash reference with `mass_end`, `mass_mean`, `surface` and `air`.
- **Call:** `iso13790_5r1c_step_cn( $building, $dt, $mass, $input )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `iso13790_5r1c_step_cn_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `iso13790_5r1c_step_exact`

- **In plain words:** Same arguments and result as `iso13790_5r1c_step_cn`, with the exact solution of the step.
- **Call:** `iso13790_5r1c_step_exact( $building, $dt, $mass, $input )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `iso13790_5r1c_step_exact_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `iso13790_5r1c_demand_cn`

- **In plain words:** Heat in W that holds the air at `$set_air` over one Crank-Nicolson step. Other arguments follow `iso13790_5r1c_step_cn`. Returns a number.
- **Call:** `iso13790_5r1c_demand_cn( $building, $dt, $mass, $input, $set_air )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `iso13790_5r1c_demand_cn_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `iso13790_gain_split`

- **In plain words:** Splits internal and solar gains (W) into the air, surface and mass shares. `$air_fraction` is from 0 to 1. Returns an array reference of three numbers.
- **Call:** `iso13790_gain_split( $phi_int, $phi_sol, $air_fraction, $a_m, $a_t, $h_w, $h_surface )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `iso13790_gain_split_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `rc_network_steady`

- **In plain words:** Steady node temperatures of an N-node network (1 to 8 nodes). `$capacitance` (J/K), `$g_out` (W/K) and `$heat` (W) are array references with one value for each node; `$g` (W/K) is an array reference of n rows with n numbers, symmetric, zero diagonal. Returns an array reference of temperatures.
- **Call:** `rc_network_steady( $capacitance, $g_out, $g, $t_out, $heat )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc_network_steady_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `rc_network_time_constants`

- **In plain words:** Time constants in seconds of an N-node network. Arguments as in `rc_network_steady`. Returns an array reference.
- **Call:** `rc_network_time_constants( $capacitance, $g_out, $g )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc_network_time_constants_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `rc_network_step_exact`

- **In plain words:** Exact step of an N-node network. `$state` holds the start temperatures, one for each node. Returns an array reference of the temperatures after `$dt` seconds.
- **Call:** `rc_network_step_exact( $capacitance, $g_out, $g, $dt, $state, $t_out, $heat )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc_network_step_exact_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

### `rc_network_step_cn`

- **In plain words:** Same arguments and result as `rc_network_step_exact`, with a Crank-Nicolson step.
- **Call:** `rc_network_step_cn( $capacitance, $g_out, $g, $dt, $state, $t_out, $heat )`, imported from `Math::RiceMath::EnergyBasic`. The single-precision twin is `rc_network_step_cn_f32`; it takes the same arguments in the same order and returns single-precision values.
- **Errors:** Throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a wrong length or a value outside its domain; `field` names the input. It has no `{ value, std_dev }` form in Perl.
- **Example:** see the example under the table above.

## Optional uncertainty calls

Use this section only when an input has a measured standard deviation. Plain calls do not change: their names, argument order, errors, return types and result bits stay as shown above. Each function that takes real numbers and returns one number also accepts a record `{ value => ..., std_dev => ... }` in place of any number, mixed with plain numbers. The call then returns a hash reference with `value`, `std_dev` and `gradient` (one partial derivative for each input, in argument order). The standard deviation is in the unit of the value; for a temperature it is a difference.

The plain call and the call with a measured input side by side. The calls treat the inputs as independent. A plain number is an exact input.

```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(balance_point);

my $plain = balance_point( 18, -100, 50 );
my $r     = balance_point( 18, -100, { value => 50, std_dev => 1 } );
printf "plain %.10g\nmeasured %.10g +/- %.4g\nsame value: %s\n",
    $plain, $r->{value}, $r->{std_dev}, $plain == $r->{value} ? 'true' : 'false';
```

```text
plain 20
measured 20 +/- 0.04
same value: true
```

If inputs are correlated, use the gradient. The variance is the sum of g[i] g[j] u[i] u[j] rho[i][j] over all pairs. This example gives two inputs a correlation of 0.5:

```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(balance_point);

my $r = balance_point( { value => 18, std_dev => 0.5 }, { value => -100, std_dev => 10 }, 50 );
my @g = @{ $r->{gradient} };
my ( $u_set, $u_gains, $rho ) = ( 0.5, 10, 0.5 );
my $independent = sqrt( ( $g[0] * $u_set )**2 + ( $g[1] * $u_gains )**2 );
my $correlated  = sqrt( $independent**2 + 2 * $rho * $g[0] * $u_set * $g[1] * $u_gains );
printf "independent %.6f\nfrom std_dev %.6f\ncorrelated %.6f\n", $independent, $r->{std_dev}, $correlated;
```

```text
independent 0.538516
from std_dev 0.538516
correlated 0.435890
```

A negative, infinite or NaN `std_dev` throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` and names `std_dev`. A `Math::RiceMath::Uncertain` object is refused, because it would lose its correlations: pass records and use the gradient. When two standard deviations bring an input to a limit or a formula seam, the call returns the full result and `carp` warns `near_limit: input`. When an output has no finite uncertainty (a jump across a seam), the call throws `Math::RiceMath::EnergyBasic::Error::NoValue`. The tests in `perl/t/30-uncertain.t` replay `tests/data/uncertain_reference.tsv` against these functions.

## Errors

A failed call throws an object of the class `Math::RiceMath::EnergyBasic::Error` or of one of its subclasses: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`, all in that namespace. The object turns into a message text when you print it.

Catch it with `eval`. Save `$@` at once, then check `ref` and `->isa` before you use a method:

```text
my $ok = eval { balance_point( 20, 200, 100 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::EnergyBasic::Error');
    print $error->kind_name, "\n";
}
```

The fields of the object:

- `status`: the full code of the C library.
- `kind` and `kind_name`: the kind of the error, as a number and as a name such as `invalid_input`.
- `field`: the name of the input that is wrong.
- `reason`: what is wrong with it.
- `position`: the zero-based position of the argument in the call, or `undef` when no position applies.
- `expected`, `found`, `index`, `expected_value` and `found_value`: numbers that give more detail. A field that the library did not set is `undef`.

If the shared library cannot be found, a `LibraryNotFound` error names the path from `RICEMATH_ENERGY_BASIC_LIB` and the path in the checkout. A call with a wrong number of arguments, a wrong reference type or a wrong array shape can fail before the library runs. It then throws an ordinary Perl exception, not an object of the classes above. Handle the two cases apart.

## Number types

- A scalar input or result is a Perl number (a double). The `_f32` twin rounds each input to single precision and returns the single-precision value.
- A list input is an array reference. A pair list is an array reference of array references, for example `[ [ 5, 15 ], [ 2, 12 ] ]`.
- A structured input is a hash reference. `net` has the keys `c_air`, `c_mass`, `g_air_out`, `g_air_mass` and `g_mass_out`.
- A structured result is a hash reference (for example `c`, `n` and `r_squared`) or an array reference (for example `[air, mass]`).
- A function that fills an output array takes an array reference that you size first. The binding copies it back only when the call succeeds.
- `kind` is the integer `0` (heating) or `1` (cooling). `method` is `0` (mean), `1` (Met Office) or `2` (single sine).
- The binding converts no units. Use one consistent set of units. Stack temperatures are absolute. You give each handbook coefficient and each shelter factor yourself.

## Accuracy

The library was compared with high-precision reference values. The report covers 40 functions, in double and single precision. For the 32 functions of the first release there are 2,286 cases for each precision, and 439 and 444 of them are error cases; the largest error of these is 3.389 units (double precision) and 2.139 units (single precision). The unit is machine epsilon times the size of the case. The allowed limit is 16 units. The Perl module calls the same C library as the other languages and returns the same bits as the Rust library. These results show that the algebra and the code are right. They do not show agreement with a published table or with a measured building. The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json).

## Release notes

Newest first. These notes list only what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

- **Released:** `cpanm Math::RiceMath::EnergyBasic` installs the Perl module from CPAN. Unreleased changes are in `perl/` of this repository: build them from a checkout, as the Install section shows. This page now has a section for each function.
- **Rust 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07):** the library that the Perl module calls. The first release has the 32 functions: degree days, monthly degree days, balance point, infiltration, power-law flow and fit, and one-node and two-node thermal models. The results have the same bits as the Rust library.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

This part is for people who maintain the binding.

### Why this route
FFI::Platypus calls the stateless C library; the binding contains no numerical
formulas. FFI::Platypus 2.00 or later is the only runtime dependency outside the
Perl core. The C library performs calculations and domain validation, preserving
the Rust result bits. Building the C library needs Rust; using an already built
shared library needs Perl and FFI::Platypus, without a Perl XS build for this dist.
See [the C API](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) for the native interface and input domains.

### Lint and tests


Run `nice -n 10 tools/gate.sh` from the repository root. The Perl steps are:

- `perl -Iperl/lib -c` on each `.pm`, `.t`, `.pl` and `Makefile.PL`;
  `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` (severity 3), including checks that
  each exception uses `## no critic (Policy::Name) -- reason`.
- `perltidy --profile=perl/.perltidyrc -st` compared with every Perl file.
- A release C library build and generation of native fixture results, then
  `prove -I perl/lib -r perl/t` with `RICEMATH_ENERGY_BASIC_LIB` and
  `RICEMATH_ENERGY_BASIC_RESULTS` set to their absolute paths under `target/`.

`20-docs.t` compares the script, output (with line diagnostics), and every export
with this document. `21-dist.t` copies the manifest files to a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`,
and checks the tarball contents. It skips with a reason if `make` is unavailable.
It does not run distribution targets in the checkout or leave generated files
there. The full gate must end with `GATE GREEN`.

`22-pages.t` runs each example block of this page and compares its output with the text block after it. `20-docs.t` compares the quick start script, its output and the list of exports with this page.

### Sections without a printed example

The functions that the library root does not export (the triangle and bin methods, the regression and series helpers, the simulations and the wind and flow helpers) have a section with the call, the argument names and the result, taken from the API table of the binding.

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
