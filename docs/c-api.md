# ricemath-energy-basic, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

The C library has the same functions as the Rust library, for `double` and for `float`. It has no state and no formula of its own. Each successful result has the bits of the Rust result. The header `ricemath_energybasic.h` also works in C++.

## Install

The C library is in this repository. It is in no package registry, so build it from a checkout.

- You need a C99 compiler (`cc` or `gcc`) and a Rust toolchain, version 1.85 or later.
- The commands below are for Linux. The library has no state, so it needs no start-up call.
- The header is `capi/include/ricemath_energybasic.h`. It is generated, so do not edit it by hand.

Build the static and the shared library from the root of the checkout:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

Include the header in your program:

```c
#include "ricemath_energybasic.h"
```

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_energy_basic_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the `thumbv7em-none-eabihf` Rust target, build a static library without `std`:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-energy-basic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_energy_basic_capi.a`. Link it with the linker and the start-up code of your firmware. This library supplies the Rust panic handler, which spins forever. Link only one Rust static library into the firmware.

## Quick start

This program gets a result. The call writes the answer to `value` and returns the status 0.

```c
#include "ricemath_energybasic.h"
#include <stdio.h>

int main(void)
{
    double value = 0;
    int32_t code = rm_energybasic_hdd_met_office(5, 20, 15.5, &value, NULL);
    if (code != RM_ENERGYBASIC_OK) { return 1; }
    printf("heating degree days: %.17g\n", value);
    return 0;
}
```

```text
heating degree days: 4.125
```

This program shows an error. The call returns a status that is not 0. It also fills the optional `detail` struct, which tells you the field and the reason.

```c
#include "ricemath_energybasic.h"
#include <stdio.h>

