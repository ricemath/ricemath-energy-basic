# Math::RiceMath::EnergyBasic, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

This page is for the Perl module `Math::RiceMath::EnergyBasic`, version 0.1.1. It is in this
repository. It is not on CPAN.

## Install

The module is not in a package registry. Build it from a checkout of the repository.

- **You need:** Perl 5.20 or later, the Perl module FFI::Platypus 2.00 or later, and Rust (to build
  the C library that does the calculations).
- **Platforms:** Linux and macOS. The loader uses the names of Unix shared libraries
  (`.so` and `.dylib`).
- **Build and run** (from the root of the checkout):

```sh
cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
PERL5LIB=perl/lib perl perl/examples/example.pl
```

- The module finds the library at `target/release/libricemath_energy_basic_capi.so` (or `.dylib`
  on macOS). Set `RICEMATH_ENERGY_BASIC_LIB` to the path of the shared library to use another file.
  An explicit path wins, even when the file is missing. The module looks for the library at the
  first calculation.
- To install the module, run `perl Makefile.PL`, `make` and `make install` in `perl/`. Set
  `RICEMATH_ENERGY_BASIC_LIB` to an absolute path first. The module does not bundle the library.
- **Import line.** Nothing is exported by default. Name the functions that you need:

```perl
use Math::RiceMath::EnergyBasic qw(balance_point);
```

## Quick start

