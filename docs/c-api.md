# ricemath-energy-basic, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

ricemath-energy-basic does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

The C library is a thin layer over the Rust crate. It has no formula of its own. Each result has the same bits as the Rust result of the same real type. The library keeps no state, so it is safe to call from many threads. The header `capi/include/ricemath_energybasic.h` also works in C++.

## Install

The C library is in this repository. It is in no package registry. You can build it from a checkout or download a prebuilt archive. You need a Rust toolchain (1.85 or newer) and a C compiler. The library supports Linux, and the build for a microcontroller is in the technical notes. Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

The build makes `target/release/libricemath_energy_basic_capi.a` and the shared library next to it. Link the static library into a C99 program `prog.c`:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_energy_basic_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself by its short name (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it through the search path or a standard folder, not through the build folder. Set `-Wl,-rpath` to a folder of your choice to run it from there.

The include line is:

```c
#include "ricemath_energybasic.h"
```

The header is generated. Do not edit it by hand.

## Prebuilt archives

Download the archives from [GitHub Releases](https://github.com/ricemath/ricemath-energy-basic/releases).
Each archive contains the C99 header in `include/` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

The archive name is `ricemath-energy-basic-capi-<version>-<target>.tar.gz`.
Windows archives use `ricemath-energy-basic-capi-<version>-<target>.zip`.

Use the normal archive unless you have a reason not to. It runs on every processor of its target and is the recommended download.

| Archive | System | Libraries |
|---|---|---|
| `x86_64-unknown-linux-gnu` (normal, recommended) | Linux, x86-64 | Shared `.so` and static `.a` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64 | Shared `.so` and static `.a` |
| `x86_64-apple-darwin` | macOS, Intel | Shared `.dylib` and static `.a` |
| `aarch64-apple-darwin` | macOS, Apple silicon | Shared `.dylib` and static `.a` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | Shared `.dll`, import `.dll.lib`, and static `.lib` when built |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | Shared `.dll`, import `.dll.lib`, and static `.lib` when built |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64-v3 processors | Shared `.so` and static `.a` |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64-v4 processors | Shared `.so` and static `.a` |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64-v3 processors | Shared `.dll`, import `.dll.lib`, and static `.lib` when built |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64-v4 processors | Shared `.dll`, import `.dll.lib`, and static `.lib` when built |

The archives for a fixed processor level are named `ricemath-energy-basic-capi-<version>-<target>-<level>`.
They are built with `-C target-feature=-fma`, so no fused multiply-add changes a result bit.
Each one is replayed against the baseline results before it is packed.
When the build machine has no x86-64-v4 processor, the archive is built and not run. The release text then says `<target> x86-64-v4: built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The end of the output lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program from a level archive stops on a processor below that level.

Download `SHA256SUMS.txt` and all ten archives from the same release.
Put these files in one folder.
Run this command in that folder before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
Use the header and libraries from the same archive.
The link commands above also apply to Linux archives.
Set the include path to the archive's `include/` folder.
Set the library path to its `lib/` folder.

Tag pushes with names `v<version>` or `c-v<version>` attach these files to a release.
The tag version must equal the version in `Cargo.toml`.
A manual workflow run builds archives for inspection.
It does not upload files to a release.
The workflow fixes archive entry order, times, and permissions.
It uses a fixed Rust version and locked dependencies.

## Quick start

This program gets a result. It computes the heating degree days of one day with the lowest temperature 5, the highest 20 and the base 15.5:

```c
#include "ricemath_energybasic.h"
#include <stdio.h>

int main(void)
{
    double degree_days;
    int32_t code = rm_energybasic_hdd_met_office(5, 20, 15.5, &degree_days, NULL);
    if (code != RM_ENERGYBASIC_OK) {
        return 1;
    }
    printf("heating degree days: %.17g\n", degree_days);
    return 0;
}
```

```text
heating degree days: 4.125
```

This program shows an error. The highest temperature 5 is below the lowest temperature 10, so the call fails. The code `513` is `1 + 256 * (1 + 1)`: kind 1 (`invalid_input`) at argument position 1 (`t_max`):

```c
#include "ricemath_energybasic.h"
#include <stdio.h>

int main(void)
{
    double degree_days;
    rm_energybasic_error_detail detail;
    int32_t code = rm_energybasic_hdd_mean(10, 5, 18, &degree_days, &detail);
    if (code != RM_ENERGYBASIC_OK) {
        printf("code=%d kind=%s argument=%d field=%s reason=%s\n", (int)code,
               rm_energybasic_error_kind_name(code), (int)(code / 256 - 1), detail.field, detail.reason);
        return 1;
    }
    return 0;
}
```

```text
code=513 kind=invalid_input argument=1 field=t_max reason=must be at least t_min
```

## Number types

Each function with only real parameters has four forms. The name `rm_energybasic_NAME` takes `double`. The ending `_f32` takes `float`. The ending `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter. The ending `_i64` takes an `int64_t` for each real parameter.

The `_i64` form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. The `_i64` form does not round: an integer that `double` cannot hold gives an error. An `int32_t` goes into `_i64` with no loss.

A function with an exact formula (only `+`, `-`, `*`, `/`) gives its result as an `rm_ratio`. A result that does not fit in two `int64_t` values is an error (kind `no_value`). Any other function gives a `double` from its plain form, and the `_ratio` form rounds each ratio one time. A denominator of 0 is an error (kind `invalid_input`).

```c
rm_ratio exact;
rm_energybasic_balance_point_ratio((rm_ratio){21, 1}, (rm_ratio){600, 1}, (rm_ratio){200, 1}, &exact, NULL);
printf("balance_point_ratio=%lld/%lld\n", (long long)exact.num, (long long)exact.den);
rm_energybasic_balance_point_i64(21, 600, 200, &exact, NULL);
printf("balance_point_i64=%lld/%lld\n", (long long)exact.num, (long long)exact.den);
double days;
rm_energybasic_hdd_mean_i64(4, 16, 18, &days, NULL);
printf("hdd_mean_i64=%.1f\n", days);
int32_t code = rm_energybasic_hdd_mean_i64(9007199254740993, 16, 18, &days, NULL);
printf("2^53+1 code=%d\n", (int)code);
code = rm_energybasic_hdd_mean_ratio((rm_ratio){1, 0}, (rm_ratio){16, 1}, (rm_ratio){18, 1}, &days, NULL);
printf("denominator 0 code=%d\n", (int)code);
float single;
rm_energybasic_balance_point_f32(21.0f, 600.0f, 200.0f, &single, NULL);
printf("balance_point_f32=%.1f\n", (double)single);
```

```text
balance_point_ratio=18/1
balance_point_i64=18/1
hdd_mean_i64=8.0
2^53+1 code=257
denominator 0 code=257
balance_point_f32=18.0
```

These functions have no `_ratio` and `_i64` form here, because a list, an array, a structure or an output array needs memory that the library does not allocate: `power_law_fit`, `degree_day_regression`, `variable_base_fit`, `ach_from_decay_series`, `iso13790_5r1c_step_cn`, `iso13790_5r1c_step_exact`, `iso13790_5r1c_demand_cn`, `iso13790_gain_split`, `degree_days_hitchin_months`, `neutral_level`, `two_node_steady`, `two_node_step`, `two_node_simulate`, `hdd_hourly`, `cdd_hourly`, `degree_day_sum`, `degree_days_from_bins`, `bin_energy`, `heating_energy_year` and `heating_energy_from_degree_days`. The missing names are `power_law_fit_ratio` `power_law_fit_i64` `degree_day_regression_ratio` `degree_day_regression_i64` `variable_base_fit_ratio` `variable_base_fit_i64` `ach_from_decay_series_ratio` `ach_from_decay_series_i64` `iso13790_5r1c_step_cn_ratio` `iso13790_5r1c_step_cn_i64` `iso13790_5r1c_step_exact_ratio` `iso13790_5r1c_step_exact_i64` `iso13790_5r1c_demand_cn_ratio` `iso13790_5r1c_demand_cn_i64` `iso13790_gain_split_ratio` `iso13790_gain_split_i64` `degree_days_hitchin_months_ratio` `degree_days_hitchin_months_i64` `neutral_level_ratio` `neutral_level_i64` `two_node_steady_ratio` `two_node_steady_i64` `two_node_step_ratio` `two_node_step_i64` `two_node_simulate_ratio` `two_node_simulate_i64` `hdd_hourly_ratio` `hdd_hourly_i64` `cdd_hourly_ratio` `cdd_hourly_i64` `degree_day_sum_ratio` `degree_day_sum_i64` `degree_days_from_bins_ratio` `degree_days_from_bins_i64` `bin_energy_ratio` `bin_energy_i64` `heating_energy_year_ratio` `heating_energy_year_i64` `heating_energy_from_degree_days_ratio` `heating_energy_from_degree_days_i64`.

## Functions

Each function has the name `rm_energybasic_<function>` for `double` values. Add `_f32` for `float` values. Every function returns an `int32_t` status: 0 is success. The result goes to the output pointers at the end of the argument list, before `detail`. The library does not convert units. Use one consistent set of units in each call. The index links each name to its section. The sections follow in the same order.

| Function | What it does |
|---|---|
| [`hdd_mean`](#hdd_mean) | Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. |
| [`cdd_mean`](#cdd_mean) | Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. |
| [`hdd_met_office`](#hdd_met_office) | Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. |
| [`cdd_met_office`](#cdd_met_office) | Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. |
| [`hdd_single_sine`](#hdd_single_sine) | Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. |
| [`cdd_single_sine`](#cdd_single_sine) | Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. |
| [`hdd_double_sine`](#hdd_double_sine) | Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. |
| [`cdd_double_sine`](#cdd_double_sine) | Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. |
| [`hdd_hourly`](#hdd_hourly) | Tells you how many heating degree days a list of hourly temperatures gives. |
| [`cdd_hourly`](#cdd_hourly) | Tells you how many cooling degree days a list of hourly temperatures gives. |
| [`degree_day_sum`](#degree_day_sum) | Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. |
| [`hdd_monthly_erbs`](#hdd_monthly_erbs) | Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. |
| [`cdd_monthly_erbs`](#cdd_monthly_erbs) | Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. |
| [`balance_point`](#balance_point) | Tells you the outside temperature below which a building needs heat. |
| [`degree_day_energy`](#degree_day_energy) | Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. |
| [`ua_from_energy`](#ua_from_energy) | Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. |
| [`stack_pressure`](#stack_pressure) | Tells you the pressure that warm air makes when it rises in a building. |
| [`wind_pressure`](#wind_pressure) | Tells you the pressure that wind puts on a wall. |
| [`power_law_flow`](#power_law_flow) | Tells you how much air flows through the leaks of a building at a given pressure difference. |
| [`leakage_area`](#leakage_area) | Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. |
| [`superpose_flows`](#superpose_flows) | Tells you the total air flow when the stack effect and the wind work together. |
| [`sherman_grimsrud_flow`](#sherman_grimsrud_flow) | Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. |
| [`enhanced_flow`](#enhanced_flow) | Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. |
| [`air_changes_per_hour`](#air_changes_per_hour) | Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. |
| [`power_law_fit`](#power_law_fit) | Finds the flow coefficient and the exponent of a building from blower-door measurements. |
| [`rc1_time_constant`](#rc1_time_constant) | Tells you how fast a room or a wall reacts to a change in outside temperature. |
| [`rc1_steady`](#rc1_steady) | Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. |
| [`rc1_step`](#rc1_step) | Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. |
| [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint) | Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. |
| [`two_node_steady`](#two_node_steady) | Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. |
| [`two_node_time_constants`](#two_node_time_constants) | Tells you how fast a two-node model reacts. |
| [`two_node_step`](#two_node_step) | Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. |
| [`rc_network_steady`](#rc_network_steady) | Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time. |
| [`rc_network_time_constants`](#rc_network_time_constants) | Gives the time constants of the network: how fast each mode of the network settles. |
| [`rc_network_step_exact`](#rc_network_step_exact) | Moves the node temperatures forward by one time step. |
| [`rc_network_step_cn`](#rc_network_step_cn) | The same step with the Crank-Nicolson method. |
| [`iso13790_5r1c_step_exact`](#iso13790_5r1c_step_exact) | Moves a building of the ISO 13790 5R1C model forward by one step. |
| [`iso13790_5r1c_step_cn`](#iso13790_5r1c_step_cn) | The same step with the Crank-Nicolson method. |
| [`iso13790_5r1c_demand_cn`](#iso13790_5r1c_demand_cn) | Gives the heat power that keeps the air at a set temperature over one step. |
| [`iso13790_gain_split`](#iso13790_gain_split) | Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass. |
| [`hdd_single_triangle`](#hdd_single_triangle) | Tells you how many heating degree days one day gives. |
| [`cdd_single_triangle`](#cdd_single_triangle) | Tells you how many cooling degree days one day gives. |
| [`hdd_double_triangle`](#hdd_double_triangle) | Tells you how many heating degree days one day gives. |
| [`cdd_double_triangle`](#cdd_double_triangle) | Tells you how many cooling degree days one day gives. |
| [`degree_day_regression`](#degree_day_regression) | Fits a line through the energy use and the degree days of many periods. |
| [`variable_base_fit`](#variable_base_fit) | Tries many base temperatures and keeps the one that fits the energy use best. |
| [`ach_from_decay`](#ach_from_decay) | Tells you the air change rate of a room from two measures of a tracer gas, one after the other. |
| [`ach_from_decay_series`](#ach_from_decay_series) | Tells you the air change rate of a room from many measures of a tracer gas over time. |
| [`ach_from_constant_injection`](#ach_from_constant_injection) | Tells you the air change rate of a room when you add a tracer gas at a constant rate and wait for a steady concentration. |
| [`hdd_monthly_hitchin`](#hdd_monthly_hitchin) | Tells you the heating degree days of one month from its mean temperature. |
| [`cdd_monthly_hitchin`](#cdd_monthly_hitchin) | Tells you the cooling degree days of one month from its mean temperature. |
| [`degree_days_hitchin_months`](#degree_days_hitchin_months) | Adds the Hitchin degree days of many months. |
| [`cdd_single_sine_horizontal`](#cdd_single_sine_horizontal) | Tells you the cooling degree days of one day when the temperature has an upper limit. |
| [`cdd_single_sine_vertical`](#cdd_single_sine_vertical) | Tells you the cooling degree days of one day when the cooling system does not work above an upper limit. |
| [`cdd_double_sine_horizontal`](#cdd_double_sine_horizontal) | Tells you the cooling degree days of one day, with a capped temperature, when you also know the lowest temperature of the next day. |
| [`cdd_double_sine_vertical`](#cdd_double_sine_vertical) | Tells you the cooling degree days of one day, with no cooling above a limit, when you also know the lowest temperature of the next day. |
| [`wind_speed_power_law`](#wind_speed_power_law) | Tells you the wind speed at one height from the wind speed at another height. |
| [`wind_speed_log_law`](#wind_speed_log_law) | Tells you the wind speed at one height from the wind speed at another height. |
| [`wind_speed_site`](#wind_speed_site) | Tells you the wind speed at your site from the wind speed at a weather station. |
| [`wind_pressure_at_height`](#wind_pressure_at_height) | Tells you the wind pressure at one height from the wind speed at a reference height. |
| [`neutral_level`](#neutral_level) | Tells you the height where the air pressure inside equals the air pressure outside. |
| [`stack_flows`](#stack_flows) | Tells you the air flow of each leak of a building that stack effect drives. |
| [`rc1_simulate`](#rc1_simulate) | Tells you the temperature of a one-node model after each of many time steps. |
| [`rc1_heat_for_setpoints`](#rc1_heat_for_setpoints) | Tells you the heat that a one-node model needs in each of many time steps to reach a wanted temperature at the end of each step. |
| [`two_node_simulate`](#two_node_simulate) | Tells you the two temperatures (air and mass) of a two-node model after each of many time steps. |
| [`temperature_bins`](#temperature_bins) | Counts how many hourly temperatures fall into each bin of equal width. |
| [`degree_days_from_bins`](#degree_days_from_bins) | Tells you the degree days of a period from bins of temperature and the hours in each bin. |
| [`bin_energy`](#bin_energy) | Tells you the heating energy of a building from bins of temperature and the hours in each bin. |

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `rm_energybasic_hdd_mean`, from the header:

```c
int32_t rm_energybasic_hdd_mean(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. Single precision: `rm_energybasic_hdd_mean_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_mean(10, 20, 18, &result, NULL) == 0) {
    printf("hdd_mean %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_mean_f32(10, 20, 18, &single, NULL) == 0) {
    printf("hdd_mean_f32 %.9g\n", (double)single);
}
```

```text
hdd_mean 3
hdd_mean_f32 3
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `rm_energybasic_cdd_mean`, from the header:

```c
int32_t rm_energybasic_cdd_mean(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. Single precision: `rm_energybasic_cdd_mean_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_mean(10, 30, 18, &result, NULL) == 0) {
    printf("cdd_mean %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_mean_f32(10, 30, 18, &single, NULL) == 0) {
    printf("cdd_mean_f32 %.9g\n", (double)single);
}
```

```text
cdd_mean 2
cdd_mean_f32 2
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `rm_energybasic_hdd_met_office`, from the header:

```c
int32_t rm_energybasic_hdd_met_office(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. Single precision: `rm_energybasic_hdd_met_office_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_met_office(5, 20, 15.5, &result, NULL) == 0) {
    printf("hdd_met_office %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_met_office_f32(5, 20, 15.5, &single, NULL) == 0) {
    printf("hdd_met_office_f32 %.9g\n", (double)single);
}
```

```text
hdd_met_office 4.125
hdd_met_office_f32 4.125
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `rm_energybasic_cdd_met_office`, from the header:

```c
int32_t rm_energybasic_cdd_met_office(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. Single precision: `rm_energybasic_cdd_met_office_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_met_office(10, 30, 18, &result, NULL) == 0) {
    printf("cdd_met_office %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_met_office_f32(10, 30, 18, &single, NULL) == 0) {
    printf("cdd_met_office_f32 %.9g\n", (double)single);
}
```

```text
cdd_met_office 4
cdd_met_office_f32 4
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `rm_energybasic_hdd_single_sine`, from the header:

```c
int32_t rm_energybasic_hdd_single_sine(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. Single precision: `rm_energybasic_hdd_single_sine_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_single_sine(5, 20, 15.5, &result, NULL) == 0) {
    printf("hdd_single_sine %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_single_sine_f32(5, 20, 15.5, &single, NULL) == 0) {
    printf("hdd_single_sine_f32 %.9g\n", (double)single);
}
```

```text
hdd_single_sine 4.0809883631383626
hdd_single_sine_f32 4.08098793
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `rm_energybasic_cdd_single_sine`, from the header:

```c
int32_t rm_energybasic_cdd_single_sine(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | not below `t_min` |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. Single precision: `rm_energybasic_cdd_single_sine_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_single_sine(10, 30, 18, &result, NULL) == 0) {
    printf("cdd_single_sine %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_single_sine_f32(10, 30, 18, &single, NULL) == 0) {
    printf("cdd_single_sine_f32 %.9g\n", (double)single);
}
```

```text
cdd_single_sine 4.2469756386326543
cdd_single_sine_f32 4.2469759
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `rm_energybasic_hdd_double_sine`, from the header:

```c
int32_t rm_energybasic_hdd_double_sine(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. Single precision: `rm_energybasic_hdd_double_sine_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_double_sine(5, 20, 8, 15.5, &result, NULL) == 0) {
    printf("hdd_double_sine %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_double_sine_f32(5, 20, 8, 15.5, &single, NULL) == 0) {
    printf("hdd_double_sine_f32 %.9g\n", (double)single);
}
```

```text
hdd_double_sine 3.4004238151028057
hdd_double_sine_f32 3.40042353
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `rm_energybasic_cdd_double_sine`, from the header:

```c
int32_t rm_energybasic_cdd_double_sine(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | lowest temperature of the day | finite |
| `t_max` | `double` | temperature, one scale for all | highest temperature of the day | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. Single precision: `rm_energybasic_cdd_double_sine_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_double_sine(10, 30, 12, 18, &result, NULL) == 0) {
    printf("cdd_double_sine %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_double_sine_f32(10, 30, 12, 18, &single, NULL) == 0) {
    printf("cdd_double_sine_f32 %.9g\n", (double)single);
}
```

```text
cdd_double_sine 4.3862224655060755
cdd_double_sine_f32 4.38622284
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `rm_energybasic_hdd_hourly`, from the header:

```c
int32_t rm_energybasic_hdd_hourly(const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | `const double *` | temperature, one scale for all | hourly temperatures | at least one, all finite |
| `n` | `size_t` | count | number of items (days, hours or pairs) | the length of the array |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24. Single precision: `rm_energybasic_hdd_hourly_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double temps[] = {10, 12, 15, 20};
double value;
if (rm_energybasic_hdd_hourly(temps, 4, 18, &value, NULL) == 0) {
    printf("hdd_hourly %.17g\n", value);
}
```

```text
hdd_hourly 0.70833333333333337
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `rm_energybasic_cdd_hourly`, from the header:

```c
int32_t rm_energybasic_cdd_hourly(const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | `const double *` | temperature, one scale for all | hourly temperatures | at least one, all finite |
| `n` | `size_t` | count | number of items (days, hours or pairs) | the length of the array |
| `base` | `double` | temperature, one scale for all | base temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24. Single precision: `rm_energybasic_cdd_hourly_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double temps[] = {10, 12, 15, 20};
double value;
if (rm_energybasic_cdd_hourly(temps, 4, 15, &value, NULL) == 0) {
    printf("cdd_hourly %.17g\n", value);
}
```

```text
cdd_hourly 0.20833333333333334
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `rm_energybasic_degree_day_sum`, from the header:

```c
int32_t rm_energybasic_degree_day_sum(const double *days, size_t n, double base, int32_t kind, int32_t method, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `days` | `const double *` | see meaning | a list of pairs `[t_min | t_max]`, at least one pair, `t_max` not below `t_min` |
| `n` | `size_t` | count | number of items (days, hours or pairs) | the length of the array |
| `base` | `double` | temperature, one scale for all | base temperature | finite |
| `kind` | `int32_t` | code | 0 heating, 1 cooling | `RM_ENERGYBASIC_KIND_HEATING` or `RM_ENERGYBASIC_KIND_COOLING` |
| `method` | `int32_t` | code | 0 mean, 1 Met Office, 2 single sine | `RM_ENERGYBASIC_METHOD_*` constant |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The sum of the degree days of all days, in the unit of the inputs. Single precision: `rm_energybasic_degree_day_sum_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double days[] = {5, 15, 8, 22, 12, 30};
double value;
if (rm_energybasic_degree_day_sum(days, 3, 15.5, RM_ENERGYBASIC_KIND_HEATING,
    RM_ENERGYBASIC_METHOD_SINGLE_SINE, &value, NULL) == 0) {
    printf("degree_day_sum %.17g\n", value);
}
```

```text
degree_day_sum 8.6524889409269878
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `rm_energybasic_hdd_monthly_erbs`, from the header:

```c
int32_t rm_energybasic_hdd_monthly_erbs(double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | temperature, one scale for all | mean temperature of the month | finite |
| `sigma` | `double` | temperature | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | `double` | temperature, one scale for all | base temperature | finite |
| `days` | `double` | see meaning | number of days in the month | greater than 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days for the whole month, in the unit of the temperatures. Single precision: `rm_energybasic_hdd_monthly_erbs_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_monthly_erbs(5, 3, 18, 31, &result, NULL) == 0) {
    printf("hdd_monthly_erbs %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_monthly_erbs_f32(5, 3, 18, 31, &single, NULL) == 0) {
    printf("hdd_monthly_erbs_f32 %.9g\n", (double)single);
}
```

```text
hdd_monthly_erbs 413.47889812441184
hdd_monthly_erbs_f32 413.478912
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `rm_energybasic_cdd_monthly_erbs`, from the header:

```c
int32_t rm_energybasic_cdd_monthly_erbs(double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | temperature, one scale for all | mean temperature of the month | finite |
| `sigma` | `double` | temperature | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | `double` | temperature, one scale for all | base temperature | finite |
| `days` | `double` | see meaning | number of days in the month | greater than 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days for the whole month, in the unit of the temperatures. Single precision: `rm_energybasic_cdd_monthly_erbs_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_monthly_erbs(22, 3, 18, 31, &result, NULL) == 0) {
    printf("cdd_monthly_erbs %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_monthly_erbs_f32(22, 3, 18, 31, &single, NULL) == 0) {
    printf("cdd_monthly_erbs_f32 %.9g\n", (double)single);
}
```

```text
cdd_monthly_erbs 179.95963240658043
cdd_monthly_erbs_f32 179.959625
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `rm_energybasic_balance_point`, from the header:

```c
int32_t rm_energybasic_balance_point(double t_set, double gains, double ua, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_set` | `double` | temperature, one scale for all | wanted indoor temperature | finite |
| `gains` | `double` | W | mean free heat from people | lights and sun, finite, for example in W |
| `ua` | `double` | W/K | heat loss coefficient | greater than 0, for example in W/K |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The balance point, in the temperature unit of `t_set`. Single precision: `rm_energybasic_balance_point_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_balance_point(20, 500, 250, &result, NULL) == 0) {
    printf("balance_point %.17g\n", result);
}
float single;
if (rm_energybasic_balance_point_f32(20, 500, 250, &single, NULL) == 0) {
    printf("balance_point_f32 %.9g\n", (double)single);
}
```

```text
balance_point 18
balance_point_f32 18
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `rm_energybasic_degree_day_energy`, from the header:

```c
int32_t rm_energybasic_degree_day_energy(double ua, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ua` | `double` | W/K | heat loss coefficient | at least 0, for example in W/K |
| `degree_days` | `double` | degree days | degree days of the period | at least 0 |
| `efficiency` | `double` | none | a plain number greater than 0 | for example 0.9; it can be above 1 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). Single precision: `rm_energybasic_degree_day_energy_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_degree_day_energy(250, 3000, 0.9, &result, NULL) == 0) {
    printf("degree_day_energy %.17g\n", result);
}
float single;
if (rm_energybasic_degree_day_energy_f32(250, 3000, 0.9, &single, NULL) == 0) {
    printf("degree_day_energy_f32 %.9g\n", (double)single);
}
```

```text
degree_day_energy 20000000
degree_day_energy_f32 20000000
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `rm_energybasic_ua_from_energy`, from the header:

```c
int32_t rm_energybasic_ua_from_energy(double energy, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | `double` | Wh | energy used | at least 0, for example in Wh |
| `degree_days` | `double` | degree days | degree days of the same period | greater than 0 |
| `efficiency` | `double` | none | a plain number greater than 0; it can be above 1 | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The heat loss coefficient. Wh and kelvin days give W/K. Single precision: `rm_energybasic_ua_from_energy_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_ua_from_energy(17000, 3000, 0.9, &result, NULL) == 0) {
    printf("ua_from_energy %.17g\n", result);
}
float single;
if (rm_energybasic_ua_from_energy_f32(17000, 3000, 0.9, &single, NULL) == 0) {
    printf("ua_from_energy_f32 %.9g\n", (double)single);
}
```

```text
ua_from_energy 0.21249999999999999
ua_from_energy_f32 0.212500006
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `rm_energybasic_stack_pressure`, from the header:

```c
int32_t rm_energybasic_stack_pressure(double rho_out, double g, double height, double t_in, double t_out, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_out` | `double` | kg/m^3 | outside air density | greater than 0, for example in kg/m^3 |
| `g` | `double` | m/s^2 | gravity | greater than 0, for example 9.81 m/s^2 |
| `height` | `double` | m | height above the neutral level | finite, can be negative, for example in m |
| `t_in` | `double` | K | inside and outside absolute temperatures | greater than 0, for example in kelvin |
| `t_out` | `double` | K | inside and outside absolute temperatures | greater than 0, for example in kelvin |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). A pressure difference, in pascals when you use the units above. Single precision: `rm_energybasic_stack_pressure_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_stack_pressure(1.2, 9.81, 5, 293.15, 273.15, &result, NULL) == 0) {
    printf("stack_pressure %.17g\n", result);
}
float single;
if (rm_energybasic_stack_pressure_f32(1.2, 9.81, 5, 293.15, 273.15, &single, NULL) == 0) {
    printf("stack_pressure_f32 %.9g\n", (double)single);
}
```

```text
stack_pressure 4.0156916254477233
stack_pressure_f32 4.01569223
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `rm_energybasic_wind_pressure`, from the header:

```c
int32_t rm_energybasic_wind_pressure(double rho, double cp, double speed, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `double` | kg/m^3 | air density | greater than 0, for example in kg/m^3 |
| `cp` | `double` | none | wind pressure coefficient | a plain number that you choose; it can be negative |
| `speed` | `double` | m/s | wind speed | at least 0, for example in m/s |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). A pressure difference, in pascals when you use the units above. Single precision: `rm_energybasic_wind_pressure_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_wind_pressure(1.2, 0.6, 5, &result, NULL) == 0) {
    printf("wind_pressure %.17g\n", result);
}
float single;
if (rm_energybasic_wind_pressure_f32(1.2, 0.6, 5, &single, NULL) == 0) {
    printf("wind_pressure_f32 %.9g\n", (double)single);
}
```

```text
wind_pressure 9
wind_pressure_f32 9
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `rm_energybasic_power_law_flow`, from the header:

```c
int32_t rm_energybasic_power_law_flow(double c, double n, double dp, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | m^3/s at 1 Pa | flow coefficient | at least 0 |
| `n` | `double` | none | exponent | greater than 0 and at most 1 |
| `dp` | `double` | Pa | pressure difference | finite, can be negative, for example in Pa |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The air flow. It has the sign of `dp` and it is 0 when `dp` is 0. Single precision: `rm_energybasic_power_law_flow_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_power_law_flow(0.05, 0.65, 10, &result, NULL) == 0) {
    printf("power_law_flow %.17g\n", result);
}
float single;
if (rm_energybasic_power_law_flow_f32(0.05, 0.65, 10, &single, NULL) == 0) {
    printf("power_law_flow_f32 %.9g\n", (double)single);
}
```

```text
power_law_flow 0.2233417960754816
power_law_flow_f32 0.223341778
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `rm_energybasic_leakage_area`, from the header:

```c
int32_t rm_energybasic_leakage_area(double c, double n, double dp_ref, double rho, double cd, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | m^3/s at 1 Pa | flow coefficient | at least 0 |
| `n` | `double` | none | exponent | greater than 0 and at most 1 |
| `dp_ref` | `double` | Pa | reference pressure difference | greater than 0, for example 4 Pa |
| `rho` | `double` | kg/m^3 | air density | greater than 0 |
| `cd` | `double` | none | discharge coefficient | greater than 0; use 1 for an effective leakage area |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3. Single precision: `rm_energybasic_leakage_area_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_leakage_area(0.05, 0.65, 4, 1.2, 1, &result, NULL) == 0) {
    printf("leakage_area %.17g\n", result);
}
float single;
if (rm_energybasic_leakage_area_f32(0.05, 0.65, 4, 1.2, 1, &single, NULL) == 0) {
    printf("leakage_area_f32 %.9g\n", (double)single);
}
```

```text
leakage_area 0.047682018096611614
leakage_area_f32 0.0476820208
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `rm_energybasic_superpose_flows`, from the header:

```c
int32_t rm_energybasic_superpose_flows(double q_stack, double q_wind, double n, double b, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_stack` | `double` | flow | flow from the stack effect | at least 0 |
| `q_wind` | `double` | flow | flow from the wind | at least 0, same unit |
| `n` | `double` | none | flow exponent | greater than 0 and at most 1 |
| `b` | `double` | none | interaction factor | finite, your own choice |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The combined flow, in the unit of the inputs. With no wind it equals `q_stack`. Single precision: `rm_energybasic_superpose_flows_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_superpose_flows(0.03, 0.04, 0.65, 0.5, &result, NULL) == 0) {
    printf("superpose_flows %.17g\n", result);
}
float single;
if (rm_energybasic_superpose_flows_f32(0.03, 0.04, 0.65, 0.5, &single, NULL) == 0) {
    printf("superpose_flows_f32 %.9g\n", (double)single);
}
```

```text
superpose_flows 0.063642901516787531
superpose_flows_f32 0.0636429042
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `rm_energybasic_sherman_grimsrud_flow`, from the header:

```c
int32_t rm_energybasic_sherman_grimsrud_flow(double ela, double dt, double wind, double c_stack, double c_wind, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ela` | `double` | m^2 | effective leakage area | at least 0 |
| `dt` | `double` | your unit | indoor minus outdoor temperature | can be negative |
| `wind` | `double` | m/s | wind speed | at least 0 |
| `c_stack` | `double` | your coefficient | your coefficients for the stack and the wind effect | at least 0 |
| `c_wind` | `double` | your coefficient | your coefficients for the stack and the wind effect | at least 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). An air flow, in the flow unit of your coefficients. Single precision: `rm_energybasic_sherman_grimsrud_flow_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_sherman_grimsrud_flow(0.05, 20, 4, 0.000145, 0.000319, &result, NULL) == 0) {
    printf("sherman_grimsrud_flow %.17g\n", result);
}
float single;
if (rm_energybasic_sherman_grimsrud_flow_f32(0.05, 20, 4, 0.000145, 0.000319, &single, NULL) == 0) {
    printf("sherman_grimsrud_flow_f32 %.9g\n", (double)single);
}
```

```text
sherman_grimsrud_flow 0.0044732538492690084
sherman_grimsrud_flow_f32 0.00447325408
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `rm_energybasic_enhanced_flow`, from the header:

```c
int32_t rm_energybasic_enhanced_flow(double c, double n, double dt, double wind, double c_stack, double c_wind, double shelter, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | your unit | flow coefficient | at least 0 |
| `n` | `double` | none | exponent | greater than 0 and at most 1 |
| `dt` | `double` | your unit | indoor minus outdoor temperature | can be negative |
| `wind` | `double` | m/s | wind speed | at least 0 |
| `c_stack` | `double` | your coefficient | your coefficients | at least 0 |
| `c_wind` | `double` | your coefficient | your coefficients | at least 0 |
| `shelter` | `double` | none | how much nearby objects slow the wind | at least 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). An air flow, in the flow unit of `c`. Single precision: `rm_energybasic_enhanced_flow_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_enhanced_flow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6, &result, NULL) == 0) {
    printf("enhanced_flow %.17g\n", result);
}
float single;
if (rm_energybasic_enhanced_flow_f32(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6, &single, NULL) == 0) {
    printf("enhanced_flow_f32 %.9g\n", (double)single);
}
```

```text
enhanced_flow 0.046927669963889612
enhanced_flow_f32 0.0469276719
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `rm_energybasic_air_changes_per_hour`, from the header:

```c
int32_t rm_energybasic_air_changes_per_hour(double flow, double volume, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | `double` | m^3/s | air flow per second | at least 0, for example in m^3/s |
| `volume` | `double` | m^3 | volume of the building | greater than 0, same volume unit, for example in m^3 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Air changes per hour. Single precision: `rm_energybasic_air_changes_per_hour_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_air_changes_per_hour(0.05, 300, &result, NULL) == 0) {
    printf("air_changes_per_hour %.17g\n", result);
}
float single;
if (rm_energybasic_air_changes_per_hour_f32(0.05, 300, &single, NULL) == 0) {
    printf("air_changes_per_hour_f32 %.9g\n", (double)single);
}
```

```text
air_changes_per_hour 0.59999999999999998
air_changes_per_hour_f32 0.600000024
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `rm_energybasic_power_law_fit`, from the header:

```c
int32_t rm_energybasic_power_law_fit(const double *dp, size_t dp_len, const double *q, size_t q_len, rm_energybasic_fit_result *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | `const double *` | Pa | measured pressure differences | at least 2, all finite and greater than 0, not all equal |
| `dp_len` | `size_t` | count | number of items in `dp` | the length of the array |
| `q` | `const double *` | your unit | measured flows in the same order | same length, all finite and greater than 0 |
| `q_len` | `size_t` | count | number of items in `q` | the length of the array |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`rm_energybasic_fit_result`). The struct `rm_energybasic_fit_result` has `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit). Single precision: `rm_energybasic_power_law_fit_f32` takes `float` for each real value and writes a `float`. The struct is `rm_energybasic_fit_result_f32`.
- **Errors:** Status `invalid_input` (1): There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double dp[] = {10, 20, 30, 50};
const double q[] = {0.4, 0.62, 0.8, 1.1};
rm_energybasic_fit_result fit;
if (rm_energybasic_power_law_fit(dp, 4, q, 4, &fit, NULL) == 0) {
    printf("power_law_fit %.17g %.17g %.17g\n", fit.c, fit.n, fit.r_squared);
}
```

```text
power_law_fit 0.09415418501195208 0.62872002987616427 0.99998771599245961
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `rm_energybasic_rc1_time_constant`, from the header:

```c
int32_t rm_energybasic_rc1_time_constant(double r, double c, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | thermal resistance | greater than 0, for example in K/W |
| `c` | `double` | J/K | heat capacity | greater than 0, for example in J/K |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). A time, in seconds when you use the units above. Single precision: `rm_energybasic_rc1_time_constant_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_rc1_time_constant(0.01, 2e6, &result, NULL) == 0) {
    printf("rc1_time_constant %.17g\n", result);
}
float single;
if (rm_energybasic_rc1_time_constant_f32(0.01, 2e6, &single, NULL) == 0) {
    printf("rc1_time_constant_f32 %.9g\n", (double)single);
}
```

```text
rc1_time_constant 20000
rc1_time_constant_f32 20000
```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `rm_energybasic_rc1_steady`, from the header:

```c
int32_t rm_energybasic_rc1_steady(double r, double t_out, double q, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | thermal resistance | greater than 0, for example in K/W |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `q` | `double` | W | heat input | finite, for example in W; negative means cooling |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). A temperature, in the unit of `t_out`. Single precision: `rm_energybasic_rc1_steady_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_rc1_steady(0.01, 5, 1500, &result, NULL) == 0) {
    printf("rc1_steady %.17g\n", result);
}
float single;
if (rm_energybasic_rc1_steady_f32(0.01, 5, 1500, &single, NULL) == 0) {
    printf("rc1_steady_f32 %.9g\n", (double)single);
}
```

```text
rc1_steady 20
rc1_steady_f32 20
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `rm_energybasic_rc1_step`, from the header:

```c
int32_t rm_energybasic_rc1_step(double r, double c, double dt, double t0, double t_out, double q, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | thermal resistance | greater than 0, for example in K/W |
| `c` | `double` | J/K | heat capacity | greater than 0, for example in J/K |
| `dt` | `double` | s | length of the step | at least 0, for example in s |
| `t0` | `double` | temperature, one scale for all | start temperature | finite |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `q` | `double` | W | heat input | for example in W |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). The temperature at the end of the step, in the unit of `t0`. Single precision: `rm_energybasic_rc1_step_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_rc1_step(0.01, 2e6, 3600, 20, 5, 1500, &result, NULL) == 0) {
    printf("rc1_step %.17g\n", result);
}
float single;
if (rm_energybasic_rc1_step_f32(0.01, 2e6, 3600, 20, 5, 1500, &single, NULL) == 0) {
    printf("rc1_step_f32 %.9g\n", (double)single);
}
```

```text
rc1_step 20
rc1_step_f32 20
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `rm_energybasic_rc1_heat_for_setpoint`, from the header:

```c
int32_t rm_energybasic_rc1_heat_for_setpoint(double r, double c, double dt, double t0, double t_out, double t_set, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | thermal resistance | greater than 0, for example in K/W |
| `c` | `double` | J/K | heat capacity | greater than 0, for example in J/K |
| `dt` | `double` | s | length of the step | greater than 0, for example in s |
| `t0` | `double` | temperature, one scale for all | start temperature | finite |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `t_set` | `double` | temperature, one scale for all | wanted temperature at the end | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). A constant heat input, for example in W. A negative value means cooling. Single precision: `rm_energybasic_rc1_heat_for_setpoint_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_rc1_heat_for_setpoint(0.01, 2e6, 3600, 20, 5, 21, &result, NULL) == 0) {
    printf("rc1_heat_for_setpoint %.17g\n", result);
}
float single;
if (rm_energybasic_rc1_heat_for_setpoint_f32(0.01, 2e6, 3600, 20, 5, 21, &single, NULL) == 0) {
    printf("rc1_heat_for_setpoint_f32 %.9g\n", (double)single);
}
```

```text
rc1_heat_for_setpoint 2107.0547461799069
rc1_heat_for_setpoint_f32 2107.05469
```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `rm_energybasic_two_node_steady`, from the header:

```c
int32_t rm_energybasic_two_node_steady(const rm_energybasic_two_node *net, double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K | pointer to the two-node network | not NULL; capacities greater than 0, conductances at least 0 |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `q_air` | `double` | W | heat input to the air | for example in W |
| `q_mass` | `double` | W | heat input to the mass | for example in W |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double[2]`). Two temperatures `[air, mass]` in `out[2]`, in the unit of `t_out`. Single precision: `rm_energybasic_two_node_steady_f32` takes `float` for each real value and writes a `float`. The struct is `rm_energybasic_two_node_f32`.
- **Errors:** Status `invalid_input` (1): An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20};
double temps[2];
if (rm_energybasic_two_node_steady(&net, 5, 1000, 200, temps, NULL) == 0) {
    printf("two_node_steady %.17g %.17g\n", temps[0], temps[1]);
}
```

```text
two_node_steady 15 15
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `rm_energybasic_two_node_time_constants`, from the header:

```c
int32_t rm_energybasic_two_node_time_constants(const rm_energybasic_two_node *net, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K | pointer to the two-node network | not NULL; capacities greater than 0, conductances at least 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double[2]`). Two times `[long, short]` in `out[2]`, in seconds when you use J/K and W/K. Single precision: `rm_energybasic_two_node_time_constants_f32` takes `float` for each real value and writes a `float`. The struct is `rm_energybasic_two_node_f32`.
- **Errors:** Status `invalid_input` (1): A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20};
double times[2];
if (rm_energybasic_two_node_time_constants(&net, times, NULL) == 0) {
    printf("two_node_time_constants %.17g %.17g\n", times[0], times[1]);
}
```

```text
two_node_time_constants 200325.19896005341 1610.2849109143565
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `rm_energybasic_two_node_step`, from the header:

```c
int32_t rm_energybasic_two_node_step(const rm_energybasic_two_node *net, double dt, const double state[2], double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K | pointer to the two-node network | not NULL; capacities greater than 0, conductances at least 0 |
| `dt` | `double` | s | length of the step | at least 0, for example in s |
| `state` | `const double` | temperature, one scale for all | start temperatures `[air, mass]` | 2 values; finite |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `q_air` | `double` | W | heat inputs | for example in W |
| `q_mass` | `double` | W | heat inputs | for example in W |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double[2]`). Two temperatures `[air, mass]` in `out[2]` at the end of the step. Single precision: `rm_energybasic_two_node_step_f32` takes `float` for each real value and writes a `float`. The struct is `rm_energybasic_two_node_f32`.
- **Errors:** Status `invalid_input` (1): An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20};
const double state[] = {20, 19};
double temps[2];
if (rm_energybasic_two_node_step(&net, 3600, state, 5, 1000, 200, temps, NULL) == 0) {
    printf("two_node_step %.17g %.17g\n", temps[0], temps[1]);
}
```

```text
two_node_step 18.525565036340161 18.986967529512924
```

- **Method:** It uses the exact solution of the two linked equations over the step.

### `rc_network_steady`

- **In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.
- **Call:** `rm_energybasic_rc_network_steady`, from the header:

```c
int32_t rm_energybasic_rc_network_steady(size_t n, const double *capacitance, const double *g_out, const double *g, double t_out, const double *heat, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | number of nodes | 1 to 8 |
| `capacitance` | `const double *` | J/K | heat store of each node | `n` values; at least 0 (above 0 for a step) |
| `g_out` | `const double *` | W/K | conductance from each node to the outside | `n` values; at least 0 |
| `g` | `const double *` | W/K | conductances between nodes, `n` by `n` in row order | `n * n` values; symmetric; zero diagonal; at least 0 |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `heat` | `const double *` | W | heat flow into each node | `n` values; finite |
| `out` | `double *` | deg C | steady temperature of each node | `n` values |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`n` values): the steady temperature of each node. Single precision: `rm_energybasic_rc_network_steady_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): `n` is 0 or above 8, an input is not finite, or a capacitance or conductance is negative. It also fails when no steady state exists, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double heat[] = {100, 0};
double cap[] = {1e6, 2e6};
double g_out[] = {10, 5};
double g[] = {0, 20, 20, 0};
double out[2];
if (rm_energybasic_rc_network_steady(2, cap, g_out, g, 0, heat, out, NULL) == 0) {
    printf("rc_network_steady %.17g %.17g\n", out[0], out[1]);
}
```

```text
rc_network_steady 7.1428571428571415 5.7142857142857126
```

### `rc_network_time_constants`

- **In plain words:** Gives the time constants of the network: how fast each mode of the network settles.
- **Call:** `rm_energybasic_rc_network_time_constants`, from the header:

```c
int32_t rm_energybasic_rc_network_time_constants(size_t n, const double *capacitance, const double *g_out, const double *g, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | number of nodes | 1 to 8 |
| `capacitance` | `const double *` | J/K | heat store of each node | `n` values; at least 0 (above 0 for a step) |
| `g_out` | `const double *` | W/K | conductance from each node to the outside | `n` values; at least 0 |
| `g` | `const double *` | W/K | conductances between nodes, `n` by `n` in row order | `n * n` values; symmetric; zero diagonal; at least 0 |
| `out` | `double *` | s | time constants | `n` values |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`n` values): the time constants in s, from the largest to the smallest. Single precision: `rm_energybasic_rc_network_time_constants_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): `n` is 0 or above 8, an input is not finite, or a capacitance or conductance is negative. It also fails when no steady state exists, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double cap[] = {1e6, 2e6};
double g_out[] = {10, 5};
double g[] = {0, 20, 20, 0};
double out[2];
if (rm_energybasic_rc_network_time_constants(2, cap, g_out, g, out, NULL) == 0) {
    printf("rc_network_time_constants %.17g %.17g\n", out[0], out[1]);
}
```

```text
rc_network_time_constants 216458.10496892911 26399.037888213781
```

### `rc_network_step_exact`

- **In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.
- **Call:** `rm_energybasic_rc_network_step_exact`, from the header:

```c
int32_t rm_energybasic_rc_network_step_exact(size_t n, const double *capacitance, const double *g_out, const double *g, double dt, const double *state, double t_out, const double *heat, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | number of nodes | 1 to 8 |
| `capacitance` | `const double *` | J/K | heat store of each node | `n` values; at least 0 (above 0 for a step) |
| `g_out` | `const double *` | W/K | conductance from each node to the outside | `n` values; at least 0 |
| `g` | `const double *` | W/K | conductances between nodes, `n` by `n` in row order | `n * n` values; symmetric; zero diagonal; at least 0 |
| `dt` | `double` | s | length of the step | at least 0 |
| `state` | `const double *` | temperature, one scale for all | start temperature of each node | `n` values; finite |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `heat` | `const double *` | W | heat flow into each node | `n` values; finite |
| `out` | `double *` | deg C | node temperatures after `dt` | `n` values |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`n` values): the temperature of each node after `dt`. Single precision: `rm_energybasic_rc_network_step_exact_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): `n` is 0 or above 8, an input is not finite, or a capacitance or conductance is negative, or `dt` is negative (steps). It also fails when no steady state exists, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double heat[] = {100, 0};
const double state[] = {20, 15};
double cap[] = {1e6, 2e6};
double g_out[] = {10, 5};
double g[] = {0, 20, 20, 0};
double out[2];
if (rm_energybasic_rc_network_step_exact(2, cap, g_out, g, 3600, state, 0, heat, out, NULL) == 0) {
    printf("rc_network_step_exact %.17g %.17g\n", out[0], out[1]);
}
```

```text
rc_network_step_exact 19.318765976368564 15.031699761950797
```

### `rc_network_step_cn`

- **In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.
- **Call:** `rm_energybasic_rc_network_step_cn`, from the header:

```c
int32_t rm_energybasic_rc_network_step_cn(size_t n, const double *capacitance, const double *g_out, const double *g, double dt, const double *state, double t_out, const double *heat, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | number of nodes | 1 to 8 |
| `capacitance` | `const double *` | J/K | heat store of each node | `n` values; at least 0 (above 0 for a step) |
| `g_out` | `const double *` | W/K | conductance from each node to the outside | `n` values; at least 0 |
| `g` | `const double *` | W/K | conductances between nodes, `n` by `n` in row order | `n * n` values; symmetric; zero diagonal; at least 0 |
| `dt` | `double` | s | length of the step | at least 0 |
| `state` | `const double *` | temperature, one scale for all | start temperature of each node | `n` values; finite |
| `t_out` | `double` | temperature, one scale for all | outside temperature | finite |
| `heat` | `const double *` | W | heat flow into each node | `n` values; finite |
| `out` | `double *` | deg C | node temperatures after `dt` | `n` values |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`n` values): the temperature of each node after `dt`. Single precision: `rm_energybasic_rc_network_step_cn_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): `n` is 0 or above 8, an input is not finite, or a capacitance or conductance is negative, or `dt` is negative (steps). It also fails when no steady state exists, or a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double heat[] = {100, 0};
const double state[] = {20, 15};
double cap[] = {1e6, 2e6};
double g_out[] = {10, 5};
double g[] = {0, 20, 20, 0};
double out[2];
if (rm_energybasic_rc_network_step_cn(2, cap, g_out, g, 3600, state, 0, heat, out, NULL) == 0) {
    printf("rc_network_step_cn %.17g %.17g\n", out[0], out[1]);
}
```

```text
rc_network_step_cn 19.317981146948146 15.032003580092974
```

### `iso13790_5r1c_step_exact`

- **In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.
- **Call:** `rm_energybasic_iso13790_5r1c_step_exact`, from the header:

```c
int32_t rm_energybasic_iso13790_5r1c_step_exact(const rm_energybasic_five_r_one_c *building, double dt, double mass, const rm_energybasic_five_r_one_c_input *input, rm_energybasic_five_r_one_c_state *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `building` | `const rm_energybasic_five_r_one_c *` | W/K and J/K | fields `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and `c_m` (J/K) | not NULL; each above 0 |
| `dt` | `double` | s | length of the step | at least 0 |
| `mass` | `double` | temperature, one scale for all | mass temperature at the start | finite |
| `input` | `const rm_energybasic_five_r_one_c_input *` | temperature and W | fields `t_sup`, `t_ext` (temperature), `phi_air`, `phi_surface`, `phi_mass` (W) | not NULL; finite |
| `out` | `rm_energybasic_five_r_one_c_state *` | temperature | the four end temperatures | not NULL |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out`: a struct of four temperatures `mass_end`, `mass_mean`, `surface` and `air`. Single precision: `rm_energybasic_iso13790_5r1c_step_exact_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): An input is not finite, `dt` is negative, or a conductance or the capacity is not above 0. It also fails when a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_five_r_one_c building = {20, 100, 30, 400, 50, 3e7};
rm_energybasic_five_r_one_c_input input = {-5, -5, 200, 300, 250};
rm_energybasic_five_r_one_c_state state;
if (rm_energybasic_iso13790_5r1c_step_exact(&building, 3600, 20, &input, &state, NULL) == 0) {
    printf("iso13790_5r1c_step_exact %.17g %.17g\n", state.air, state.mass_end);
}
```

```text
iso13790_5r1c_step_exact 16.121451844048124 19.805847370781851
```

### `iso13790_5r1c_step_cn`

- **In plain words:** The same step with the Crank-Nicolson method.
- **Call:** `rm_energybasic_iso13790_5r1c_step_cn`, from the header:

```c
int32_t rm_energybasic_iso13790_5r1c_step_cn(const rm_energybasic_five_r_one_c *building, double dt, double mass, const rm_energybasic_five_r_one_c_input *input, rm_energybasic_five_r_one_c_state *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `building` | `const rm_energybasic_five_r_one_c *` | W/K and J/K | fields `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and `c_m` (J/K) | not NULL; each above 0 |
| `dt` | `double` | s | length of the step | at least 0 |
| `mass` | `double` | temperature, one scale for all | mass temperature at the start | finite |
| `input` | `const rm_energybasic_five_r_one_c_input *` | temperature and W | fields `t_sup`, `t_ext` (temperature), `phi_air`, `phi_surface`, `phi_mass` (W) | not NULL; finite |
| `out` | `rm_energybasic_five_r_one_c_state *` | temperature | the four end temperatures | not NULL |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out`: a struct of four temperatures `mass_end`, `mass_mean`, `surface` and `air`. Single precision: `rm_energybasic_iso13790_5r1c_step_cn_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): An input is not finite, `dt` is negative, or a conductance or the capacity is not above 0. It also fails when a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_five_r_one_c building = {20, 100, 30, 400, 50, 3e7};
rm_energybasic_five_r_one_c_input input = {-5, -5, 200, 300, 250};
rm_energybasic_five_r_one_c_state state;
if (rm_energybasic_iso13790_5r1c_step_cn(&building, 3600, 20, &input, &state, NULL) == 0) {
    printf("iso13790_5r1c_step_cn %.17g %.17g\n", state.air, state.mass_end);
}
```

```text
iso13790_5r1c_step_cn 16.121584111386543 19.805845418515936
```

### `iso13790_5r1c_demand_cn`

- **In plain words:** Gives the heat power that keeps the air at a set temperature over one step.
- **Call:** `rm_energybasic_iso13790_5r1c_demand_cn`, from the header:

```c
int32_t rm_energybasic_iso13790_5r1c_demand_cn(const rm_energybasic_five_r_one_c *building, double dt, double mass, const rm_energybasic_five_r_one_c_input *input, double set_air, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `building` | `const rm_energybasic_five_r_one_c *` | W/K and J/K | fields `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and `c_m` (J/K) | not NULL; each above 0 |
| `dt` | `double` | s | length of the step | at least 0 |
| `mass` | `double` | temperature, one scale for all | mass temperature at the start | finite |
| `input` | `const rm_energybasic_five_r_one_c_input *` | temperature and W | fields `t_sup`, `t_ext` (temperature), `phi_air`, `phi_surface`, `phi_mass` (W) | not NULL; finite |
| `set_air` | `double` | temperature, one scale for all | wanted air temperature | finite |
| `out` | `double *` | W | heat power | not NULL |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out`: the power in W. A positive value is heating. A negative value is cooling. Single precision: `rm_energybasic_iso13790_5r1c_demand_cn_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): An input is not finite, `dt` is negative, or a conductance or the capacity is not above 0. It also fails when a result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_five_r_one_c building = {20, 100, 30, 400, 50, 3e7};
rm_energybasic_five_r_one_c_input input = {-5, -5, 200, 300, 250};
double power;
if (rm_energybasic_iso13790_5r1c_demand_cn(&building, 3600, 20, &input, 21, &power, NULL) == 0) {
    printf("iso13790_5r1c_demand_cn %.17g\n", power);
}
```

```text
iso13790_5r1c_demand_cn 491.71176899627835
```

### `iso13790_gain_split`

- **In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.
- **Call:** `rm_energybasic_iso13790_gain_split`, from the header:

```c
int32_t rm_energybasic_iso13790_gain_split(double phi_int, double phi_sol, double air_fraction, double a_m, double a_t, double h_w, double h_surface, double out[3], rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi_int`, `phi_sol` | `double` | W | internal and solar heat gains | finite |
| `air_fraction` | `double` | none | part of the internal gain that goes to the air | 0 to 1 |
| `a_m`, `a_t` | `double` | m2 | effective mass area and total surface area | above 0; `a_m` at most `a_t` |
| `h_w` | `double` | W/K | window conductance | at least 0 |
| `h_surface` | `double` | W/(m2 K) | surface coefficient | above 0 |
| `out` | `double[3]` | W | air, surface and mass shares | not NULL |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double[3]`): three numbers in W for the air, the surface and the mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node. You give all seven numbers. The library has no default for them. Single precision: `rm_energybasic_iso13790_gain_split_f32` takes `float` for each real value and writes a `float`. The structs have the suffix `_f32` too.
- **Errors:** Status `invalid_input` (1): An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not above 0, `a_m` is above `a_t`, `h_w` is negative or `h_surface` is not above 0. The call names the first bad input. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double split[3];
if (rm_energybasic_iso13790_gain_split(1000, 0, 0.25, 100, 500, 0, 8, split, NULL) == 0) {
    printf("iso13790_gain_split %.17g %.17g %.17g\n", split[0], split[1], split[2]);
}
```

```text
iso13790_gain_split 250 600 150
```

### `hdd_single_triangle`

- **In plain words:** Tells you how many heating degree days one day gives. It draws the day as one triangle between the lowest and the highest temperature.
- **Call:** `rm_energybasic_hdd_single_triangle`, from the header:

```c
int32_t rm_energybasic_hdd_single_triangle(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `base` | `double` | temperature, one scale for all | base | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Single-triangle heating degree days. Single precision: `rm_energybasic_hdd_single_triangle_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_single_triangle(5, 20, 15.5, &result, NULL) == 0) {
    printf("hdd_single_triangle %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_single_triangle_f32(5, 20, 15.5, &single, NULL) == 0) {
    printf("hdd_single_triangle_f32 %.9g\n", (double)single);
}
```

```text
hdd_single_triangle 3.6749999999999998
hdd_single_triangle_f32 3.67499995
```

- **Method:** It finds the area between the base and a triangle that rises from the lowest to the highest temperature.

### `cdd_single_triangle`

- **In plain words:** Tells you how many cooling degree days one day gives. It draws the day as one triangle between the lowest and the highest temperature.
- **Call:** `rm_energybasic_cdd_single_triangle`, from the header:

```c
int32_t rm_energybasic_cdd_single_triangle(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `base` | `double` | temperature, one scale for all | base | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Single-triangle cooling degree days. Single precision: `rm_energybasic_cdd_single_triangle_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_single_triangle(10, 30, 18, &result, NULL) == 0) {
    printf("cdd_single_triangle %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_single_triangle_f32(10, 30, 18, &single, NULL) == 0) {
    printf("cdd_single_triangle_f32 %.9g\n", (double)single);
}
```

```text
cdd_single_triangle 3.6000000000000001
cdd_single_triangle_f32 3.5999999
```

- **Method:** It finds the area between a triangle that rises from the lowest to the highest temperature and the base.

### `hdd_double_triangle`

- **In plain words:** Tells you how many heating degree days one day gives. It also uses the lowest temperature of the next day.
- **Call:** `rm_energybasic_hdd_double_triangle`, from the header:

```c
int32_t rm_energybasic_hdd_double_triangle(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Double-triangle heating degree days. Single precision: `rm_energybasic_hdd_double_triangle_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_double_triangle(5, 20, 8, 15.5, &result, NULL) == 0) {
    printf("hdd_double_triangle %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_double_triangle_f32(5, 20, 8, 15.5, &single, NULL) == 0) {
    printf("hdd_double_triangle_f32 %.9g\n", (double)single);
}
```

```text
hdd_double_triangle 3.0093749999999999
hdd_double_triangle_f32 3.0093751
```

- **Method:** It takes the mean of two single-triangle results: one from the lowest to the highest temperature, one from the highest to the next minimum.

### `cdd_double_triangle`

- **In plain words:** Tells you how many cooling degree days one day gives. It also uses the lowest temperature of the next day.
- **Call:** `rm_energybasic_cdd_double_triangle`, from the header:

```c
int32_t rm_energybasic_cdd_double_triangle(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Double-triangle cooling degree days. Single precision: `rm_energybasic_cdd_double_triangle_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_double_triangle(10, 30, 12, 18, &result, NULL) == 0) {
    printf("cdd_double_triangle %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_double_triangle_f32(10, 30, 12, 18, &single, NULL) == 0) {
    printf("cdd_double_triangle_f32 %.9g\n", (double)single);
}
```

```text
cdd_double_triangle 3.7999999999999998
cdd_double_triangle_f32 3.79999995
```

- **Method:** It takes the mean of two single-triangle results: one from the lowest to the highest temperature, one from the highest to the next minimum.

### `degree_day_regression`

- **In plain words:** Fits a line through the energy use and the degree days of many periods. The line tells you the base load and the energy for each degree day.
- **Call:** `rm_energybasic_degree_day_regression`, from the header:

```c
int32_t rm_energybasic_degree_day_regression(const double *t_mean, size_t t_mean_len, const double *energy, size_t energy_len, double base, int32_t kind, double *intercept, double *slope, double *r_squared, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `const double *` | temperature, one scale for all | mean temperature | finite |
| `t_mean_len` | `size_t` | count | number of items in `t_mean` | the length of the array |
| `energy` | `const double *` | Wh | energy of each period (or one energy) | finite |
| `energy_len` | `size_t` | count | number of items in `energy` | the length of the array |
| `base` | `double` | temperature, one scale for all | base | finite |
| `kind` | `int32_t` | code | 0 heating, 1 cooling | `RM_ENERGYBASIC_KIND_HEATING` or `RM_ENERGYBASIC_KIND_COOLING` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `intercept` (`double`), `slope` (`double`), `r_squared` (`double`). Three values: `intercept` (energy at 0 degree days), `slope` (energy for each degree day) and `r_squared` (0 to 1). Single precision: `rm_energybasic_degree_day_regression_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double t_mean[] = {2, 5, 8, 11, 14};
const double energy[] = {900, 700, 520, 330, 150};
double intercept, slope, r_squared;
if (rm_energybasic_degree_day_regression(t_mean, 5, energy, 5, 15.5, RM_ENERGYBASIC_KIND_HEATING,
    &intercept, &slope, &r_squared, NULL) == 0) {
    printf("degree_day_regression %.17g %.17g %.17g\n", intercept, slope, r_squared);
}
```

```text
degree_day_regression 52.5 62.333333333333336 0.99968553459119491
```

- **Method:** It computes the degree days of each period for the base temperature, then a least-squares line through the points.

### `variable_base_fit`

- **In plain words:** Tries many base temperatures and keeps the one that fits the energy use best.
- **Call:** `rm_energybasic_variable_base_fit`, from the header:

```c
int32_t rm_energybasic_variable_base_fit(const double *t_mean, size_t t_mean_len, const double *energy, size_t energy_len, int32_t kind, double base_lo, double base_hi, size_t steps, double *base_out, double *intercept, double *slope, double *r_squared, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `const double *` | temperature, one scale for all | mean temperature | finite |
| `t_mean_len` | `size_t` | count | number of items in `t_mean` | the length of the array |
| `energy` | `const double *` | Wh | energy of each period (or one energy) | finite |
| `energy_len` | `size_t` | count | number of items in `energy` | the length of the array |
| `kind` | `int32_t` | code | 0 heating, 1 cooling | `RM_ENERGYBASIC_KIND_HEATING` or `RM_ENERGYBASIC_KIND_COOLING` |
| `base_lo` | `double` | your unit | lowest trial base temperature | finite |
| `base_hi` | `double` | your unit | highest trial base temperature | finite; above `base_lo` |
| `steps` | `size_t` | count | number of trial bases | at least 2 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `base_out` (`double`), `intercept` (`double`), `slope` (`double`), `r_squared` (`double`). Four values: `base_out` (best base), `intercept`, `slope` and `r_squared`. Single precision: `rm_energybasic_variable_base_fit_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double t_mean[] = {2, 5, 8, 11, 14};
const double energy[] = {900, 700, 520, 330, 150};
double base, intercept, slope, r_squared;
if (rm_energybasic_variable_base_fit(t_mean, 5, energy, 5, RM_ENERGYBASIC_KIND_HEATING, 10, 20, 10,
    &base, &intercept, &slope, &r_squared, NULL) == 0) {
    printf("variable_base_fit %.17g %.17g %.17g %.17g\n", base, intercept, slope, r_squared);
}
```

```text
variable_base_fit 13.8412699496361 149.99999721076347 62.999999544965831 0.99979988564894218
```

- **Method:** It runs the degree-day regression for each base on an even grid and keeps the base with the highest R squared.

### `ach_from_decay`

- **In plain words:** Tells you the air change rate of a room from two measures of a tracer gas, one after the other.
- **Call:** `rm_energybasic_ach_from_decay`, from the header:

```c
int32_t rm_energybasic_ach_from_decay(double c0, double c1, double c_out, double dt, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c0` | `double` | concentration | first concentration | finite; above `c_out` |
| `c1` | `double` | concentration | second concentration | finite; above `c_out` |
| `c_out` | `double` | concentration | outside concentration of the tracer | finite |
| `dt` | `double` | your unit | dt | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Decay rate per unit of dt. Single precision: `rm_energybasic_ach_from_decay_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_ach_from_decay(1000, 600, 400, 1, &result, NULL) == 0) {
    printf("ach_from_decay %.17g\n", result);
}
float single;
if (rm_energybasic_ach_from_decay_f32(1000, 600, 400, 1, &single, NULL) == 0) {
    printf("ach_from_decay_f32 %.9g\n", (double)single);
}
```

```text
ach_from_decay 1.0986122886681096
ach_from_decay_f32 1.09861231
```

- **Method:** It takes the natural logarithm of the ratio of the two excess concentrations and divides it by the time.

### `ach_from_decay_series`

- **In plain words:** Tells you the air change rate of a room from many measures of a tracer gas over time.
- **Call:** `rm_energybasic_ach_from_decay_series`, from the header:

```c
int32_t rm_energybasic_ach_from_decay_series(const double *times, size_t times_len, const double *conc, size_t conc_len, double c_out, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `times` | `const double *` | time | time of each measure | finite; rising |
| `times_len` | `size_t` | count | number of items in `times` | the length of the array |
| `conc` | `const double *` | concentration | tracer concentration at each time | finite; above `c_out` |
| `conc_len` | `size_t` | count | number of items in `conc` | the length of the array |
| `c_out` | `double` | concentration | outside concentration of the tracer | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Decay rate per unit of times. Single precision: `rm_energybasic_ach_from_decay_series_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double times[] = {0, 1, 2, 3};
const double conc[] = {1000, 700, 500, 350};
double value;
if (rm_energybasic_ach_from_decay_series(times, 4, conc, 4, 100, &value, NULL) == 0) {
    printf("ach_from_decay_series %.17g\n", value);
}
```

```text
ach_from_decay_series 0.42482666444943595
```

- **Method:** It fits a straight line through the logarithm of the excess concentration against the time. The rate is the negative slope.

### `ach_from_constant_injection`

- **In plain words:** Tells you the air change rate of a room when you add a tracer gas at a constant rate and wait for a steady concentration.
- **Call:** `rm_energybasic_ach_from_constant_injection`, from the header:

```c
int32_t rm_energybasic_ach_from_constant_injection(double rate, double conc, double c_out, double volume, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `double` | volume / time | tracer injection rate | greater than 0 |
| `conc` | `double` | concentration | tracer concentration at each time | finite; above `c_out` |
| `c_out` | `double` | concentration | outside concentration of the tracer | finite |
| `volume` | `double` | m^3 | volume | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Constant-injection air change rate. Single precision: `rm_energybasic_ach_from_constant_injection_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_ach_from_constant_injection(0.00001, 1000, 400, 300, &result, NULL) == 0) {
    printf("ach_from_constant_injection %.17g\n", result);
}
float single;
if (rm_energybasic_ach_from_constant_injection_f32(0.00001, 1000, 400, 300, &single, NULL) == 0) {
    printf("ach_from_constant_injection_f32 %.9g\n", (double)single);
}
```

```text
ach_from_constant_injection 5.555555555555556e-11
ach_from_constant_injection_f32 5.55555532e-11
```

- **Method:** It divides the injection rate by the volume and by the steady excess concentration.

### `hdd_monthly_hitchin`

- **In plain words:** Tells you the heating degree days of one month from its mean temperature. It uses the method of Hitchin.
- **Call:** `rm_energybasic_hdd_monthly_hitchin`, from the header:

```c
int32_t rm_energybasic_hdd_monthly_hitchin(double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | temperature, one scale for all | mean temperature | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `k` | `double` | none | your Hitchin factor | finite |
| `days` | `double` | see meaning | pairs `[t_min, t_max]`, one pair for each day | `t_max` not below `t_min`; finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Hitchin heating degree days. Single precision: `rm_energybasic_hdd_monthly_hitchin_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_hdd_monthly_hitchin(5, 18, 0.5, 31, &result, NULL) == 0) {
    printf("hdd_monthly_hitchin %.17g\n", result);
}
float single;
if (rm_energybasic_hdd_monthly_hitchin_f32(5, 18, 0.5, 31, &single, NULL) == 0) {
    printf("hdd_monthly_hitchin_f32 %.9g\n", (double)single);
}
```

```text
hdd_monthly_hitchin 403.60679827908496
hdd_monthly_hitchin_f32 403.606812
```

- **Method:** It applies the Hitchin formula with the mean temperature, the base, your factor k and the days.

### `cdd_monthly_hitchin`

- **In plain words:** Tells you the cooling degree days of one month from its mean temperature. It uses the method of Hitchin.
- **Call:** `rm_energybasic_cdd_monthly_hitchin`, from the header:

```c
int32_t rm_energybasic_cdd_monthly_hitchin(double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | temperature, one scale for all | mean temperature | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `k` | `double` | none | your Hitchin factor | finite |
| `days` | `double` | see meaning | pairs `[t_min, t_max]`, one pair for each day | `t_max` not below `t_min`; finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Hitchin cooling degree days. Single precision: `rm_energybasic_cdd_monthly_hitchin_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_monthly_hitchin(22, 18, 0.5, 31, &result, NULL) == 0) {
    printf("cdd_monthly_hitchin %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_monthly_hitchin_f32(22, 18, 0.5, 31, &single, NULL) == 0) {
    printf("cdd_monthly_hitchin_f32 %.9g\n", (double)single);
}
```

```text
cdd_monthly_hitchin 143.40818770095854
cdd_monthly_hitchin_f32 143.408188
```

- **Method:** It applies the Hitchin formula with the mean temperature, the base, your factor k and the days.

### `degree_days_hitchin_months`

- **In plain words:** Adds the Hitchin degree days of many months. You give a mean temperature and a number of days for each month.
- **Call:** `rm_energybasic_degree_days_hitchin_months`, from the header:

```c
int32_t rm_energybasic_degree_days_hitchin_months(const double *months, size_t n, double base, double k, int32_t kind, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `months` | `const double *` | temperature, one scale for all; days | pairs `[mean temperature, days]`, one pair for each month | finite |
| `n` | `size_t` | count | number of items (days, hours or pairs) | the length of the array |
| `base` | `double` | temperature, one scale for all | base | finite |
| `k` | `double` | none | your Hitchin factor | finite |
| `kind` | `int32_t` | code | 0 heating, 1 cooling | `RM_ENERGYBASIC_KIND_HEATING` or `RM_ENERGYBASIC_KIND_COOLING` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Sum over n adjacent [mean temperature, days] pairs. Single precision: `rm_energybasic_degree_days_hitchin_months_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double months[] = {5, 31, 8, 28, 12, 31};
double value;
if (rm_energybasic_degree_days_hitchin_months(months, 3, 18, 0.5, RM_ENERGYBASIC_KIND_HEATING,
    &value, NULL) == 0) {
    printf("degree_days_hitchin_months %.17g\n", value);
}
```

```text
degree_days_hitchin_months 881.25182120022373
```

- **Method:** It applies the Hitchin monthly function to each pair and adds the results.

### `cdd_single_sine_horizontal`

- **In plain words:** Tells you the cooling degree days of one day when the temperature has an upper limit. Heat above the limit counts as if it was at the limit.
- **Call:** `rm_energybasic_cdd_single_sine_horizontal`, from the header:

```c
int32_t rm_energybasic_cdd_single_sine_horizontal(double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `upper` | `double` | temperature, one scale for all | upper temperature limit | finite; above `base` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Cooling degree days, temperature capped at `upper`. Single precision: `rm_energybasic_cdd_single_sine_horizontal_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_single_sine_horizontal(10, 30, 18, 25, &result, NULL) == 0) {
    printf("cdd_single_sine_horizontal %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_single_sine_horizontal_f32(10, 30, 18, 25, &single, NULL) == 0) {
    printf("cdd_single_sine_horizontal_f32 %.9g\n", (double)single);
}
```

```text
cdd_single_sine_horizontal 3.1569978281903608
cdd_single_sine_horizontal_f32 3.15699816
```

- **Method:** It integrates the daily sine curve above the base, with the curve capped at the upper limit.

### `cdd_single_sine_vertical`

- **In plain words:** Tells you the cooling degree days of one day when the cooling system does not work above an upper limit. Heat above the limit counts for nothing.
- **Call:** `rm_energybasic_cdd_single_sine_vertical`, from the header:

```c
int32_t rm_energybasic_cdd_single_sine_vertical(double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `upper` | `double` | temperature, one scale for all | upper temperature limit | finite; above `base` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Cooling degree days, no contribution above `upper`. Single precision: `rm_energybasic_cdd_single_sine_vertical_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_single_sine_vertical(10, 30, 18, 25, &result, NULL) == 0) {
    printf("cdd_single_sine_vertical %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_single_sine_vertical_f32(10, 30, 18, 25, &single, NULL) == 0) {
    printf("cdd_single_sine_vertical_f32 %.9g\n", (double)single);
}
```

```text
cdd_single_sine_vertical 0.82366449485702775
cdd_single_sine_vertical_f32 0.823664665
```

- **Method:** It integrates the daily sine curve above the base and removes the part above the upper limit.

### `cdd_double_sine_horizontal`

- **In plain words:** Tells you the cooling degree days of one day, with a capped temperature, when you also know the lowest temperature of the next day.
- **Call:** `rm_energybasic_cdd_double_sine_horizontal`, from the header:

```c
int32_t rm_energybasic_cdd_double_sine_horizontal(double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `upper` | `double` | temperature, one scale for all | upper temperature limit | finite; above `base` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Mean of two horizontal cutoffs. Single precision: `rm_energybasic_cdd_double_sine_horizontal_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_double_sine_horizontal(10, 30, 12, 18, 25, &result, NULL) == 0) {
    printf("cdd_double_sine_horizontal %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_double_sine_horizontal_f32(10, 30, 12, 18, 25, &single, NULL) == 0) {
    printf("cdd_double_sine_horizontal_f32 %.9g\n", (double)single);
}
```

```text
cdd_double_sine_horizontal 3.2648876098151365
cdd_double_sine_horizontal_f32 3.26488781
```

- **Method:** It takes the mean of two horizontal-cutoff single sines.

### `cdd_double_sine_vertical`

- **In plain words:** Tells you the cooling degree days of one day, with no cooling above a limit, when you also know the lowest temperature of the next day.
- **Call:** `rm_energybasic_cdd_double_sine_vertical`, from the header:

```c
int32_t rm_energybasic_cdd_double_sine_vertical(double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | temperature, one scale for all | t min | finite |
| `t_max` | `double` | temperature, one scale for all | t max | finite |
| `t_min_next` | `double` | temperature, one scale for all | lowest temperature of the next day | finite |
| `base` | `double` | temperature, one scale for all | base | finite |
| `upper` | `double` | temperature, one scale for all | upper temperature limit | finite; above `base` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Mean of two vertical cutoffs. Single precision: `rm_energybasic_cdd_double_sine_vertical_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_cdd_double_sine_vertical(10, 30, 12, 18, 25, &result, NULL) == 0) {
    printf("cdd_double_sine_vertical %.17g\n", result);
}
float single;
if (rm_energybasic_cdd_double_sine_vertical_f32(10, 30, 12, 18, 25, &single, NULL) == 0) {
    printf("cdd_double_sine_vertical_f32 %.9g\n", (double)single);
}
```

```text
cdd_double_sine_vertical 0.86131705350597287
cdd_double_sine_vertical_f32 0.861317158
```

- **Method:** It takes the mean of two vertical-cutoff single sines.

### `wind_speed_power_law`

- **In plain words:** Tells you the wind speed at one height from the wind speed at another height. It uses a power law.
- **Call:** `rm_energybasic_wind_speed_power_law`, from the header:

```c
int32_t rm_energybasic_wind_speed_power_law(double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed_ref` | `double` | m/s | reference wind speed | at least 0 |
| `z_ref` | `double` | m | height of the reference speed | greater than 0 |
| `z` | `double` | m | height of the result | greater than 0 |
| `alpha` | `double` | none | wind profile exponent | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Power-law wind profile. Single precision: `rm_energybasic_wind_speed_power_law_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_wind_speed_power_law(5, 10, 30, 0.25, &result, NULL) == 0) {
    printf("wind_speed_power_law %.17g\n", result);
}
float single;
if (rm_energybasic_wind_speed_power_law_f32(5, 10, 30, 0.25, &single, NULL) == 0) {
    printf("wind_speed_power_law_f32 %.9g\n", (double)single);
}
```

```text
wind_speed_power_law 6.5803700647624623
wind_speed_power_law_f32 6.58036995
```

- **Method:** It multiplies the reference speed by the ratio of the heights raised to the exponent alpha.

### `wind_speed_log_law`

- **In plain words:** Tells you the wind speed at one height from the wind speed at another height. It uses a logarithmic profile.
- **Call:** `rm_energybasic_wind_speed_log_law`, from the header:

```c
int32_t rm_energybasic_wind_speed_log_law(double speed_ref, double z_ref, double z, double z0, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed_ref` | `double` | m/s | reference wind speed | at least 0 |
| `z_ref` | `double` | m | height of the reference speed | greater than 0 |
| `z` | `double` | m | height of the result | greater than 0 |
| `z0` | `double` | m | roughness length | greater than 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Logarithmic wind profile. Single precision: `rm_energybasic_wind_speed_log_law_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_wind_speed_log_law(5, 10, 30, 0.03, &result, NULL) == 0) {
    printf("wind_speed_log_law %.17g\n", result);
}
float single;
if (rm_energybasic_wind_speed_log_law_f32(5, 10, 30, 0.03, &single, NULL) == 0) {
    printf("wind_speed_log_law_f32 %.9g\n", (double)single);
}
```

```text
wind_speed_log_law 5.9455889539127362
wind_speed_log_law_f32 5.94558907
```

- **Method:** It multiplies the reference speed by the ratio of the logarithms of the heights over the roughness length z0.

### `wind_speed_site`

- **In plain words:** Tells you the wind speed at your site from the wind speed at a weather station. It allows for the different ground at the two places.
- **Call:** `rm_energybasic_wind_speed_site`, from the header:

```c
int32_t rm_energybasic_wind_speed_site(double speed_met, double z_met, double alpha_met, double delta_met, double z, double alpha, double delta, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed_met` | `double` | m/s | wind speed at the weather station | greater than 0 |
| `z_met` | `double` | m | height of the station mast | greater than 0 |
| `alpha_met` | `double` | none | exponent of the station ground | finite |
| `delta_met` | `double` | m | boundary layer height at the station | greater than 0 |
| `z` | `double` | m | height of the result | greater than 0 |
| `alpha` | `double` | none | wind profile exponent | finite |
| `delta` | `double` | m | boundary layer height at the site | greater than 0 |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Site wind profile. Single precision: `rm_energybasic_wind_speed_site_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_wind_speed_site(5, 10, 0.14, 270, 30, 0.25, 370, &result, NULL) == 0) {
    printf("wind_speed_site %.17g\n", result);
}
float single;
if (rm_energybasic_wind_speed_site_f32(5, 10, 0.14, 270, 30, 0.25, 370, &single, NULL) == 0) {
    printf("wind_speed_site_f32 %.9g\n", (double)single);
}
```

```text
wind_speed_site 4.2324400371392663
wind_speed_site_f32 4.23243952
```

- **Method:** It moves the speed up to the top of the boundary layer of the station, then down to the height at the site, with a power law each time.

### `wind_pressure_at_height`

- **In plain words:** Tells you the wind pressure at one height from the wind speed at a reference height.
- **Call:** `rm_energybasic_wind_pressure_at_height`, from the header:

```c
int32_t rm_energybasic_wind_pressure_at_height(double rho, double cp, double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `double` | kg/m^3 | rho | finite |
| `cp` | `double` | none | cp | finite |
| `speed_ref` | `double` | m/s | reference wind speed | at least 0 |
| `z_ref` | `double` | m | height of the reference speed | greater than 0 |
| `z` | `double` | m | height of the result | greater than 0 |
| `alpha` | `double` | none | wind profile exponent | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Wind pressure at height. Single precision: `rm_energybasic_wind_pressure_at_height_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
double result;
if (rm_energybasic_wind_pressure_at_height(1.2, 0.6, 5, 10, 30, 0.25, &result, NULL) == 0) {
    printf("wind_pressure_at_height %.17g\n", result);
}
float single;
if (rm_energybasic_wind_pressure_at_height_f32(1.2, 0.6, 5, 10, 30, 0.25, &single, NULL) == 0) {
    printf("wind_pressure_at_height_f32 %.9g\n", (double)single);
}
```

```text
wind_pressure_at_height 15.588457268119894
wind_pressure_at_height_f32 15.5884581
```

- **Method:** It finds the wind speed at the height with a power law, then the wind pressure from that speed.

### `neutral_level`

- **In plain words:** Tells you the height where the air pressure inside equals the air pressure outside. A building has many leaks at different heights.
- **Call:** `rm_energybasic_neutral_level`, from the header:

```c
int32_t rm_energybasic_neutral_level(const double *leaks, size_t leaks_len, double rho_out, double g, double t_in, double t_out, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leaks` | `const double *` | m, flow coefficient, none | triples `[z, c, n]`, one for each leak | finite; `c` at least 0; `n` in 0 to 1 |
| `leaks_len` | `size_t` | count | number of items in `leaks` | the length of the array |
| `rho_out` | `double` | kg/m^3 | rho out | finite |
| `g` | `double` | m/s^2 | gravity | greater than 0 |
| `t_in` | `double` | K | inside absolute temperature | greater than 0 |
| `t_out` | `double` | K | outside temperature | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Neutral level from leakage triples [z, c, n]. Single precision: `rm_energybasic_neutral_level_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double leaks[] = {0, 0.01, 0.65, 2.5, 0.01, 0.65, 5, 0.01, 0.65};
double level;
if (rm_energybasic_neutral_level(leaks, 3, 1.2, 9.81, 293.15, 273.15, &level, NULL) == 0) {
    printf("neutral_level %.17g\n", level);
}
```

```text
neutral_level 2.4999999999999978
```

- **Method:** It finds the height where the stack-driven inflow and outflow of all the leaks are equal.

### `stack_flows`

- **In plain words:** Tells you the air flow of each leak of a building that stack effect drives. It also gives the total flow into the building.
- **Call:** `rm_energybasic_stack_flows`, from the header:

```c
int32_t rm_energybasic_stack_flows(const double *leaks, size_t leaks_len, double rho_out, double g, double t_in, double t_out, double *out, size_t out_len, double *inflow, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leaks` | `const double *` | m, flow coefficient, none | triples `[z, c, n]`, one for each leak | finite; `c` at least 0; `n` in 0 to 1 |
| `leaks_len` | `size_t` | count | number of items in `leaks` | the length of the array |
| `rho_out` | `double` | kg/m^3 | rho out | finite |
| `g` | `double` | m/s^2 | gravity | greater than 0 |
| `t_in` | `double` | K | inside absolute temperature | greater than 0 |
| `t_out` | `double` | K | outside temperature | finite |
| `out_len` | `size_t` | count | number of slots in `out` | at least the number of results |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`), `inflow` (`double`). `out` has one flow for each leak. `inflow` has the total inflow. Single precision: `rm_energybasic_stack_flows_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double leaks[] = {0, 0.01, 0.65, 2.5, 0.01, 0.65, 5, 0.01, 0.65};
double flows[3], inflow;
if (rm_energybasic_stack_flows(leaks, 3, 1.2, 9.81, 293.15, 273.15, flows, 3, &inflow, NULL) == 0) {
    printf("stack_flows %.17g %.17g %.17g inflow %.17g\n", flows[0], flows[1], flows[2], inflow);
}
```

```text
stack_flows -0.015731666587036015 2.5900006580769534e-12 0.015731666587036033 inflow 0.015731666587036015
```

- **Method:** It finds the neutral level, then the power-law flow of each leak from its stack pressure.

### `rc1_simulate`

- **In plain words:** Tells you the temperature of a one-node model after each of many time steps.
- **Call:** `rm_energybasic_rc1_simulate`, from the header:

```c
int32_t rm_energybasic_rc1_simulate(double r, double c, double dt, double t0, const double *t_out, size_t t_out_len, const double *q, size_t q_len, double *out, size_t out_len, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | r | finite |
| `c` | `double` | J/K | c | finite |
| `dt` | `double` | s | dt | finite |
| `t0` | `double` | temperature, one scale for all | t0 | finite |
| `t_out` | `const double *` | temperature, one scale for all | outside temperature | finite |
| `t_out_len` | `size_t` | count | number of items in `t_out` | the length of the array |
| `q` | `const double *` | W | heat or flow input | finite |
| `q_len` | `size_t` | count | number of items in `q` | the length of the array |
| `out_len` | `size_t` | count | number of slots in `out` | at least the number of results |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Temperature series. `out` holds one value for each step or bin. Single precision: `rm_energybasic_rc1_simulate_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double t_out[] = {5, 5, 5, 5};
const double q[] = {1500, 1500, 0, 0};
double temps[4];
if (rm_energybasic_rc1_simulate(0.01, 2e6, 3600, 20, t_out, 4, q, 4, temps, 4, NULL) == 0) {
    printf("rc1_simulate %.17g %.17g %.17g %.17g\n", temps[0], temps[1], temps[2], temps[3]);
}
```

```text
rc1_simulate 20 20 17.529053171169082 15.465144891065467
```

- **Method:** It runs the exact constant-input step of the one-node model once for each step.

### `rc1_heat_for_setpoints`

- **In plain words:** Tells you the heat that a one-node model needs in each of many time steps to reach a wanted temperature at the end of each step.
- **Call:** `rm_energybasic_rc1_heat_for_setpoints`, from the header:

```c
int32_t rm_energybasic_rc1_heat_for_setpoints(double r, double c, double dt, double t0, const double *t_out, size_t t_out_len, const double *t_set, size_t t_set_len, double *out, size_t out_len, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | r | finite |
| `c` | `double` | J/K | c | finite |
| `dt` | `double` | s | dt | finite |
| `t0` | `double` | temperature, one scale for all | t0 | finite |
| `t_out` | `const double *` | temperature, one scale for all | outside temperature | finite |
| `t_out_len` | `size_t` | count | number of items in `t_out` | the length of the array |
| `t_set` | `const double *` | temperature, one scale for all | t set | finite |
| `t_set_len` | `size_t` | count | number of items in `t_set` | the length of the array |
| `out_len` | `size_t` | count | number of slots in `out` | at least the number of results |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Heat series for setpoints. `out` holds one value for each step or bin. Single precision: `rm_energybasic_rc1_heat_for_setpoints_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double t_out[] = {5, 5, 5, 5};
const double t_set[] = {21, 21, 18, 18};
double heat[4];
if (rm_energybasic_rc1_heat_for_setpoints(0.01, 2e6, 3600, 20, t_out, 4, t_set, 4, heat, 4,
    NULL) == 0) {
    printf("rc1_heat_for_setpoints %.17g %.17g %.17g %.17g\n", heat[0], heat[1], heat[2], heat[3]);
}
```

```text
rc1_heat_for_setpoints 2107.0547461799069 1600 -221.16423853972086 1300
```

- **Method:** It runs the heat-for-setpoint function once for each step and starts the next step at the wanted temperature.

### `two_node_simulate`

- **In plain words:** Tells you the two temperatures (air and mass) of a two-node model after each of many time steps.
- **Call:** `rm_energybasic_two_node_simulate`, from the header:

```c
int32_t rm_energybasic_two_node_simulate(const rm_energybasic_two_node *net, double dt, const double state[2], const double *t_out, size_t t_out_len, const double *q_air, size_t q_air_len, const double *q_mass, size_t q_mass_len, double out[2], size_t out_len, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K | pointer to the two-node network | not NULL; capacities greater than 0, conductances at least 0 |
| `dt` | `double` | s | dt | finite |
| `state` | `const double` | temperature, one scale for all | start temperatures `[air, mass]` | 2 values; finite |
| `t_out` | `const double *` | temperature, one scale for all | outside temperature | finite |
| `t_out_len` | `size_t` | count | number of items in `t_out` | the length of the array |
| `q_air` | `const double *` | W | heat input to the air | finite |
| `q_air_len` | `size_t` | count | number of items in `q_air` | the length of the array |
| `q_mass` | `const double *` | W | heat input to the mass | finite |
| `q_mass_len` | `size_t` | count | number of items in `q_mass` | the length of the array |
| `out_len` | `size_t` | count | number of slots in `out` | at least the number of results |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double[2]`). Temperature pairs [air, mass]. `out` holds one value for each step or bin (pairs `[air, mass]`). Single precision: `rm_energybasic_two_node_simulate_f32` takes `float` for each real value and writes a `float`. The struct is `rm_energybasic_two_node_f32`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20};
const double state[] = {20, 19};
const double t_out[] = {5, 5, 5};
const double q_air[] = {1000, 1000, 0};
const double q_mass[] = {200, 200, 0};
double temps[6];
if (rm_energybasic_two_node_simulate(&net, 3600, state, t_out, 3, q_air, 3, q_mass, 3, temps, 3,
    NULL) == 0) {
    printf("two_node_simulate %.17g %.17g | %.17g %.17g | %.17g %.17g\n",
           temps[0], temps[1], temps[2], temps[3], temps[4], temps[5]);
}
```

```text
two_node_simulate 18.525565036340161 18.986967529512924 | 18.314641870311256 18.922182513771446 | 16.711745441888656 18.731608763588802
```

- **Method:** It runs the exact constant-input step of the two-node model once for each step.

### `temperature_bins`

- **In plain words:** Counts how many hourly temperatures fall into each bin of equal width. You give the lowest bin edge and the width.
- **Call:** `rm_energybasic_temperature_bins`, from the header:

```c
int32_t rm_energybasic_temperature_bins(const double *temps, size_t temps_len, double lowest, double width, double *out, size_t out_len, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | `const double *` | temperature, one scale for all | hourly temperatures | at least one; finite |
| `temps_len` | `size_t` | count | number of items in `temps` | the length of the array |
| `lowest` | `double` | temperature, one scale for all | lowest edge of the first bin | finite |
| `width` | `double` | temperature | width of each bin | greater than 0 |
| `out_len` | `size_t` | count | number of slots in `out` | at least the number of results |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Accumulate counts into initialized nonnegative hours. `out` holds one value for each step or bin. Single precision: `rm_energybasic_temperature_bins_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double temps[] = {1, 3, 4.5, 6, 7};
double hours[4] = {0, 0, 0, 0};
if (rm_energybasic_temperature_bins(temps, 5, 0, 2, hours, 4, NULL) == 0) {
    printf("temperature_bins %.17g %.17g %.17g %.17g\n", hours[0], hours[1], hours[2], hours[3]);
}
```

```text
temperature_bins 1 1 1 2
```

- **Method:** It finds the bin of each temperature from its distance to the lowest edge and adds 1 hour to that bin.

### `degree_days_from_bins`

- **In plain words:** Tells you the degree days of a period from bins of temperature and the hours in each bin.
- **Call:** `rm_energybasic_degree_days_from_bins`, from the header:

```c
int32_t rm_energybasic_degree_days_from_bins(const double *bin_temps, size_t bin_temps_len, const double *hours, size_t hours_len, double base, int32_t kind, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bin_temps` | `const double *` | temperature, one scale for all | temperature of each bin | finite |
| `bin_temps_len` | `size_t` | count | number of items in `bin_temps` | the length of the array |
| `hours` | `const double *` | h | hours in each bin | at least 0; finite |
| `hours_len` | `size_t` | count | number of items in `hours` | the length of the array |
| `base` | `double` | temperature, one scale for all | base | finite |
| `kind` | `int32_t` | code | 0 heating, 1 cooling | `RM_ENERGYBASIC_KIND_HEATING` or `RM_ENERGYBASIC_KIND_COOLING` |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Degree days from temperature bins. Single precision: `rm_energybasic_degree_days_from_bins_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double bin_temps[] = {1, 3, 5, 7};
const double hours[] = {100, 200, 300, 400};
double value;
if (rm_energybasic_degree_days_from_bins(bin_temps, 4, hours, 4, 18, RM_ENERGYBASIC_KIND_HEATING,
    &value, NULL) == 0) {
    printf("degree_days_from_bins %.17g\n", value);
}
```

```text
degree_days_from_bins 541.66666666666663
```

- **Method:** It adds the deficit or excess of each bin temperature against the base times its hours, divided by 24.

### `bin_energy`

- **In plain words:** Tells you the heating energy of a building from bins of temperature and the hours in each bin.
- **Call:** `rm_energybasic_bin_energy`, from the header:

```c
int32_t rm_energybasic_bin_energy(const double *bin_temps, size_t bin_temps_len, const double *hours, size_t hours_len, double ua, double balance, double efficiency, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** each real input is a `double`. Pass `NULL` for `detail` when you do not need the error detail.

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bin_temps` | `const double *` | temperature, one scale for all | temperature of each bin | finite |
| `bin_temps_len` | `size_t` | count | number of items in `bin_temps` | the length of the array |
| `hours` | `const double *` | h | hours in each bin | at least 0; finite |
| `hours_len` | `size_t` | count | number of items in `hours` | the length of the array |
| `ua` | `double` | W/K | ua | finite |
| `balance` | `double` | temperature, one scale for all | balance temperature | finite |
| `efficiency` | `double` | none | efficiency | finite |

- **Result:** The function returns an `int32_t` status; 0 is success. On success it writes `out` (`double`). Heating energy from bins. Single precision: `rm_energybasic_bin_energy_f32` takes `float` for each real value and writes a `float`.
- **Errors:** Status `invalid_input` (1): An input is not finite or is outside its limits, or the result is not finite. Correct the input that the argument position of the code names. Status `null_pointer` (3): a pointer other than `detail` is NULL. Pass a valid pointer.
- **Example:** this block runs in the page test, and the block after it is its printed output.

```c
const double bin_temps[] = {1, 3, 5, 7};
const double hours[] = {100, 200, 300, 400};
double value;
if (rm_energybasic_bin_energy(bin_temps, 4, hours, 4, 250, 18, 0.9, &value, NULL) == 0) {
    printf("bin_energy %.17g\n", value);
}
```

```text
bin_energy 3611111.111111111
```

- **Method:** It adds the heat loss of each bin below the balance temperature times its hours, divided by the efficiency.

### `rm_energybasic_error_kind`, `rm_energybasic_error_kind_name` and `rm_energybasic_version`

- **Call:**

```c
int32_t rm_energybasic_error_kind(int32_t code);
const char *rm_energybasic_error_kind_name(int32_t code);
const char *rm_energybasic_version(void);
```

- **Result:** `error_kind` gives the kind (0 to 5) of a full status code. `error_kind_name` gives the static name of the kind, or `unknown`. `version` gives the static version string. Do not free these strings. These three functions have no `out` and no `detail` argument.

## Errors

Each function returns a status. Status 0 (`RM_ENERGYBASIC_OK`) means success. Otherwise, `code = kind + 256 * (position + 1)`, where `position` is the zero-based C argument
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

For example, `hdd_mean(10, 5, 18, ...)` fails at `t_max`, position 1:
`1 + 256 * (1 + 1) = 513`. A network with `c_air = 0` fails at `net`, position 0:
`1 + 256 * (0 + 1) = 257`. The detail retains `c_air` as the core field name.

`rm_energybasic_error_kind(code)` extracts the kind from the full code.
`rm_energybasic_error_kind_name(code)` also takes the **full code**, and returns the
static name above (`unknown` for an unrecognized kind).
`rm_energybasic_version(void)` returns the static version string.
These three functions have no detail argument. Returned text pointers are static;
do not free them. Text arrays inside a detail belong to the caller's struct.

Only success writes `out`; errors leave it unchanged. Every pointer argument except
`detail` must be nonnull, even with length 0. Null checks precede every other check;
the first null in C parameter order determines the code. Nonnull pointers must be
aligned and valid for the documented lengths, with readable inputs and writable outputs.
Writable buffers must not overlap another argument; overlap is not checked.
With `std`, an internal panic is caught and returns kind `panic`; without `std`, the
bare-metal panic handler described above applies.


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


## Number types

Use `double` with the plain names and `float` with the `_f32` names. The two types do not mix in one call. The results of the `_f32` functions have the bits of the Rust `f32` results.

The input struct `rm_energybasic_two_node` has five `double` fields in order: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` (capacities, then conductances). `rm_energybasic_two_node_f32` has `float` fields. The output struct `rm_energybasic_fit_result` has three `double` fields in order: `c`, `n`, `r_squared`. `rm_energybasic_fit_result_f32` has `float` fields. Pass each struct by pointer. Lengths have the type `size_t`. Selector codes have the type `int32_t`.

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

The series buffer lengths count scalar entries, except `two_node_simulate`, whose output
length counts `[air, mass]` pairs. Leakage lengths count triples `[z, c, n]`.
RC1 series and stack flows retain core partial buffer writes on arithmetic failure;
scalar `inflow` is written only on success. `temperature_bins` adds to existing hours.

## Accuracy

The repository has a validation report of 40 functions in f64 and f32. It compares each function with high-precision reference values. For the 32 functions of the first release, the largest error in the report is 3.389 units of `eps * scale`, and the bound is 16 units. The 8 later functions have the tolerance of their own tests. The C results have the same bits as the Rust results. The full report is at https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json

## Release notes

Newest first. The full list is in https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md

### Unreleased

- New: the C library and its header. They are in this repository only, in no package registry. Build them from a checkout, as the Install section shows.

### Core library 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07)

- The Rust crate `ricemath-energy-basic` on crates.io. The C library calls this crate.

## Help

Report a fault or ask a question on the issues page: https://github.com/ricemath/ricemath-energy-basic/issues

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate, heating_energy_year, heating_energy_from_degree_days

## Optional uncertainty header

`capi/include/ricemath_energybasic_uncertain.h` is optional; the plain header is unchanged. It defines `rm_measured`, `rm_measured_out`, `rm_measured_f32` and `rm_measured_out_f32`, each under its own guard (`RM_MEASURED_DEFINED` and the like), so headers of several libraries can be included in any order. Read `note` of an output as follows: 0 is nothing to report; otherwise `note = kind + 256 * (input position + 1)`. Kind 1 is `near_limit`; kind 2 is `unavailable` (value and std_dev are NaN). Kind alone is a seam with no named input. A call with a note returns status 0. `rm_energybasic_note_text(note)` returns static text.

## Numbers with an uncertainty

Every function that takes real numbers and returns a number or a small record has a measured form. Include `ricemath_energybasic_uncertain.h` after the plain header. The plain calls above do not change.

- `rm_energybasic_<name>_u` (double) and `rm_energybasic_<name>_f32_u` (float) take each real input as an `rm_measured` (value, then std_dev) in the plain order, then `out`, then `detail` last. For a function with several outputs, `out` points to an array of `rm_measured_out`.
- `std_dev` is in the unit of the input; a negative, infinite or NaN `std_dev` is an error that names `std_dev`. On any error the memory at `out` is not changed.
- Reading `note` of an output: 0 is nothing to report. Otherwise `note = kind + 256 * (input position + 1)`. Kind 1 is `near_limit` (an input is within 2 standard deviations of a limit; the value is valid and status is 0). Kind 2 is `unavailable` (value and std_dev are NaN). `rm_energybasic_note_text(note)` gives the text.
- The lower-level form `rm_energybasic_<name>_propagate` (and `_f32`) takes flat arrays and an optional correlation matrix, and can return the full gradient.

The example calls the plain function, the measured function and the propagation function with the same inputs.

```c
#include <stdio.h>
#include "ricemath_energybasic.h"
#include "ricemath_energybasic_uncertain.h"

int main(void) {
    double plain = 0.0;
    rm_measured_out m = {0.0, 0.0, 0};
    const double v[3] = {21.0, 600.0, 200.0};
    const double s[3] = {0.5, 30.0, 5.0};
    double out = 0.0;
    double out_sd = 0.0;
    double grad[3];
    int32_t note = 0;
    rm_energybasic_balance_point(21.0, 600.0, 200.0, &plain, NULL);
    printf("plain %.6f\n", plain);
    rm_energybasic_balance_point_u((rm_measured){21.0, 0.5}, (rm_measured){600.0, 30.0},
                                   (rm_measured){200.0, 5.0}, &m, NULL);
    printf("measured %.6f +/- %.6f note %d\n", m.value, m.std_dev, (int)m.note);
    rm_energybasic_balance_point_propagate(v, s, NULL, &out, &out_sd, &note, grad, NULL);
    printf("propagate %.6f +/- %.6f d/dt_set %.6f\n", out, out_sd, grad[0]);
    return 0;
}
```

```text
plain 18.000000
measured 18.000000 +/- 0.527376 note 0
propagate 18.000000 +/- 0.527376 d/dt_set 1.000000
```

## Technical notes

This section is for people who build or maintain the library. A user does not need it.

`capi/` is a thin, stateless layer over the Rust crate: it has no formula of its own. Its header is generated by `python3 -I tools/gen_capi.py`. For a microcontroller:

For a microcontroller with the `thumbv7em-none-eabihf` Rust target installed, the gate builds
only a static library without `std`:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-energy-basic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_energy_basic_capi.a`.
Link it with the firmware's target linker and startup code. On bare-metal targets this library
supplies the Rust panic handler, which spins forever. Link only one Rust static library into
the firmware so that the panic handler and Rust runtime support have one definition.

The library stores no error state and is thread safe. Each call uses caller-owned storage.
A .NET async call or a Java virtual thread that changes its OS thread cannot lose its error:
the status and optional detail are returned to that call. Concurrent calls must use separate
writable buffers and one detail struct for each call in progress.

### Example program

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