int main(void)
{
    double value = 0;
    rm_energybasic_error_detail detail;
    /* t_max (10) is below t_min (20), so the call fails. */
    int32_t code = rm_energybasic_hdd_mean(20, 10, 18, &value, &detail);
    if (code != RM_ENERGYBASIC_OK) {
        printf("code=%d kind=%s field=%s reason=%s\n", (int)code,
               rm_energybasic_error_kind_name(code), detail.field, detail.reason);
        return 0;
    }
    return 1;
}
```

```text
code=513 kind=invalid_input field=t_max reason=must be at least t_min
```

Build each program as shown in [Install](#install).

## Functions

The C name of a function is `rm_energybasic_` plus the name in its heading. For single precision, add `_f32` at the end. Each call returns an `int32_t` status. 0 is success. Any other value is an error (see [Errors](#errors)). The table is the index of the 60 calculation functions: a name links to its section. It shows the arguments before the output pointers and `detail`.

| Module | Function | Arguments before outputs and `detail` | Result |
|---|---|---|---|
| daily | [`hdd_single_triangle`](#other-functions) | `t_min, t_max, base` | Single-triangle heating degree days |
| daily | [`cdd_single_triangle`](#other-functions) | `t_min, t_max, base` | Single-triangle cooling degree days |
| daily | [`hdd_double_triangle`](#other-functions) | `t_min, t_max, t_min_next, base` | Double-triangle heating degree days |
| daily | [`cdd_double_triangle`](#other-functions) | `t_min, t_max, t_min_next, base` | Double-triangle cooling degree days |
| fit | [`degree_day_regression`](#other-functions) | `t_mean, t_mean_len, energy, energy_len, base, kind` | Outputs: intercept, slope, r_squared |
| fit | [`variable_base_fit`](#other-functions) | `t_mean, t_mean_len, energy, energy_len, kind, base_lo, base_hi, steps` | Outputs: base_out, intercept, slope, r_squared |
| infiltration | [`ach_from_decay`](#other-functions) | `c0, c1, c_out, dt` | Decay rate per unit of dt |
| infiltration | [`ach_from_decay_series`](#other-functions) | `times, times_len, conc, conc_len, c_out` | Decay rate per unit of times |
| infiltration | [`ach_from_constant_injection`](#other-functions) | `rate, conc, c_out, volume` | Constant-injection air change rate |
| monthly | [`hdd_monthly_hitchin`](#other-functions) | `t_mean, base, k, days` | Hitchin heating degree days |
| monthly | [`cdd_monthly_hitchin`](#other-functions) | `t_mean, base, k, days` | Hitchin cooling degree days |
| monthly | [`degree_days_hitchin_months`](#other-functions) | `months, n, base, k, kind` | Sum over n adjacent [mean temperature, days] pairs |
| daily | [`hdd_mean`](#hdd_mean) | `t_min, t_max, base` | Heating degree days, mean method |
| daily | [`cdd_mean`](#cdd_mean) | `t_min, t_max, base` | Cooling degree days, mean method |
| daily | [`hdd_met_office`](#hdd_met_office) | `t_min, t_max, base` | Heating degree days, four-case method |
| daily | [`cdd_met_office`](#cdd_met_office) | `t_min, t_max, base` | Cooling degree days, four-case method |
| sine | [`hdd_single_sine`](#hdd_single_sine) | `t_min, t_max, base` | Heating degree days, daily sine |
| sine | [`cdd_single_sine`](#cdd_single_sine) | `t_min, t_max, base` | Cooling degree days, daily sine |
| sine | [`hdd_double_sine`](#hdd_double_sine) | `t_min, t_max, t_min_next, base` | Mean of two heating single sines |
| sine | [`cdd_double_sine`](#cdd_double_sine) | `t_min, t_max, t_min_next, base` | Mean of two cooling single sines |
| sine | [`cdd_single_sine_horizontal`](#other-functions) | `t_min, t_max, base, upper` | Cooling degree days, temperature capped at `upper` |
| sine | [`cdd_single_sine_vertical`](#other-functions) | `t_min, t_max, base, upper` | Cooling degree days, no contribution above `upper` |
| sine | [`cdd_double_sine_horizontal`](#other-functions) | `t_min, t_max, t_min_next, base, upper` | Mean of two horizontal cutoffs |
| sine | [`cdd_double_sine_vertical`](#other-functions) | `t_min, t_max, t_min_next, base, upper` | Mean of two vertical cutoffs |
| series | [`hdd_hourly`](#hdd_hourly) | `temps, n, base` | Sum of hourly heating deficits divided by 24 |
| series | [`cdd_hourly`](#cdd_hourly) | `temps, n, base` | Sum of hourly cooling excesses divided by 24 |
| series | [`degree_day_sum`](#degree_day_sum) | `days, n, base, kind, method` | Sum of selected daily degree days |
| monthly | [`hdd_monthly_erbs`](#hdd_monthly_erbs) | `t_mean, sigma, base, days` | Monthly heating degree days, Erbs |
| monthly | [`cdd_monthly_erbs`](#cdd_monthly_erbs) | `t_mean, sigma, base, days` | Monthly cooling degree days, Erbs |
| balance | [`balance_point`](#balance_point) | `t_set, gains, ua` | Balance temperature: setpoint minus gains / ua |
| balance | [`degree_day_energy`](#degree_day_energy) | `ua, degree_days, efficiency` | Input energy: 24 ua degree_days / efficiency |
| balance | [`ua_from_energy`](#ua_from_energy) | `energy, degree_days, efficiency` | Heat loss coefficient, inverse of energy |
| infiltration | [`sherman_grimsrud_flow`](#sherman_grimsrud_flow) | `ela, dt, wind, c_stack, c_wind` | Basic infiltration flow |
| infiltration | [`enhanced_flow`](#enhanced_flow) | `c, n, dt, wind, c_stack, c_wind, shelter` | Enhanced infiltration flow |
| infiltration | [`air_changes_per_hour`](#air_changes_per_hour) | `flow, volume` | 3600 flow / volume |
| power_law | [`stack_pressure`](#stack_pressure) | `rho_out, g, height, t_in, t_out` | Signed stack pressure difference |
| power_law | [`wind_pressure`](#wind_pressure) | `rho, cp, speed` | Signed wind pressure difference |
| power_law | [`power_law_flow`](#power_law_flow) | `c, n, dp` | Signed flow: sign(dp) c abs(dp)^n |
| power_law | [`leakage_area`](#leakage_area) | `c, n, dp_ref, rho, cd` | Leakage area at reference pressure |
| power_law | [`superpose_flows`](#superpose_flows) | `q_stack, q_wind, n, b` | Combined stack and wind flow |
| fit | [`power_law_fit`](#power_law_fit) | `dp, dp_len, q, q_len` | Fit struct: coefficient, exponent, R² in log space |
| rc1 | [`rc1_time_constant`](#rc1_time_constant) | `r, c` | Time constant r c |
| rc1 | [`rc1_steady`](#rc1_steady) | `r, t_out, q` | Steady temperature |
| rc1 | [`rc1_step`](#rc1_step) | `r, c, dt, t0, t_out, q` | Temperature after exact constant-input step |
| rc1 | [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint) | `r, c, dt, t0, t_out, t_set` | Constant heat input to reach setpoint |
| rc2 | [`two_node_steady`](#two_node_steady) | `net, t_out, q_air, q_mass` | Two steady temperatures |
| rc2 | [`two_node_time_constants`](#two_node_time_constants) | `net` | Two time constants |
| rc2 | [`two_node_step`](#two_node_step) | `net, dt, state, t_out, q_air, q_mass` | Two temperatures after exact step |
| power_law | [`wind_speed_power_law`](#other-functions) | `speed_ref, z_ref, z, alpha` | Power-law wind profile |
| power_law | [`wind_speed_log_law`](#other-functions) | `speed_ref, z_ref, z, z0` | Logarithmic wind profile |
| power_law | [`wind_speed_site`](#other-functions) | `speed_met, z_met, alpha_met, delta_met, z, alpha, delta` | Site wind profile |
| power_law | [`wind_pressure_at_height`](#other-functions) | `rho, cp, speed_ref, z_ref, z, alpha` | Wind pressure at height |
| power_law | [`neutral_level`](#other-functions) | `leaks, leaks_len, rho_out, g, t_in, t_out` | Neutral level from leakage triples [z, c, n] |
| power_law | [`stack_flows`](#other-functions) | `leaks, leaks_len, rho_out, g, t_in, t_out, out, out_len, inflow` | Per-opening flows and scalar total inflow |
| rc1 | [`rc1_simulate`](#other-functions) | `r, c, dt, t0, t_out, t_out_len, q, q_len, out, out_len` | Temperature series |
| rc1 | [`rc1_heat_for_setpoints`](#other-functions) | `r, c, dt, t0, t_out, t_out_len, t_set, t_set_len, out, out_len` | Heat series for setpoints |
| rc2 | [`two_node_simulate`](#other-functions) | `net, dt, state, t_out, t_out_len, q_air, q_air_len, q_mass, q_mass_len, out, out_len` | Temperature pairs [air, mass] |
| series | [`temperature_bins`](#other-functions) | `temps, temps_len, lowest, width, out, out_len` | Accumulate counts into initialized nonnegative hours |
| series | [`degree_days_from_bins`](#other-functions) | `bin_temps, bin_temps_len, hours, hours_len, base, kind` | Degree days from temperature bins |
| series | [`bin_energy`](#other-functions) | `bin_temps, bin_temps_len, hours, hours_len, ua, balance, efficiency` | Heating energy from bins |

### `air_changes_per_hour`

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.

- **Call:**

```c
int32_t rm_energybasic_air_changes_per_hour(double flow, double volume, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | `double` | m^3/s | Air flow per second, at least 0, for example in m^3/s. | at least 0; finite |
| `volume` | `double` | m^3 | Volume of the building, greater than 0, same volume unit, for example in m^3. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** Air changes per hour. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_air_changes_per_hour(0.05, 300, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.59999999999999998
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

- **Single precision:** `rm_energybasic_air_changes_per_hour_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `balance_point`

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.

- **Call:**

```c
int32_t rm_energybasic_balance_point(double t_set, double gains, double ua, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_set` | `double` | as the other inputs | Wanted indoor temperature, finite. | finite |
| `gains` | `double` | W | Mean free heat from people, lights and sun, finite, for example in W. | finite |
| `ua` | `double` | W/K | Heat loss coefficient, greater than 0, for example in W/K. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** The balance point, in the temperature unit of `t_set`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_balance_point(20, 500, 250, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=18
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

- **Single precision:** `rm_energybasic_balance_point_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_double_sine`

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

- **Call:**

```c
int32_t rm_energybasic_cdd_double_sine(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day. | finite |
| `t_min_next` | `double` | as the other inputs | Lowest temperature of the next day. | finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_cdd_double_sine(8, 24, 9, 18, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=1.6558553758654113
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

- **Single precision:** `rm_energybasic_cdd_double_sine_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_hourly`

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

- **Call:**

```c
int32_t rm_energybasic_cdd_hourly(const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | `const double *` | temperature | The hourly temperatures, in time order. | Not null. `n` readable values. |
| `n` | `size_t` | count | The number of hourly values, or of days. | At most the length of the array. |
| `base` | `double` | as the other inputs | Base temperature, finite. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: Both are in the same temperature unit.

- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const double temps[] = {10, 12, 15, 18, 14, 11};
double value;
int32_t code = rm_energybasic_cdd_hourly(temps, 6, 12, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.45833333333333331
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

- **Single precision:** `rm_energybasic_cdd_hourly_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_mean`

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

- **Call:**

```c
int32_t rm_energybasic_cdd_mean(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_cdd_mean(8, 24, 18, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

- **Single precision:** `rm_energybasic_cdd_mean_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_met_office`

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

- **Call:**

```c
int32_t rm_energybasic_cdd_met_office(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_cdd_met_office(8, 24, 18, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=1.5
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

- **Single precision:** `rm_energybasic_cdd_met_office_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_monthly_erbs`

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

- **Call:**

```c
int32_t rm_energybasic_cdd_monthly_erbs(double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | as the other inputs | Mean temperature of the month, finite. | finite |
| `sigma` | `double` | as the other inputs | Standard deviation of the daily mean temperatures, greater than 0. | greater than 0; finite |
| `base` | `double` | as the other inputs | Base temperature, finite. | finite |
| `days` | `double` | temperature | The daily pairs `[t_min, t_max]`, one pair for each day. | Not null. `2 * n` readable values. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: The temperatures are in one unit.

- **Result:** Degree days for the whole month, in the unit of the temperatures. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_cdd_monthly_erbs(24, 3, 18, 31, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=225.44748451484867
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

- **Single precision:** `rm_energybasic_cdd_monthly_erbs_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `cdd_single_sine`

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

- **Call:**

```c
int32_t rm_energybasic_cdd_single_sine(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_cdd_single_sine(8, 24, 18, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=1.6264790227563319
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

- **Single precision:** `rm_energybasic_cdd_single_sine_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `degree_day_energy`

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.

- **Call:**

```c
int32_t rm_energybasic_degree_day_energy(double ua, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ua` | `double` | W/K | Heat loss coefficient, at least 0, for example in W/K. | at least 0; finite |
| `degree_days` | `double` | as the other inputs | Degree days of the period, at least 0. | at least 0; finite |
| `efficiency` | `double` | as the other inputs | A plain number greater than 0, for example 0.9; it can be above 1. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_degree_day_energy(250, 100, 0.9, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=666666.66666666663
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

- **Single precision:** `rm_energybasic_degree_day_energy_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `degree_day_sum`

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.

- **Call:**

```c
int32_t rm_energybasic_degree_day_sum(const double *days, size_t n, double base, int32_t kind, int32_t method, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `days` | `const double *` | temperature | The daily pairs `[t_min, t_max]`, one pair for each day. | Not null. `2 * n` readable values. |
| `n` | `size_t` | count | The number of hourly values, or of days. | At most the length of the array. |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `kind` | `int32_t` | none | `RM_ENERGYBASIC_KIND_HEATING` (0) or `RM_ENERGYBASIC_KIND_COOLING` (1). | 0 or 1. |
| `method` | `int32_t` | none | `RM_ENERGYBASIC_METHOD_MEAN` (0), `RM_ENERGYBASIC_METHOD_MET_OFFICE` (1) or `RM_ENERGYBASIC_METHOD_SINGLE_SINE` (2). | 0, 1 or 2. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: The temperatures are finite and in one unit.

- **Result:** The sum of the degree days of all days, in the unit of the inputs. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const double days[] = {5, 15, 8, 22, 12, 30}; /* three days: [t_min, t_max] pairs */
double value;
int32_t code = rm_energybasic_degree_day_sum(days, 3, 15.5, RM_ENERGYBASIC_KIND_HEATING, RM_ENERGYBASIC_METHOD_MET_OFFICE, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=8.5
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

- **Single precision:** `rm_energybasic_degree_day_sum_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `enhanced_flow`

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.

- **Call:**

```c
int32_t rm_energybasic_enhanced_flow(double c, double n, double dt, double wind, double c_stack, double c_wind, double shelter, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | as the other inputs | Flow coefficient, at least 0. | at least 0; finite |
| `n` | `double` | count | The number of hourly values, or of days. | At most the length of the array. |
| `dt` | `double` | as the other inputs | Indoor minus outdoor temperature, can be negative. | finite |
| `wind` | `double` | as the other inputs | Wind speed, at least 0. | at least 0; finite |
| `c_stack` | `double` | as the other inputs | Your coefficients, at least 0. | at least 0; finite |
| `c_wind` | `double` | as the other inputs | Your coefficients, at least 0. | at least 0; finite |
| `shelter` | `double` | as the other inputs | How much nearby objects slow the wind, at least 0. | at least 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite.

- **Result:** An air flow, in the flow unit of `c`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_enhanced_flow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.046927669963889612
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

- **Single precision:** `rm_energybasic_enhanced_flow_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_double_sine`

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

- **Call:**

```c
int32_t rm_energybasic_hdd_double_sine(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day. | finite |
| `t_min_next` | `double` | as the other inputs | Lowest temperature of the next day. | finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_hdd_double_sine(5, 20, 7, 15.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=3.6243698830430504
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

- **Single precision:** `rm_energybasic_hdd_double_sine_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_hourly`

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

- **Call:**

```c
int32_t rm_energybasic_hdd_hourly(const double *temps, size_t n, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temps` | `const double *` | temperature | The hourly temperatures, in time order. | Not null. `n` readable values. |
| `n` | `size_t` | count | The number of hourly values, or of days. | At most the length of the array. |
| `base` | `double` | as the other inputs | Base temperature, finite. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: Both are in the same temperature unit.

- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const double temps[] = {10, 12, 15, 18, 14, 11};
double value;
int32_t code = rm_energybasic_hdd_hourly(temps, 6, 15.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.64583333333333337
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

- **Single precision:** `rm_energybasic_hdd_hourly_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_mean`

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

- **Call:**

```c
int32_t rm_energybasic_hdd_mean(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_hdd_mean(5, 20, 15.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=3
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

- **Single precision:** `rm_energybasic_hdd_mean_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_met_office`

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

- **Call:**

```c
int32_t rm_energybasic_hdd_met_office(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_hdd_met_office(5, 20, 15.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=4.125
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

- **Single precision:** `rm_energybasic_hdd_met_office_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_monthly_erbs`

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

- **Call:**

```c
int32_t rm_energybasic_hdd_monthly_erbs(double t_mean, double sigma, double base, double days, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_mean` | `double` | as the other inputs | Mean temperature of the month, finite. | finite |
| `sigma` | `double` | as the other inputs | Standard deviation of the daily mean temperatures, greater than 0. | greater than 0; finite |
| `base` | `double` | as the other inputs | Base temperature, finite. | finite |
| `days` | `double` | temperature | The daily pairs `[t_min, t_max]`, one pair for each day. | Not null. `2 * n` readable values. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: The temperatures are in one unit.

- **Result:** Degree days for the whole month, in the unit of the temperatures. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_hdd_monthly_erbs(5, 4, 15.5, 31, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=362.84954587227099
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

- **Single precision:** `rm_energybasic_hdd_monthly_erbs_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `hdd_single_sine`

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

- **Call:**

```c
int32_t rm_energybasic_hdd_single_sine(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_min` | `double` | as the other inputs | Lowest temperature of the day. | finite |
| `t_max` | `double` | as the other inputs | Highest temperature of the day, not below `t_min`. | not below `t_min`; finite |
| `base` | `double` | as the other inputs | Base temperature. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All three are in the same temperature unit and must be finite numbers.

- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_hdd_single_sine(5, 20, 15.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=4.0809883631383626
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

- **Single precision:** `rm_energybasic_hdd_single_sine_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `leakage_area`

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.

- **Call:**

```c
int32_t rm_energybasic_leakage_area(double c, double n, double dp_ref, double rho, double cd, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | as the other inputs | Flow coefficient, at least 0. | at least 0; finite |
| `n` | `double` | count | The number of hourly values, or of days. | At most the length of the array. |
| `dp_ref` | `double` | as the other inputs | Reference pressure difference, greater than 0, for example 4 Pa. | greater than 0; finite |
| `rho` | `double` | as the other inputs | Air density, greater than 0. | greater than 0; finite |
| `cd` | `double` | as the other inputs | Discharge coefficient, greater than 0; use 1 for an effective leakage area. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_leakage_area(0.05, 0.65, 4, 1.2, 0.6, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.079470030161019362
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

- **Single precision:** `rm_energybasic_leakage_area_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `power_law_fit`

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.

- **Call:**

```c
int32_t rm_energybasic_power_law_fit(const double *dp, size_t dp_len, const double *q, size_t q_len, rm_energybasic_fit_result *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | `const double *` | pressure | The test pressures. | Not null. `dp_len` readable values. |
| `dp_len` | `size_t` | count | The number of pressures. | The fit needs matching lengths. |
| `q` | `const double *` | flow | The measured flows, in the same order as `dp`. | Not null. `q_len` readable values. |
| `q_len` | `size_t` | count | The number of flows. | The fit needs matching lengths. |
| `out` | `rm_energybasic_fit_result *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit). The call writes it through `out` as a struct `rm_energybasic_fit_result` with the fields `c` (coefficient), `n` (exponent) and `r_squared`.

- **Errors:**
  - `invalid_input` (kind 1): There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const double dp[] = {10, 20, 30, 50};
const double q[] = {0.4, 0.62, 0.8, 1.1};
rm_energybasic_fit_result fit;
int32_t code = rm_energybasic_power_law_fit(dp, 4, q, 4, &fit, NULL);
printf("code=%d c=%.17g n=%.17g r_squared=%.17g\n", (int)code, fit.c, fit.n, fit.r_squared);
```

```text
code=0 c=0.09415418501195208 n=0.62872002987616427 r_squared=0.99998771599245961
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

- **Single precision:** `rm_energybasic_power_law_fit_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `power_law_flow`

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.

- **Call:**

```c
int32_t rm_energybasic_power_law_flow(double c, double n, double dp, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` | as the other inputs | Flow coefficient, at least 0. | at least 0; finite |
| `n` | `double` | count | The number of hourly values, or of days. | At most the length of the array. |
| `dp` | `double` | pressure | The test pressures. | Not null. `dp_len` readable values. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_power_law_flow(0.05, 0.65, 10, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.2233417960754816
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

- **Single precision:** `rm_energybasic_power_law_flow_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `rc1_heat_for_setpoint`

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.

- **Call:**

```c
int32_t rm_energybasic_rc1_heat_for_setpoint(double r, double c, double dt, double t0, double t_out, double t_set, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | Thermal resistance, greater than 0, for example in K/W. | greater than 0; finite |
| `c` | `double` | J/K | Heat capacity, greater than 0, for example in J/K. | greater than 0; finite |
| `dt` | `double` | s | Length of the step, greater than 0, for example in s. | greater than 0; finite |
| `t0` | `double` | as the other inputs | Start temperature. | finite |
| `t_out` | `double` | as the other inputs | Outside temperature. | finite |
| `t_set` | `double` | as the other inputs | Wanted temperature at the end. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite.

- **Result:** A constant heat input, for example in W. A negative value means cooling. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_rc1_heat_for_setpoint(0.01, 1e6, 3600, 18, 5, 20, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=1961.542635417265
```

- **Method:** It reverses the step formula to solve for the heat input.

- **Single precision:** `rm_energybasic_rc1_heat_for_setpoint_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `rc1_steady`

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.

- **Call:**

```c
int32_t rm_energybasic_rc1_steady(double r, double t_out, double q, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | Thermal resistance, greater than 0, for example in K/W. | greater than 0; finite |
| `t_out` | `double` | as the other inputs | Outside temperature, finite. | finite |
| `q` | `double` | flow | The measured flows, in the same order as `dp`. | Not null. `q_len` readable values. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A temperature, in the unit of `t_out`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_rc1_steady(0.01, 5, 1000, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=15
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

- **Single precision:** `rm_energybasic_rc1_steady_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `rc1_step`

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.

- **Call:**

```c
int32_t rm_energybasic_rc1_step(double r, double c, double dt, double t0, double t_out, double q, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | Thermal resistance, greater than 0, for example in K/W. | greater than 0; finite |
| `c` | `double` | J/K | Heat capacity, greater than 0, for example in J/K. | greater than 0; finite |
| `dt` | `double` | s | Length of the step, at least 0, for example in s. | at least 0; finite |
| `t0` | `double` | as the other inputs | Start temperature. | finite |
| `t_out` | `double` | as the other inputs | Outside temperature. | finite |
| `q` | `double` | flow | The measured flows, in the same order as `dp`. | Not null. `q_len` readable values. |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite.

- **Result:** The temperature at the end of the step, in the unit of `t0`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_rc1_step(0.01, 1e6, 3600, 18, 5, 1000, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=17.093028978213095
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

- **Single precision:** `rm_energybasic_rc1_step_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `rc1_time_constant`

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.

- **Call:**

```c
int32_t rm_energybasic_rc1_time_constant(double r, double c, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | K/W | Thermal resistance, greater than 0, for example in K/W. | greater than 0; finite |
| `c` | `double` | J/K | Heat capacity, greater than 0, for example in J/K. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A time, in seconds when you use the units above. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_rc1_time_constant(0.01, 1e6, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=10000
```

- **Method:** It multiplies the resistance by the heat capacity.

- **Single precision:** `rm_energybasic_rc1_time_constant_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `sherman_grimsrud_flow`

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.

- **Call:**

```c
int32_t rm_energybasic_sherman_grimsrud_flow(double ela, double dt, double wind, double c_stack, double c_wind, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ela` | `double` | as the other inputs | Effective leakage area, at least 0. | at least 0; finite |
| `dt` | `double` | as the other inputs | Indoor minus outdoor temperature, can be negative. | finite |
| `wind` | `double` | as the other inputs | Wind speed, at least 0. | at least 0; finite |
| `c_stack` | `double` | as the other inputs | Your coefficients for the stack and the wind effect, at least 0. | at least 0; finite |
| `c_wind` | `double` | as the other inputs | Your coefficients for the stack and the wind effect, at least 0. | at least 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite and in units that agree with your coefficients.

- **Result:** An air flow, in the flow unit of your coefficients. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_sherman_grimsrud_flow(0.05, 20, 4, 0.05, 0.1, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.080622577482985514
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

- **Single precision:** `rm_energybasic_sherman_grimsrud_flow_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `stack_pressure`

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.

- **Call:**

```c
int32_t rm_energybasic_stack_pressure(double rho_out, double g, double height, double t_in, double t_out, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_out` | `double` | kg/m^3 | Outside air density, greater than 0, for example in kg/m^3. | greater than 0; finite |
| `g` | `double` | as the other inputs | Gravity, greater than 0, for example 9.81 m/s^2. | greater than 0; finite |
| `height` | `double` | m | Height above the neutral level, finite, can be negative, for example in m. | above the neutral level; finite |
| `t_in` | `double` | kelvin | Inside and outside absolute temperatures, greater than 0, for example in kelvin. | greater than 0; finite |
| `t_out` | `double` | kelvin | Inside and outside absolute temperatures, greater than 0, for example in kelvin. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A pressure difference, in pascals when you use the units above. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_stack_pressure(1.2, 9.81, 10, 293.15, 273.15, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=8.0313832508954466
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

- **Single precision:** `rm_energybasic_stack_pressure_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `superpose_flows`

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.

- **Call:**

```c
int32_t rm_energybasic_superpose_flows(double q_stack, double q_wind, double n, double b, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_stack` | `double` | as the other inputs | Flow from the stack effect, at least 0. | at least 0; finite |
| `q_wind` | `double` | as the other inputs | Flow from the wind, at least 0, same unit. | at least 0; finite |
| `n` | `double` | count | The number of hourly values, or of days. | At most the length of the array. |
| `b` | `double` | as the other inputs | Interaction factor, finite, your own choice. | finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_superpose_flows(0.03, 0.04, 0.65, 0.5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=0.063642901516787531
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

- **Single precision:** `rm_energybasic_superpose_flows_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `two_node_steady`

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.

- **Call:**

```c
int32_t rm_energybasic_two_node_steady(const rm_energybasic_two_node *net, double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K (consistent units) | The five fields of the network: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`. Capacities come first, then conductances. | Not null. Each capacity above 0. Each conductance at least 0. |
| `t_out` | `double` | as the other inputs | Outside temperature. | finite |
| `q_air` | `double` | W | Heat input to the air, for example in W. | finite |
| `q_mass` | `double` | W | Heat input to the mass, for example in W. | finite |
| `out` | `double[2]` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite.

- **Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`. The call writes it through `out` as an array of two `double` values.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20}; /* c_air, c_mass, g_air_out, g_air_mass, g_mass_out */
double out[2];
int32_t code = rm_energybasic_two_node_steady(&net, 5, 1000, 0, out, NULL);
printf("code=%d air=%.17g mass=%.17g\n", (int)code, out[0], out[1]);
```

```text
code=0 air=13.387096774193548 mass=13.064516129032258
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

- **Single precision:** `rm_energybasic_two_node_steady_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `two_node_step`

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.

- **Call:**

```c
int32_t rm_energybasic_two_node_step(const rm_energybasic_two_node *net, double dt, const double state[2], double t_out, double q_air, double q_mass, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K (consistent units) | The five fields of the network: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`. Capacities come first, then conductances. | Not null. Each capacity above 0. Each conductance at least 0. |
| `dt` | `double` | s | Length of the step, at least 0, for example in s. | at least 0; finite |
| `state` | `const double[2]` | same as `t_out` | The start temperatures, in the order `[air, mass]`. | Not null. Two finite values. |
| `t_out` | `double` | as the other inputs | Outside temperature. | finite |
| `q_air` | `double` | W | Heat inputs, for example in W. | finite |
| `q_mass` | `double` | W | Heat inputs, for example in W. | finite |
| `out` | `double[2]` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: All are finite.

- **Result:** A pair `[air, mass]` of temperatures at the end of the step. The call writes it through `out` as an array of two `double` values.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20}; /* c_air, c_mass, g_air_out, g_air_mass, g_mass_out */
const double state[2] = {20, 19};
double out[2];
int32_t code = rm_energybasic_two_node_step(&net, 3600, state, 5, 1000, 0, out, NULL);
printf("code=%d air=%.17g mass=%.17g\n", (int)code, out[0], out[1]);
```

```text
code=0 air=18.508278641022123 mass=18.95201538374954
```

- **Method:** It uses the exact solution of the two linked equations over the step.

- **Single precision:** `rm_energybasic_two_node_step_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `two_node_time_constants`

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.

- **Call:**

```c
int32_t rm_energybasic_two_node_time_constants(const rm_energybasic_two_node *net, double out[2], rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `const rm_energybasic_two_node *` | J/K and W/K (consistent units) | The five fields of the network: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`. Capacities come first, then conductances. | Not null. Each capacity above 0. Each conductance at least 0. |
| `out` | `double[2]` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K. The call writes it through `out` as an array of two `double` values.

- **Errors:**
  - `invalid_input` (kind 1): A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
const rm_energybasic_two_node net = {1e6, 2e7, 100, 500, 20}; /* c_air, c_mass, g_air_out, g_air_mass, g_mass_out */
double out[2];
int32_t code = rm_energybasic_two_node_time_constants(&net, out, NULL);
printf("code=%d long=%.17g short=%.17g\n", (int)code, out[0], out[1]);
```

```text
code=0 long=200325.19896005341 short=1610.2849109143565
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

- **Single precision:** `rm_energybasic_two_node_time_constants_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `ua_from_energy`

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.

- **Call:**

```c
int32_t rm_energybasic_ua_from_energy(double energy, double degree_days, double efficiency, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | `double` | Wh | Energy used, at least 0, for example in Wh. | at least 0; finite |
| `degree_days` | `double` | as the other inputs | Degree days of the same period, greater than 0. | greater than 0; finite |
| `efficiency` | `double` | as the other inputs | A plain number greater than 0; it can be above 1. | greater than 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** The heat loss coefficient. Wh and kelvin days give W/K. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_ua_from_energy(540000, 100, 0.9, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=202.5
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

- **Single precision:** `rm_energybasic_ua_from_energy_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### `wind_pressure`

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.

- **Call:**

```c
int32_t rm_energybasic_wind_pressure(double rho, double cp, double speed, double *out, rm_energybasic_error_detail *detail);
```

- **Inputs:** the table shows each argument. The last two arguments are the output and the optional `detail`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `double` | kg/m^3 | Air density, greater than 0, for example in kg/m^3. | greater than 0; finite |
| `cp` | `double` | as the other inputs | Wind pressure coefficient, a plain number that you choose; it can be negative. | finite |
| `speed` | `double` | m/s | Wind speed, at least 0, for example in m/s. | at least 0; finite |
| `out` | `double *` | see Result | Where the call writes the result. | Not null. Written on success only. |
| `detail` | `rm_energybasic_error_detail *` | none | Optional error detail. | May be null. |

Rule for all inputs: .

- **Result:** A pressure difference, in pascals when you use the units above. The call writes it through `out` as one `double`.

- **Errors:**
  - `invalid_input` (kind 1): An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Correct the input that the status code names (see [Errors](#errors)).
  - `null_pointer` (kind 3): a pointer argument is null. Pass a valid pointer. Only `detail` may be null.

- **Example:**

```c
double value;
int32_t code = rm_energybasic_wind_pressure(1.2, 0.6, 5, &value, NULL);
printf("code=%d value=%.17g\n", (int)code, value);
```

```text
code=0 value=9
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

- **Single precision:** `rm_energybasic_wind_pressure_f32` takes and writes `float` in place of `double`, in the same order. Its result has the bits of the Rust `f32` result.

### Other functions

These functions have no plain-words text yet. Each returns an `int32_t` status, takes the output pointer and `detail` last, and has an `_f32` twin. Their arguments and results are in the index table above.

| Function | Call (double) |
|---|---|
| `hdd_single_triangle` | `int32_t rm_energybasic_hdd_single_triangle(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_single_triangle` | `int32_t rm_energybasic_cdd_single_triangle(double t_min, double t_max, double base, double *out, rm_energybasic_error_detail *detail);` |
| `hdd_double_triangle` | `int32_t rm_energybasic_hdd_double_triangle(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_double_triangle` | `int32_t rm_energybasic_cdd_double_triangle(double t_min, double t_max, double t_min_next, double base, double *out, rm_energybasic_error_detail *detail);` |
| `degree_day_regression` | `int32_t rm_energybasic_degree_day_regression(const double *t_mean, size_t t_mean_len, const double *energy, size_t energy_len, double base, int32_t kind, double *intercept, double *slope, double *r_squared, rm_energybasic_error_detail *detail);` |
| `variable_base_fit` | `int32_t rm_energybasic_variable_base_fit(const double *t_mean, size_t t_mean_len, const double *energy, size_t energy_len, int32_t kind, double base_lo, double base_hi, size_t steps, double *base_out, double *intercept, double *slope, double *r_squared, rm_energybasic_error_detail *detail);` |
| `ach_from_decay` | `int32_t rm_energybasic_ach_from_decay(double c0, double c1, double c_out, double dt, double *out, rm_energybasic_error_detail *detail);` |
| `ach_from_decay_series` | `int32_t rm_energybasic_ach_from_decay_series(const double *times, size_t times_len, const double *conc, size_t conc_len, double c_out, double *out, rm_energybasic_error_detail *detail);` |
| `ach_from_constant_injection` | `int32_t rm_energybasic_ach_from_constant_injection(double rate, double conc, double c_out, double volume, double *out, rm_energybasic_error_detail *detail);` |
| `hdd_monthly_hitchin` | `int32_t rm_energybasic_hdd_monthly_hitchin(double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_monthly_hitchin` | `int32_t rm_energybasic_cdd_monthly_hitchin(double t_mean, double base, double k, double days, double *out, rm_energybasic_error_detail *detail);` |
| `degree_days_hitchin_months` | `int32_t rm_energybasic_degree_days_hitchin_months(const double *months, size_t n, double base, double k, int32_t kind, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_single_sine_horizontal` | `int32_t rm_energybasic_cdd_single_sine_horizontal(double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_single_sine_vertical` | `int32_t rm_energybasic_cdd_single_sine_vertical(double t_min, double t_max, double base, double upper, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_double_sine_horizontal` | `int32_t rm_energybasic_cdd_double_sine_horizontal(double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail);` |
| `cdd_double_sine_vertical` | `int32_t rm_energybasic_cdd_double_sine_vertical(double t_min, double t_max, double t_min_next, double base, double upper, double *out, rm_energybasic_error_detail *detail);` |
| `wind_speed_power_law` | `int32_t rm_energybasic_wind_speed_power_law(double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail);` |
| `wind_speed_log_law` | `int32_t rm_energybasic_wind_speed_log_law(double speed_ref, double z_ref, double z, double z0, double *out, rm_energybasic_error_detail *detail);` |
| `wind_speed_site` | `int32_t rm_energybasic_wind_speed_site(double speed_met, double z_met, double alpha_met, double delta_met, double z, double alpha, double delta, double *out, rm_energybasic_error_detail *detail);` |
| `wind_pressure_at_height` | `int32_t rm_energybasic_wind_pressure_at_height(double rho, double cp, double speed_ref, double z_ref, double z, double alpha, double *out, rm_energybasic_error_detail *detail);` |
| `neutral_level` | `int32_t rm_energybasic_neutral_level(const double *leaks, size_t leaks_len, double rho_out, double g, double t_in, double t_out, double *out, rm_energybasic_error_detail *detail);` |
| `stack_flows` | `int32_t rm_energybasic_stack_flows(const double *leaks, size_t leaks_len, double rho_out, double g, double t_in, double t_out, double *out, size_t out_len, double *inflow, rm_energybasic_error_detail *detail);` |
| `rc1_simulate` | `int32_t rm_energybasic_rc1_simulate(double r, double c, double dt, double t0, const double *t_out, size_t t_out_len, const double *q, size_t q_len, double *out, size_t out_len, rm_energybasic_error_detail *detail);` |
| `rc1_heat_for_setpoints` | `int32_t rm_energybasic_rc1_heat_for_setpoints(double r, double c, double dt, double t0, const double *t_out, size_t t_out_len, const double *t_set, size_t t_set_len, double *out, size_t out_len, rm_energybasic_error_detail *detail);` |
| `two_node_simulate` | `int32_t rm_energybasic_two_node_simulate(const rm_energybasic_two_node *net, double dt, const double state[2], const double *t_out, size_t t_out_len, const double *q_air, size_t q_air_len, const double *q_mass, size_t q_mass_len, double out[2], size_t out_len, rm_energybasic_error_detail *detail);` |
| `temperature_bins` | `int32_t rm_energybasic_temperature_bins(const double *temps, size_t temps_len, double lowest, double width, double *out, size_t out_len, rm_energybasic_error_detail *detail);` |
| `degree_days_from_bins` | `int32_t rm_energybasic_degree_days_from_bins(const double *bin_temps, size_t bin_temps_len, const double *hours, size_t hours_len, double base, int32_t kind, double *out, rm_energybasic_error_detail *detail);` |
| `bin_energy` | `int32_t rm_energybasic_bin_energy(const double *bin_temps, size_t bin_temps_len, const double *hours, size_t hours_len, double ua, double balance, double efficiency, double *out, rm_energybasic_error_detail *detail);` |

## Errors

Every calculation returns an `int32_t` status. Read it as below.

### Status codes and storage rules

Status 0 (`RM_ENERGYBASIC_OK`) means success. Otherwise,
`code = kind + 256 * (position + 1)`, where `position` is the zero-based C argument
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

The library stores no error state and is thread safe. Each call uses caller-owned storage.
A .NET async call or a Java virtual thread that changes its OS thread cannot lose its error:
the status and optional detail are returned to that call. Concurrent calls must use separate
writable buffers and one detail struct for each call in progress.

### Error detail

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

The library has two real types: `double` (`f64`) and `float` (`f32`). A function with no suffix uses `double`. A function with the suffix `_f32` uses `float`.

### Calls and data

Use `rm_energybasic_<function>` for f64 (`double`) and append `_f32` for f32 (`float`).
Arguments follow the Rust function order, with slices expanded to a pointer and a `size_t`
length, followed by `out`, then `detail`. Every calculation returns an `int32_t` status.
Degree-day regression and variable-base fit use separate output pointers in the order shown below.
The three metadata functions described below have no `out` or `detail` argument.

`rm_energybasic_two_node` is an input struct passed by pointer, with five `double` fields
in order: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` (capacities, then conductances).
`rm_energybasic_two_node_f32` uses the same order with `float` fields.
`rm_energybasic_fit_result` is an output struct passed by pointer, with three `double` fields
in order: `c`, `n`, `r_squared`; `rm_energybasic_fit_result_f32` uses `float` fields.

The caller must keep one consistent set of units; no unit is checked or converted.
Degree days use one temperature scale throughout. RC models need consistent energy,
temperature and time units. Infiltration coefficients must match the caller's units;
flow is volume per second and air changes are per hour. Stack temperatures are absolute.


The appended exports also provide single/double triangle heating/cooling degree days
(`t_min, t_max, [t_min_next,] base`), Hitchin heating/cooling monthly degree days
(`t_mean, base, k, days`), `ach_from_decay(c0, c1, c_out, dt)` and
`ach_from_constant_injection(rate, conc, c_out, volume)`.

`degree_day_regression(t_mean, t_len, energy, e_len, base, kind, out, detail)`
writes three values `[intercept, slope, r_squared]`.
`variable_base_fit(t_mean, t_len, energy, e_len, kind, base_lo, base_hi, steps, out, detail)`
writes four values `[base, intercept, slope, r_squared]`; `steps` is `size_t`.
`ach_from_decay_series(times, t_len, conc, c_len, c_out, out, detail)` writes one value.
Each slice has its own length, so mismatches reach core validation.
`degree_days_hitchin_months(months, n, base, k, kind, out, detail)` reads `n`
adjacent `[t_mean, days]` pairs and writes one sum. Each has an `_f32` twin.
These functions retain the core units, validation and operation order.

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

An unknown selector code returns `invalid_input` at the `kind` or `method` argument.


## Accuracy

The repository has a validation report of 32 functions in `f64` and `f32`. Each result was compared with a high-precision reference value. The largest error in the report is 3.389 units of `eps * scale`. The bound is 16 units. The C library returns the same bits as the Rust library. The full report is at https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json

These bounds measure numerical error. They do not measure agreement with measured building performance.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

### Unreleased

- New: the C library, in this repository only. It is in no package registry. Build it from a checkout, as [Install](#install) shows.
- It has all 60 calculation functions for `double` and `float`, the header `ricemath_energybasic.h` and the error detail struct.

## Help

To report a fault or to ask a question, open an issue: https://github.com/ricemath/ricemath-energy-basic/issues

## Technical notes

The notes below are for people who maintain the library.


### Example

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

The series buffer lengths count scalar entries, except `two_node_simulate`, whose output
length counts `[air, mass]` pairs. Leakage lengths count triples `[z, c, n]`.
RC1 series and stack flows retain core partial buffer writes on arithmetic failure;
scalar `inflow` is written only on success. `temperature_bins` adds to existing hours.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