The first program gets results from five calculations and then catches one error. It is the file
[perl/examples/example.pl](https://github.com/ricemath/ricemath-energy-basic/blob/main/perl/examples/example.pl).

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

The second program shows an error alone. A negative thermal resistance is not valid:

<!-- example: error -->
```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(rc1_time_constant);

my $ok = eval { rc1_time_constant( -1, 1_000_000 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
invalid_input field=r position=0
```

## Functions

The table is the index of all the functions of this module. Each function has an f64 name and a
`_f32` twin. A name with a link has its own section below. The words to know come first.

### Words to know

- **Base temperature:** the outside temperature above which a building needs no heating (or below which it needs no cooling).
- **Degree days:** a measure of how far, and for how long, the outside temperature is away from the base temperature. One day, one degree away = one degree day.
- **Heating degree days:** degree days for the days when it is colder than the base temperature.
- **Cooling degree days:** degree days for the days when it is warmer than the base temperature.
- **Balance point:** the outside temperature at which the free heat in a building (people, lights, sun) is just enough to keep it at the wanted temperature.
- **Heat loss coefficient (UA):** the heat that a building loses for each degree of temperature difference. A common unit is watts per kelvin (W/K).
- **Efficiency:** the part of the heat that the heating system makes from the energy that it uses. It is a plain number with no unit.
- **Infiltration:** air that leaks into a building through cracks and gaps.
- **Air changes per hour:** how many times the air of a building is replaced in one hour.
- **Stack effect:** the air movement that warm air causes when it rises in a building.
- **Pressure difference:** the difference in air pressure between inside and outside. A common unit is the pascal (Pa).
- **Power law:** a rule that says the air flow is a coefficient times the pressure difference raised to a power (the exponent).
- **Blower-door test:** a test where a large fan pulls air through a door frame. It measures how much air a building leaks at different pressures.
- **Effective leakage area:** the size of one round hole that leaks as much air as all the gaps of the building together.
- **Thermal node:** one point in a model that has one temperature and can store heat.
- **Thermal resistance (R):** how much a path resists heat flow. Conductance is the opposite: it is 1 divided by the resistance.
- **Heat capacity (C):** the heat that a node needs for a one degree rise in temperature. A common unit is joules per kelvin (J/K).
- **Time constant:** the time that a node needs to cover about two thirds of the way to its final temperature.
- **Sigma:** the standard deviation. It tells you how much the daily temperatures spread around their mean.

### Index

| f64 function | f32 function | Arguments | Result |
|---|---|---|---|
| [`balance_point`](#balance_point) | `balance_point_f32` | ``t_set, gains, ua`` | Balance temperature: setpoint minus gains / ua |
| [`degree_day_energy`](#degree_day_energy) | `degree_day_energy_f32` | ``ua, degree_days, efficiency`` | Input energy: 24 ua degree_days / efficiency |
| [`ua_from_energy`](#ua_from_energy) | `ua_from_energy_f32` | ``energy, degree_days, efficiency`` | Heat loss coefficient, inverse of energy |
| `hdd_single_triangle` | `hdd_single_triangle_f32` | ``t_min, t_max, base`` | Single-triangle heating degree days |
| `hdd_double_triangle` | `hdd_double_triangle_f32` | ``t_min, t_max, t_min_next, base`` | Double-triangle heating degree days |
| [`hdd_mean`](#hdd_mean) | `hdd_mean_f32` | ``t_min, t_max, base`` | Heating degree days, mean method |
| [`hdd_met_office`](#hdd_met_office) | `hdd_met_office_f32` | ``t_min, t_max, base`` | Heating degree days, four-case method |
| `cdd_single_triangle` | `cdd_single_triangle_f32` | ``t_min, t_max, base`` | Single-triangle cooling degree days |
| `cdd_double_triangle` | `cdd_double_triangle_f32` | ``t_min, t_max, t_min_next, base`` | Double-triangle cooling degree days |
| [`cdd_mean`](#cdd_mean) | `cdd_mean_f32` | ``t_min, t_max, base`` | Cooling degree days, mean method |
| [`cdd_met_office`](#cdd_met_office) | `cdd_met_office_f32` | ``t_min, t_max, base`` | Cooling degree days, four-case method |
| [`power_law_fit`](#power_law_fit) | `power_law_fit_f32` | ``dp, q`` | Hash reference: `c`, `n`, `r_squared` (log space) |
| `degree_day_regression` | `degree_day_regression_f32` | ``t_mean, energy, base, kind`` | Hash reference: `intercept`, `slope`, `r_squared` |
| `variable_base_fit` | `variable_base_fit_f32` | ``t_mean, energy, kind, base_lo, base_hi, steps`` | Hash reference: `base`, `intercept`, `slope`, `r_squared` |
| [`sherman_grimsrud_flow`](#sherman_grimsrud_flow) | `sherman_grimsrud_flow_f32` | ``ela, dt, wind, c_stack, c_wind`` | Basic infiltration flow |
| [`enhanced_flow`](#enhanced_flow) | `enhanced_flow_f32` | ``c, n, dt, wind, c_stack, c_wind, shelter`` | Enhanced infiltration flow |
| [`air_changes_per_hour`](#air_changes_per_hour) | `air_changes_per_hour_f32` | ``flow, volume`` | 3600 flow / volume |
| `ach_from_decay` | `ach_from_decay_f32` | ``c0, c1, c_out, dt`` | Decay rate per unit of dt |
| `ach_from_decay_series` | `ach_from_decay_series_f32` | ``times, conc, c_out`` | Decay rate per unit of times |
| `ach_from_constant_injection` | `ach_from_constant_injection_f32` | ``rate, conc, c_out, volume`` | Constant-injection air change rate |
| [`hdd_monthly_erbs`](#hdd_monthly_erbs) | `hdd_monthly_erbs_f32` | ``t_mean, sigma, base, days`` | Monthly heating degree days, Erbs |
| `hdd_monthly_hitchin` | `hdd_monthly_hitchin_f32` | ``t_mean, base, k, days`` | Hitchin heating degree days |
| [`cdd_monthly_erbs`](#cdd_monthly_erbs) | `cdd_monthly_erbs_f32` | ``t_mean, sigma, base, days`` | Monthly cooling degree days, Erbs |
| `cdd_monthly_hitchin` | `cdd_monthly_hitchin_f32` | ``t_mean, base, k, days`` | Hitchin cooling degree days |
| `degree_days_hitchin_months` | `degree_days_hitchin_months_f32` | ``months, base, k, kind`` | Sum over n adjacent [mean temperature, days] pairs |
| [`stack_pressure`](#stack_pressure) | `stack_pressure_f32` | ``rho_out, g, height, t_in, t_out`` | Signed stack pressure difference |
| [`wind_pressure`](#wind_pressure) | `wind_pressure_f32` | ``rho, cp, speed`` | Signed wind pressure difference |
| `wind_speed_power_law` | `wind_speed_power_law_f32` | ``speed_ref, z_ref, z, alpha`` | Power-law wind profile |
| `wind_speed_log_law` | `wind_speed_log_law_f32` | ``speed_ref, z_ref, z, z0`` | Logarithmic wind profile |
| `wind_speed_site` | `wind_speed_site_f32` | ``speed_met, z_met, alpha_met, delta_met, z, alpha, delta`` | Site wind profile |
| `wind_pressure_at_height` | `wind_pressure_at_height_f32` | ``rho, cp, speed_ref, z_ref, z, alpha`` | Wind pressure at height |
| [`power_law_flow`](#power_law_flow) | `power_law_flow_f32` | ``c, n, dp`` | Signed flow: sign(dp) c abs(dp)^n |
| [`leakage_area`](#leakage_area) | `leakage_area_f32` | ``c, n, dp_ref, rho, cd`` | Leakage area at reference pressure |
| [`superpose_flows`](#superpose_flows) | `superpose_flows_f32` | ``q_stack, q_wind, n, b`` | Combined stack and wind flow |
| `neutral_level` | `neutral_level_f32` | ``leaks, rho_out, g, t_in, t_out`` | Neutral level from leakage triples [z, c, n] |
| `stack_flows` | `stack_flows_f32` | ``leaks, rho_out, g, t_in, t_out, out`` | Scalar total inflow; fills caller `out` with signed opening flows |
| [`rc1_time_constant`](#rc1_time_constant) | `rc1_time_constant_f32` | ``r, c`` | Time constant r c |
| [`rc1_steady`](#rc1_steady) | `rc1_steady_f32` | ``r, t_out, q`` | Steady temperature |
| [`rc1_step`](#rc1_step) | `rc1_step_f32` | ``r, c, dt, t0, t_out, q`` | Temperature after exact constant-input step |
| [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint) | `rc1_heat_for_setpoint_f32` | ``r, c, dt, t0, t_out, t_set`` | Constant heat input to reach setpoint |
| `rc1_simulate` | `rc1_simulate_f32` | ``r, c, dt, t0, t_out, q, out`` | Caller `out` array reference: temperatures after each step |
| `rc1_heat_for_setpoints` | `rc1_heat_for_setpoints_f32` | ``r, c, dt, t0, t_out, t_set, out`` | Caller `out` array reference: heat inputs for each setpoint |
| [`two_node_steady`](#two_node_steady) | `two_node_steady_f32` | ``net, t_out, q_air, q_mass`` | Array reference: [air, mass] steady temperatures |
| [`two_node_time_constants`](#two_node_time_constants) | `two_node_time_constants_f32` | ``net`` | Array reference: [long, short] time constants |
| [`two_node_step`](#two_node_step) | `two_node_step_f32` | ``net, dt, state, t_out, q_air, q_mass`` | Array reference: [air, mass] temperatures after step |
| `two_node_simulate` | `two_node_simulate_f32` | ``net, dt, state, t_out, q_air, q_mass, out`` | Caller `out` array reference of [air, mass] temperature pairs |
| [`hdd_single_sine`](#hdd_single_sine) | `hdd_single_sine_f32` | ``t_min, t_max, base`` | Heating degree days, daily sine |
| [`cdd_single_sine`](#cdd_single_sine) | `cdd_single_sine_f32` | ``t_min, t_max, base`` | Cooling degree days, daily sine |
| [`hdd_double_sine`](#hdd_double_sine) | `hdd_double_sine_f32` | ``t_min, t_max, t_min_next, base`` | Mean of two heating single sines |
| [`cdd_double_sine`](#cdd_double_sine) | `cdd_double_sine_f32` | ``t_min, t_max, t_min_next, base`` | Mean of two cooling single sines |
| `cdd_single_sine_horizontal` | `cdd_single_sine_horizontal_f32` | ``t_min, t_max, base, upper`` | Cooling degree days, temperature capped at `upper` |
| `cdd_single_sine_vertical` | `cdd_single_sine_vertical_f32` | ``t_min, t_max, base, upper`` | Cooling degree days, no contribution above `upper` |
| `cdd_double_sine_horizontal` | `cdd_double_sine_horizontal_f32` | ``t_min, t_max, t_min_next, base, upper`` | Mean of two horizontal cutoffs |
| `cdd_double_sine_vertical` | `cdd_double_sine_vertical_f32` | ``t_min, t_max, t_min_next, base, upper`` | Mean of two vertical cutoffs |
| [`hdd_hourly`](#hdd_hourly) | `hdd_hourly_f32` | ``temps, base`` | Sum of hourly heating deficits divided by 24 |
| [`cdd_hourly`](#cdd_hourly) | `cdd_hourly_f32` | ``temps, base`` | Sum of hourly cooling excesses divided by 24 |
| [`degree_day_sum`](#degree_day_sum) | `degree_day_sum_f32` | ``days, base, kind, method`` | Sum of selected daily degree days |
| `temperature_bins` | `temperature_bins_f32` | ``temps, lowest, width, hours`` | Caller `hours` array reference, updated bin counts |
| `degree_days_from_bins` | `degree_days_from_bins_f32` | ``bin_temps, hours, base, kind`` | Degree days from temperature bins |
| `bin_energy` | `bin_energy_f32` | ``bin_temps, hours, ua, balance, efficiency`` | Heating energy from bins |

Slices are array references, without explicit lengths. `days` is an array of
`[minimum, maximum]` pairs for `degree_day_sum`; the monthly `days` argument is a
scalar duration. `months` is an array of `[mean, days]` pairs. `leaks` contains
`[height, coefficient, exponent]` triples. `state` is `[air, mass]`. `net` is a
hash reference with `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`.
Simulation inputs `t_out`, `q`, `q_air`, `q_mass` and `t_set` are arrays, one entry
per step. Other calls take scalar values for those same names.

Size mutable output arrays before calling: one entry per step for scalar
simulations, one `[air, mass]` pair per step for `two_node_simulate`, and one
entry per leak for `stack_flows`. `temperature_bins` takes an initialized,
nonnegative `hours` array, one entry per bin. Mutable arrays are copied back only
on success; inputs are preserved. `kind` is `0` (heating) or `1` (cooling).
`method` is `0` (mean), `1` (Met Office), or `2` (single sine).

Use one consistent set of units. The module does no unit conversion. Degree days follow the
temperature scale. RC models need consistent energy and time units. Infiltration coefficients set
the flow units. Stack temperatures must be absolute. Coefficients and shelter factors are inputs
that you choose.

### Function sections

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `my $result = hdd_mean( $t_min, $t_max, $base );` The single-precision twin is `hdd_mean_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_mean -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_mean);

  printf "%.6f\n", hdd_mean( 5, 15, 15.5 );
  ```

  ```text
  5.500000
  ```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `my $result = cdd_mean( $t_min, $t_max, $base );` The single-precision twin is `cdd_mean_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_mean -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_mean);

  printf "%.6f\n", cdd_mean( 12, 26, 18 );
  ```

  ```text
  1.000000
  ```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `my $result = hdd_met_office( $t_min, $t_max, $base );` The single-precision twin is `hdd_met_office_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_met_office -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_met_office);

  printf "%.6f\n", hdd_met_office( 5, 20, 15.5 );
  ```

  ```text
  4.125000
  ```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `my $result = cdd_met_office( $t_min, $t_max, $base );` The single-precision twin is `cdd_met_office_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_met_office -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_met_office);

  printf "%.6f\n", cdd_met_office( 12, 26, 18 );
  ```

  ```text
  2.500000
  ```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `my $result = hdd_single_sine( $t_min, $t_max, $base );` The single-precision twin is `hdd_single_sine_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_single_sine -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_single_sine);

  printf "%.6f\n", hdd_single_sine( 5, 20, 15.5 );
  ```

  ```text
  4.080988
  ```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `my $result = cdd_single_sine( $t_min, $t_max, $base );` The single-precision twin is `cdd_single_sine_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  All three are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:** Causes: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_single_sine -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_single_sine);

  printf "%.6f\n", cdd_single_sine( 12, 26, 18 );
  ```

  ```text
  2.750945
  ```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `my $result = hdd_double_sine( $t_min, $t_max, $t_min_next, $base );` The single-precision twin is `hdd_double_sine_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | finite |
  | `t_min_next` | number | temperature; one unit for all temperatures | lowest temperature of the next day | finite |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs.
- **Errors:** Causes: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_double_sine -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_double_sine);

  printf "%.6f\n", hdd_double_sine( 5, 20, 8, 15.5 );
  ```

  ```text
  3.400424
  ```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `my $result = cdd_double_sine( $t_min, $t_max, $t_min_next, $base );` The single-precision twin is `cdd_double_sine_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_min` | number | temperature; one unit for all temperatures | lowest temperature of the day | finite |
  | `t_max` | number | temperature; one unit for all temperatures | highest temperature of the day | finite |
  | `t_min_next` | number | temperature; one unit for all temperatures | lowest temperature of the next day | finite |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs.
- **Errors:** Causes: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_double_sine -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_double_sine);

  printf "%.6f\n", cdd_double_sine( 12, 26, 14, 18 );
  ```

  ```text
  2.883962
  ```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `my $result = hdd_hourly( $temps, $base );` The single-precision twin is `hdd_hourly_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | array reference of numbers | temperature; one unit for all temperatures | hourly temperatures | at least one, all finite |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  Both are in the same temperature unit.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:** Causes: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_hourly -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_hourly);

  printf "%.6f\n", hdd_hourly( [ 5, 8, 12, 16, 14, 10 ], 15.5 );
  ```

  ```text
  1.187500
  ```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `my $result = cdd_hourly( $temps, $base );` The single-precision twin is `cdd_hourly_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temps` | array reference of numbers | temperature; one unit for all temperatures | hourly temperatures | at least one, all finite |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |

  Both are in the same temperature unit.

- **Result:** A number (a Perl scalar). Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:** Causes: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_hourly -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_hourly);

  printf "%.6f\n", cdd_hourly( [ 17, 20, 25, 28, 24, 19 ], 18 );
  ```

  ```text
  1.083333
  ```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `my $result = degree_day_sum( $days, $base, $kind, $method );` The single-precision twin is `degree_day_sum_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `days` | array reference of `[min, max]` pairs | temperature; one unit for all temperatures | a list of pairs `[t_min, t_max]` | at least one pair, `t_max` not below `t_min` |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |
  | `kind` | integer | none | kind of degree days | `0` for heating, `1` for cooling |
  | `method` | integer | none | daily method | `0` mean, `1` Met Office, `2` single sine |

  The temperatures are finite and in one unit.

- **Result:** A number (a Perl scalar). The sum of the degree days of all days, in the unit of the inputs.
- **Errors:** Causes: The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: degree_day_sum -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(degree_day_sum);

  printf "%.6f\n", degree_day_sum( [ [ 5, 12 ], [ 8, 20 ] ], 15.5, 0, 1 );
  ```

  ```text
  9.625000
  ```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `my $result = hdd_monthly_erbs( $t_mean, $sigma, $base, $days );` The single-precision twin is `hdd_monthly_erbs_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | temperature; one unit for all temperatures | mean temperature of the month | finite |
  | `sigma` | number | temperature; one unit for all temperatures | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |
  | `days` | array reference of `[min, max]` pairs | temperature; one unit for all temperatures | number of days in the month | greater than 0 |

  The temperatures are in one unit.

- **Result:** A number (a Perl scalar). Degree days for the whole month, in the unit of the temperatures.
- **Errors:** Causes: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: hdd_monthly_erbs -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(hdd_monthly_erbs);

  printf "%.6f\n", hdd_monthly_erbs( 8, 3, 15.5, 31 );
  ```

  ```text
  262.526115
  ```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `my $result = cdd_monthly_erbs( $t_mean, $sigma, $base, $days );` The single-precision twin is `cdd_monthly_erbs_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_mean` | number | temperature; one unit for all temperatures | mean temperature of the month | finite |
  | `sigma` | number | temperature; one unit for all temperatures | standard deviation of the daily mean temperatures | greater than 0 |
  | `base` | number | temperature; one unit for all temperatures | base temperature | finite |
  | `days` | array reference of `[min, max]` pairs | temperature; one unit for all temperatures | number of days in the month | greater than 0 |

  The temperatures are in one unit.

- **Result:** A number (a Perl scalar). Degree days for the whole month, in the unit of the temperatures.
- **Errors:** Causes: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: cdd_monthly_erbs -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(cdd_monthly_erbs);

  printf "%.6f\n", cdd_monthly_erbs( 22, 3, 18, 30 );
  ```

  ```text
  172.677200
  ```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `my $result = balance_point( $t_set, $gains, $ua );` The single-precision twin is `balance_point_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_set` | number | temperature; one unit for all temperatures | wanted indoor temperature | finite |
  | `gains` | number | W | mean free heat from people | lights and sun, finite, for example in W |
  | `ua` | number | W/K | heat loss coefficient | greater than 0, for example in W/K |

- **Result:** A number (a Perl scalar). The balance point, in the temperature unit of `t_set`.
- **Errors:** Causes: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: balance_point -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(balance_point);

  printf "%.6f\n", balance_point( 20, 200, 100 );
  ```

  ```text
  18.000000
  ```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `my $result = degree_day_energy( $ua, $degree_days, $efficiency );` The single-precision twin is `degree_day_energy_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ua` | number | W/K | heat loss coefficient | at least 0, for example in W/K |
  | `degree_days` | number | the unit that your other inputs use | degree days of the period | at least 0 |
  | `efficiency` | number | 0.9 | a plain number greater than 0 | for example 0.9; it can be above 1 |

- **Result:** A number (a Perl scalar). Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:** Causes: An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: degree_day_energy -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(degree_day_energy);

  printf "%.6f\n", degree_day_energy( 150, 2500, 0.9 );
  ```

  ```text
  10000000.000000
  ```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `my $result = ua_from_energy( $energy, $degree_days, $efficiency );` The single-precision twin is `ua_from_energy_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | number | Wh | energy used | at least 0, for example in Wh |
  | `degree_days` | number | the unit that your other inputs use | degree days of the same period | greater than 0 |
  | `efficiency` | number | none | a plain number greater than 0; it can be above 1 | finite |

- **Result:** A number (a Perl scalar). The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:** Causes: An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: ua_from_energy -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(ua_from_energy);

  printf "%.6f\n", ua_from_energy( 9_000_000, 2500, 0.9 );
  ```

  ```text
  135.000000
  ```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `my $result = stack_pressure( $rho_out, $g, $height, $t_in, $t_out );` The single-precision twin is `stack_pressure_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_out` | number | kg/m^3 | outside air density | greater than 0, for example in kg/m^3 |
  | `g` | number | 9.81 m/s^2 | gravity | greater than 0, for example 9.81 m/s^2 |
  | `height` | number | m | height above the neutral level | finite, can be negative, for example in m |
  | `t_in` | number | kelvin | inside and outside absolute temperatures | greater than 0, for example in kelvin |
  | `t_out` | number | kelvin | inside and outside absolute temperatures | greater than 0, for example in kelvin |

- **Result:** A number (a Perl scalar). A pressure difference, in pascals when you use the units above.
- **Errors:** Causes: An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: stack_pressure -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(stack_pressure);

  printf "%.6f\n", stack_pressure( 1.2, 9.81, 10, 293.15, 273.15 );
  ```

  ```text
  8.031383
  ```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `my $result = wind_pressure( $rho, $cp, $speed );` The single-precision twin is `wind_pressure_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number | kg/m^3 | air density | greater than 0, for example in kg/m^3 |
  | `cp` | number | none | wind pressure coefficient | a plain number that you choose; it can be negative |
  | `speed` | number | m/s | wind speed | at least 0, for example in m/s |

- **Result:** A number (a Perl scalar). A pressure difference, in pascals when you use the units above.
- **Errors:** Causes: An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: wind_pressure -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(wind_pressure);

  printf "%.6f\n", wind_pressure( 1.2, 0.6, 5 );
  ```

  ```text
  9.000000
  ```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `my $result = power_law_flow( $c, $n, $dp );` The single-precision twin is `power_law_flow_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | the unit that your other inputs use | flow coefficient | at least 0 |
  | `n` | number | the unit that your other inputs use | exponent | greater than 0 and at most 1 |
  | `dp` | number | Pa | pressure difference | finite, can be negative, for example in Pa |

- **Result:** A number (a Perl scalar). The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:** Causes: An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: power_law_flow -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(power_law_flow);

  printf "%.6f\n", power_law_flow( 0.02, 0.65, 10 );
  ```

  ```text
  0.089337
  ```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `my $result = leakage_area( $c, $n, $dp_ref, $rho, $cd );` The single-precision twin is `leakage_area_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | the unit that your other inputs use | flow coefficient | at least 0 |
  | `n` | number | the unit that your other inputs use | exponent | greater than 0 and at most 1 |
  | `dp_ref` | number | 4 Pa | reference pressure difference | greater than 0, for example 4 Pa |
  | `rho` | number | the unit that your other inputs use | air density | greater than 0 |
  | `cd` | number | the unit that your other inputs use | discharge coefficient | greater than 0; use 1 for an effective leakage area |

- **Result:** A number (a Perl scalar). An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:** Causes: An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: leakage_area -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(leakage_area);

  printf "%.6f\n", leakage_area( 0.02, 0.65, 4, 1.2, 1 );
  ```

  ```text
  0.019073
  ```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `my $result = superpose_flows( $q_stack, $q_wind, $n, $b );` The single-precision twin is `superpose_flows_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q_stack` | number | the unit that your other inputs use | flow from the stack effect | at least 0 |
  | `q_wind` | number | the unit that your other inputs use | flow from the wind | at least 0, same unit |
  | `n` | number | the unit that your other inputs use | flow exponent | greater than 0 and at most 1 |
  | `b` | number | the unit that your other inputs use | interaction factor | finite, your own choice |

- **Result:** A number (a Perl scalar). The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:** Causes: An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: superpose_flows -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(superpose_flows);

  printf "%.6f\n", superpose_flows( 0.03, 0.04, 0.5, 0.1 );
  ```

  ```text
  0.051186
  ```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `my $result = sherman_grimsrud_flow( $ela, $dt, $wind, $c_stack, $c_wind );` The single-precision twin is `sherman_grimsrud_flow_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ela` | number | the unit that your other inputs use | effective leakage area | at least 0 |
  | `dt` | number | temperature; one unit for all temperatures | indoor minus outdoor temperature | can be negative |
  | `wind` | number | the unit that your other inputs use | wind speed | at least 0 |
  | `c_stack` | number | the unit that your other inputs use | your coefficients for the stack and the wind effect | at least 0 |
  | `c_wind` | number | the unit that your other inputs use | your coefficients for the stack and the wind effect | at least 0 |

  All are finite and in units that agree with your coefficients.

- **Result:** A number (a Perl scalar). An air flow, in the flow unit of your coefficients.
- **Errors:** Causes: An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: sherman_grimsrud_flow -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(sherman_grimsrud_flow);

  printf "%.6f\n", sherman_grimsrud_flow( 0.05, 15, 4, 0.0002, 0.0003 );
  ```

  ```text
  0.004416
  ```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `my $result = enhanced_flow( $c, $n, $dt, $wind, $c_stack, $c_wind, $shelter );` The single-precision twin is `enhanced_flow_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | number | the unit that your other inputs use | flow coefficient | at least 0 |
  | `n` | number | the unit that your other inputs use | exponent | greater than 0 and at most 1 |
  | `dt` | number | temperature; one unit for all temperatures | indoor minus outdoor temperature | can be negative |
  | `wind` | number | the unit that your other inputs use | wind speed | at least 0 |
  | `c_stack` | number | the unit that your other inputs use | your coefficients | at least 0 |
  | `c_wind` | number | the unit that your other inputs use | your coefficients | at least 0 |
  | `shelter` | number | the unit that your other inputs use | how much nearby objects slow the wind | at least 0 |

  All are finite.

- **Result:** A number (a Perl scalar). An air flow, in the flow unit of `c`.
- **Errors:** Causes: An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: enhanced_flow -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(enhanced_flow);

  printf "%.6f\n", enhanced_flow( 0.02, 0.65, 15, 4, 0.0002, 0.0003, 0.8 );
  ```

  ```text
  0.000036
  ```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `my $result = air_changes_per_hour( $flow, $volume );` The single-precision twin is `air_changes_per_hour_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | number | m^3/s | air flow per second | at least 0, for example in m^3/s |
  | `volume` | number | m^3 | volume of the building | greater than 0, same volume unit, for example in m^3 |

- **Result:** A number (a Perl scalar). Air changes per hour.
- **Errors:** Causes: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: air_changes_per_hour -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(air_changes_per_hour);

  printf "%.6f\n", air_changes_per_hour( 0.05, 300 );
  ```

  ```text
  0.600000
  ```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `my $result = power_law_fit( $dp, $q );` The single-precision twin is `power_law_fit_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | array reference of numbers | a pressure unit that you choose, for example Pa | measured pressure differences | at least 2, all finite and greater than 0, not all equal |
  | `q` | array reference of numbers | a flow unit that you choose | measured flows in the same order | same length, all finite and greater than 0 |

- **Result:** A hash reference with the keys `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
- **Errors:** Causes: There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: power_law_fit -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(power_law_fit);

  my $result = power_law_fit( [ 1, 4, 9 ], [ 2, 4, 6 ] );
  printf "%.6f %.6f %.6f\n", @{$result}{qw(c n r_squared)};
  ```

  ```text
  2.000000 0.500000 1.000000
  ```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `my $result = rc1_time_constant( $r, $c );` The single-precision twin is `rc1_time_constant_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0, for example in K/W |
  | `c` | number | J/K | heat capacity | greater than 0, for example in J/K |

- **Result:** A number (a Perl scalar). A time, in seconds when you use the units above.
- **Errors:** Causes: `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: rc1_time_constant -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(rc1_time_constant);

  printf "%.6f\n", rc1_time_constant( 0.01, 1_000_000 );
  ```

  ```text
  10000.000000
  ```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `my $result = rc1_steady( $r, $t_out, $q );` The single-precision twin is `rc1_steady_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0, for example in K/W |
  | `t_out` | number | temperature; one unit for all temperatures | outside temperature | finite |
  | `q` | number | W | heat input | finite, for example in W; negative means cooling |

- **Result:** A number (a Perl scalar). A temperature, in the unit of `t_out`.
- **Errors:** Causes: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: rc1_steady -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(rc1_steady);

  printf "%.6f\n", rc1_steady( 0.01, 5, 1500 );
  ```

  ```text
  20.000000
  ```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `my $result = rc1_step( $r, $c, $dt, $t0, $t_out, $q );` The single-precision twin is `rc1_step_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0, for example in K/W |
  | `c` | number | J/K | heat capacity | greater than 0, for example in J/K |
  | `dt` | number | s | length of the step | at least 0, for example in s |
  | `t0` | number | temperature; one unit for all temperatures | start temperature | finite |
  | `t_out` | number | temperature; one unit for all temperatures | outside temperature | finite |
  | `q` | number | W | heat input | for example in W |

  All are finite.

- **Result:** A number (a Perl scalar). The temperature at the end of the step, in the unit of `t0`.
- **Errors:** Causes: An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: rc1_step -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(rc1_step);

  printf "%.6f\n", rc1_step( 0.01, 1_000_000, 3600, 20, 5, 1500 );
  ```

  ```text
  20.000000
  ```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `my $result = rc1_heat_for_setpoint( $r, $c, $dt, $t0, $t_out, $t_set );` The single-precision twin is `rc1_heat_for_setpoint_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | number | K/W | thermal resistance | greater than 0, for example in K/W |
  | `c` | number | J/K | heat capacity | greater than 0, for example in J/K |
  | `dt` | number | s | length of the step | greater than 0, for example in s |
  | `t0` | number | temperature; one unit for all temperatures | start temperature | finite |
  | `t_out` | number | temperature; one unit for all temperatures | outside temperature | finite |
  | `t_set` | number | temperature; one unit for all temperatures | wanted temperature at the end | finite |

  All are finite.

- **Result:** A number (a Perl scalar). A constant heat input, for example in W. A negative value means cooling.
- **Errors:** Causes: An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: rc1_heat_for_setpoint -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(rc1_heat_for_setpoint);

  printf "%.6f\n", rc1_heat_for_setpoint( 0.01, 1_000_000, 3600, 15, 5, 20 );
  ```

  ```text
  2653.856589
  ```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `my $result = two_node_steady( $net, $t_out, $q_air, $q_mass );` The single-precision twin is `two_node_steady_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | none | the two-node model | hash reference with the keys `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`; capacities greater than 0, conductances at least 0, each node has a path to the outside |
  | `t_out` | number | temperature; one unit for all temperatures | outside temperature | finite |
  | `q_air` | number | W | heat input to the air | for example in W |
  | `q_mass` | number | W | heat input to the mass | for example in W |

  All are finite.

- **Result:** An array reference with two numbers. It holds `[air, mass]` of temperatures, in the unit of `t_out`.
- **Errors:** Causes: An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: two_node_steady -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(two_node_steady);

  my $result = two_node_steady( { c_air => 200_000, c_mass => 5_000_000, g_air_out => 20, g_air_mass => 100, g_mass_out => 10 }, 5, 1000, 0 );
  printf "%.6f %.6f\n", @{$result};
  ```

  ```text
  39.375000 36.250000
  ```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `my $result = two_node_time_constants( $net );` The single-precision twin is `two_node_time_constants_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | none | the two-node model | hash reference with the keys `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`; capacities greater than 0, conductances at least 0, each node has a path to the outside |

- **Result:** An array reference with two numbers. It holds `[long, short]` of times, in seconds when you use J/K and W/K.
- **Errors:** Causes: A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: two_node_time_constants -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(two_node_time_constants);

  my $result = two_node_time_constants( { c_air => 200_000, c_mass => 5_000_000, g_air_out => 20, g_air_mass => 100, g_mass_out => 10 } );
  printf "%.6f %.6f\n", @{$result};
  ```

  ```text
  192753.760554 1621.239446
  ```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `my $result = two_node_step( $net, $dt, $state, $t_out, $q_air, $q_mass );` The single-precision twin is `two_node_step_f32`. It takes the same arguments in the same order, rounds each number to single precision and returns the single-precision result as a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | hash reference | none | the two-node model | hash reference with the keys `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`; capacities greater than 0, conductances at least 0, each node has a path to the outside |
  | `dt` | number | s | length of the step | at least 0, for example in s |
  | `state` | array reference `[air, mass]` | temperature; one unit for all temperatures | the start temperatures `[air, mass]` | finite |
  | `t_out` | number | temperature; one unit for all temperatures | outside temperature | finite |
  | `q_air` | number | W | heat inputs | for example in W |
  | `q_mass` | number | W | heat inputs | for example in W |

  All are finite.

- **Result:** An array reference with two numbers. It holds `[air, mass]` of temperatures at the end of the step.
- **Errors:** Causes: An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. The call throws `Math::RiceMath::EnergyBasic::Error::InvalidInput` for a bad input. Read its `field` to find the input that you must correct. It throws `Math::RiceMath::EnergyBasic::Error::NoValue` when the result is too large or not finite. Then use smaller inputs or inputs that are more plausible.
- **Example:**

  <!-- example: two_node_step -->

  ```perl
  use Math::RiceMath::EnergyBasic qw(two_node_step);

  my $result = two_node_step( { c_air => 200_000, c_mass => 5_000_000, g_air_out => 20, g_air_mass => 100, g_mass_out => 10 }, 3600, [ 15, 15 ], 5, 1000, 0 );
  printf "%.6f %.6f\n", @{$result};
  ```

  ```text
  20.979559 15.207304
  ```

- **Method:** It uses the exact solution of the two linked equations over the step.

## Errors

A native failure throws an object of a class that derives from `Math::RiceMath::EnergyBasic::Error`.
The classes are `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`, all in that
namespace. `InvalidInput` means that an input is wrong. `NoValue` means that the result is too
large or not finite. The object turns into a message when you print it.

Catch an error with `eval`. Save `$@` at once, then check `ref` and `->isa` before you use a field:

```perl
my $ok = eval { balance_point( 20, 200, 0 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::EnergyBasic::Error') ) {
        warn $error->kind_name, ' in ', $error->field, ': ', $error->reason, "\n";
    }
}
```

The fields of the object:

- `status`: the full C status code.
- `kind` and `kind_name`: the kind of error (`invalid_input`, `no_value`, `null_pointer`, `panic`,
  `unknown_error`).
- `field`: the name of the input that the error is about.
- `reason`: why the call failed.
- `position`: the argument position, counted from zero, or `undef` when no position applies.
- `expected`, `found`, `index`, `expected_value` and `found_value`: numbers that the library gives
  for some errors. Each is `undef` when the library gives none.

`LibraryNotFound` is thrown when the shared library is missing. It lists the override path and the
checkout path that the module tried. It has no native fields. A wrong number of arguments, a wrong
reference type or a wrong array shape can fail before the library call. Perl then throws an
ordinary exception, not an object of these classes. Handle it separately.

## Number types

- Perl numbers are double-precision. The f64 functions use them as they are.
- A `_f32` function rounds each input to single precision and returns the single-precision
  result as a Perl number.
- `kind` and `method` are integers (`0`, `1` or `2`).
- An array is an array reference. A model is a hash reference. A simulation or a bin function
  fills an array that you give: size it first, one entry for each step.
- The module copies a changed array back only when the call succeeds. Your inputs stay unchanged.

## Accuracy

The results of the Perl module have the same bits as the results of the Rust library, because both
call the same compiled code. The Rust results of 32 functions were compared with high-precision
reference values (70 digits) for f64 and f32. In total 2,286 cases for each type were compared,
and 439 (f64) and 444 (f32) of them are cases that must give an error. The largest error is 3.389
(f64) and 2.139 (f32). The unit is the machine epsilon times the scale of the value, and the limit
that was set is 16. The Perl tests replay the same cases through the public Perl calls. These
numbers are results of the cases that were tried. They are not a promise for all inputs. The
comparison checks the formulas and their code. It does not compare the results with measured
buildings or with published tables.

## Release notes

Newest first. Only what a Perl user can see. The full list is in
[CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

- **Unreleased:** the Perl module `Math::RiceMath::EnergyBasic` 0.1.1 is in this repository. It is
  in no package registry. Build it from a checkout, as the Install section shows.
- **Rust 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07):** the Rust library, which has the same
  calculations. The Perl module gives the same results as the Rust library.

## Help

Ask a question or report a fault on the
[issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

These notes are for people who work on the module.

FFI::Platypus calls the stateless C library; the binding contains no numerical
formulas. FFI::Platypus 2.00 or later is the only runtime dependency outside the
Perl core. The C library performs calculations and domain validation, preserving
the Rust result bits. Building the C library needs Rust; using an already built
shared library needs Perl and FFI::Platypus, without a Perl XS build for this dist.
See [the C API](c-api.md) for the native interface and input domains.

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
with this page. `21-dist.t` copies the manifest files to a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`,
and checks the tarball contents. It skips with a reason if `make` is unavailable.
It does not run distribution targets in the checkout or leave generated files
there. The full gate must end with `GATE GREEN`.

The example blocks of this page are checked by `perl/t/20-docs.t`: the test runs the program of
each block and compares its output with the block after it. The values of the blocks were made with
the Rust library, which gives the same bits as the C library that the module calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
