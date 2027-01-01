# ricemath-energy-basic for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

## Use the functions

The module `ricemath_energybasic` (`fortran/src/ricemath_energybasic.f90`) wraps the C library.
Each routine takes plain numbers, writes its result, and ends with `status`. A `status` of 0 is
success. Any other value is an error code; read it with `error_kind` and `error_kind_name`.

```fortran
program demo
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: hdd
  integer :: status
  call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, hdd, status)
  if (status /= 0) stop 1
  print *, hdd
end program demo
```

Build and run the module, the test and the example with `bash fortran/test/run.sh` from the
repository root, after `cargo build --release -p ricemath-energy-basic-capi`.

Every routine has a form for single precision with the suffix `_f32`, for example `hdd_mean_f32`.

## Functions

Each section below has one routine of the module `ricemath_energybasic`. The names are the names of the C library without the prefix `rm_energybasic_`. Each routine takes plain numbers and ends with `status`; a `status` of 0 is success. The units are your choice, but they must agree. The library does not convert units.

A routine that writes a list of `n` numbers (`rc_network_steady`, `rc_network_time_constants`, `rc_network_step_exact` and `rc_network_step_cn`) declares `out` as one number. Give the first element `out(1)` of an array of `n` numbers.

### `hdd_mean`

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

- **Call:** `call hdd_mean(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.
- **Example:** the page test builds this program and runs it. The block after it is its output.

```fortran
program hdd_mean_example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: out
  integer :: status

  call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, out, status)
  if (status == 0) print '(a,f8.4)', 'hdd_mean ', out
end program hdd_mean_example
```

```text
hdd_mean   2.0000
```

### `cdd_mean`

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

- **Call:** `call cdd_mean(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `hdd_met_office`

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

- **Call:** `call hdd_met_office(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `cdd_met_office`

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

- **Call:** `call cdd_met_office(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `hdd_single_sine`

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

- **Call:** `call hdd_single_sine(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `cdd_single_sine`

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

- **Call:** `call cdd_single_sine(t_min, t_max, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `hdd_double_sine`

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

- **Call:** `call hdd_double_sine(t_min, t_max, t_min_next, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `t_min_next` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `cdd_double_sine`

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

- **Call:** `call cdd_double_sine(t_min, t_max, t_min_next, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_min` | `real(c_double)` | in |
| `t_max` | `real(c_double)` | in |
| `t_min_next` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
- **Result:** Degree days, in the unit of the inputs. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `hdd_hourly`

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

- **Call:** `call hdd_hourly(temps, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `temps` | `real(c_double)(:)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `cdd_hourly`

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

- **Call:** `call cdd_hourly(temps, base, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `temps` | `real(c_double)(:)` | in |
| `base` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
- **Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `degree_day_sum`

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.

- **Call:** `call degree_day_sum(days, base, kind, method, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `days` | `real(c_double)(:)` | in |
| `base` | `real(c_double)` | in |
| `kind` | `integer` | in |
| `method` | `integer` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
- **Result:** The sum of the degree days of all days, in the unit of the inputs. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `hdd_monthly_erbs`

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

- **Call:** `call hdd_monthly_erbs(t_mean, sigma, base, days, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_mean` | `real(c_double)` | in |
| `sigma` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `days` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_mean` (mean temperature of the month, finite), `sigma` (spread of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
- **Result:** Degree days for the whole month, in the unit of the temperatures. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `cdd_monthly_erbs`

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

- **Call:** `call cdd_monthly_erbs(t_mean, sigma, base, days, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_mean` | `real(c_double)` | in |
| `sigma` | `real(c_double)` | in |
| `base` | `real(c_double)` | in |
| `days` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_mean` (mean temperature of the month, finite), `sigma` (spread of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
- **Result:** Degree days for the whole month, in the unit of the temperatures. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `balance_point`

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.

- **Call:** `call balance_point(t_set, gains, ua, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `t_set` | `real(c_double)` | in |
| `gains` | `real(c_double)` | in |
| `ua` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
- **Result:** The balance point, in the temperature unit of `t_set`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `degree_day_energy`

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.

- **Call:** `call degree_day_energy(ua, degree_days, efficiency, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `ua` | `real(c_double)` | in |
| `degree_days` | `real(c_double)` | in |
| `efficiency` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
- **Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin). The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `ua_from_energy`

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.

- **Call:** `call ua_from_energy(energy, degree_days, efficiency, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `energy` | `real(c_double)` | in |
| `degree_days` | `real(c_double)` | in |
| `efficiency` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
- **Result:** The heat loss coefficient. Wh and kelvin days give W/K. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `stack_pressure`

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.

- **Call:** `call stack_pressure(rho_out, g, height, t_in, t_out, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `rho_out` | `real(c_double)` | in |
| `g` | `real(c_double)` | in |
| `height` | `real(c_double)` | in |
| `t_in` | `real(c_double)` | in |
| `t_out` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
- **Result:** A pressure difference, in pascals when you use the units above. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `wind_pressure`

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.

- **Call:** `call wind_pressure(rho, cp, speed, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `rho` | `real(c_double)` | in |
| `cp` | `real(c_double)` | in |
| `speed` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
- **Result:** A pressure difference, in pascals when you use the units above. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `power_law_flow`

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.

- **Call:** `call power_law_flow(c, n, dp, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `c` | `real(c_double)` | in |
| `n` | `real(c_double)` | in |
| `dp` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
- **Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `leakage_area`

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.

- **Call:** `call leakage_area(c, n, dp_ref, rho, cd, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `c` | `real(c_double)` | in |
| `n` | `real(c_double)` | in |
| `dp_ref` | `real(c_double)` | in |
| `rho` | `real(c_double)` | in |
| `cd` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
- **Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `superpose_flows`

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.

- **Call:** `call superpose_flows(q_stack, q_wind, n, b, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `q_stack` | `real(c_double)` | in |
| `q_wind` | `real(c_double)` | in |
| `n` | `real(c_double)` | in |
| `b` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
- **Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `sherman_grimsrud_flow`

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.

- **Call:** `call sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `ela` | `real(c_double)` | in |
| `dt` | `real(c_double)` | in |
| `wind` | `real(c_double)` | in |
| `c_stack` | `real(c_double)` | in |
| `c_wind` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
- **Result:** An air flow, in the flow unit of your coefficients. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `enhanced_flow`

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.

- **Call:** `call enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `c` | `real(c_double)` | in |
| `n` | `real(c_double)` | in |
| `dt` | `real(c_double)` | in |
| `wind` | `real(c_double)` | in |
| `c_stack` | `real(c_double)` | in |
| `c_wind` | `real(c_double)` | in |
| `shelter` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
- **Result:** An air flow, in the flow unit of `c`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `air_changes_per_hour`

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.

- **Call:** `call air_changes_per_hour(flow, volume, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `flow` | `real(c_double)` | in |
| `volume` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
- **Result:** Air changes per hour. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.
- **Example:** the page test builds this program and runs it. The block after it is its output.

```fortran
program air_changes_per_hour_example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: out
  integer :: status

  call air_changes_per_hour(0.05_c_double, 300.0_c_double, out, status)
  if (status == 0) print '(a,f8.4)', 'air_changes_per_hour ', out
end program air_changes_per_hour_example
```

```text
air_changes_per_hour   0.6000
```

### `power_law_fit`

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.

- **Call:** `call power_law_fit(dp, q, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `dp` | `real(c_double)(:)` | in |
| `q` | `real(c_double)(:)` | in |
| `out` | `type(fit_result)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `dp` (pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (flows in the same order, same length, all finite and greater than 0).
- **Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit). The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `rc1_time_constant`

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.

- **Call:** `call rc1_time_constant(r, c, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `r` | `real(c_double)` | in |
| `c` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
- **Result:** A time, in seconds when you use the units above. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Read the code with `error_kind` and `error_kind_name`.

### `rc1_steady`

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.

- **Call:** `call rc1_steady(r, t_out, q, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `r` | `real(c_double)` | in |
| `t_out` | `real(c_double)` | in |
| `q` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
- **Result:** A temperature, in the unit of `t_out`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold. Read the code with `error_kind` and `error_kind_name`.
- **Example:** the page test builds this program and runs it. The block after it is its output.

```fortran
program rc1_steady_example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: out
  integer :: status

  call rc1_steady(0.01_c_double, 0.0_c_double, 500.0_c_double, out, status)
  if (status == 0) print '(a,f8.4)', 'rc1_steady ', out
end program rc1_steady_example
```

```text
rc1_steady   5.0000
```

### `rc1_step`

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.

- **Call:** `call rc1_step(r, c, dt, t0, t_out, q, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `r` | `real(c_double)` | in |
| `c` | `real(c_double)` | in |
| `dt` | `real(c_double)` | in |
| `t0` | `real(c_double)` | in |
| `t_out` | `real(c_double)` | in |
| `q` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
- **Result:** The temperature at the end of the step, in the unit of `t0`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `rc1_heat_for_setpoint`

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.

- **Call:** `call rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `r` | `real(c_double)` | in |
| `c` | `real(c_double)` | in |
| `dt` | `real(c_double)` | in |
| `t0` | `real(c_double)` | in |
| `t_out` | `real(c_double)` | in |
| `t_set` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
- **Result:** A constant heat input, for example in W. A negative value means cooling. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Read the code with `error_kind` and `error_kind_name`.

### `two_node_steady`

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.

- **Call:** `call two_node_steady(net, t_out, q_air, q_mass, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `net` | `type(two_node)` | in |
| `t_out` | `real(c_double)` | in |
| `q_air` | `real(c_double)` | in |
| `q_mass` | `real(c_double)` | in |
| `out` | `real(c_double)(2)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
- **Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `two_node_time_constants`

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.

- **Call:** `call two_node_time_constants(net, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `net` | `type(two_node)` | in |
| `out` | `real(c_double)(2)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `net` (the `TwoNode` value, all fields finite).
- **Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `two_node_step`

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.

- **Call:** `call two_node_step(net, dt, state, t_out, q_air, q_mass, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `net` | `type(two_node)` | in |
| `dt` | `real(c_double)` | in |
| `state` | `real(c_double)(2)` | in |
| `t_out` | `real(c_double)` | in |
| `q_air` | `real(c_double)` | in |
| `q_mass` | `real(c_double)` | in |
| `out` | `real(c_double)(2)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
- **Result:** A pair `[air, mass]` of temperatures at the end of the step. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite. Read the code with `error_kind` and `error_kind_name`.

### `rc_network_steady`

**In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.

- **Call:** `call rc_network_steady(n, capacitance, g_out, g, t_out, heat, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `n` | `integer` | in |
| `capacitance` | `real(c_double)(:)` | in |
| `g_out` | `real(c_double)(:)` | in |
| `g` | `real(c_double)(:)` | in |
| `t_out` | `real(c_double)` | in |
| `heat` | `real(c_double)(:)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node).
- **Result:** `out` holds the steady temperature of each node in deg C. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `n` is 0 or above 8, an input is not finite, a conductance or capacitance is negative, or no steady state exists (No Value). Read the code with `error_kind` and `error_kind_name`.
- **Example:** the page test builds this program and runs it. The block after it is its output.

```fortran
program rc_network_steady_example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: capacitance(2) = [1.0e6_c_double, 2.0e6_c_double]
  real(c_double) :: g_out(2) = [10.0_c_double, 5.0_c_double]
  real(c_double) :: g(4) = [0.0_c_double, 20.0_c_double, 20.0_c_double, 0.0_c_double]
  real(c_double) :: heat(2) = [100.0_c_double, 0.0_c_double]
  real(c_double) :: out(2)
  integer :: status

  call rc_network_steady(2, capacitance, g_out, g, 0.0_c_double, heat, out(1), status)
  if (status == 0) print '(a,2f9.4)', 'rc_network_steady ', out
end program rc_network_steady_example
```

```text
rc_network_steady    7.1429   5.7143
```

### `rc_network_time_constants`

**In plain words:** Gives the time constants of the network: how fast each mode of the network settles.

- **Call:** `call rc_network_time_constants(n, capacitance, g_out, g, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `n` | `integer` | in |
| `capacitance` | `real(c_double)(:)` | in |
| `g_out` | `real(c_double)(:)` | in |
| `g` | `real(c_double)(:)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`.
- **Result:** `out` holds `n` time constants in seconds, from the largest to the smallest. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: Same as `rc_network_steady`. Read the code with `error_kind` and `error_kind_name`.

### `rc_network_step_exact`

**In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.

- **Call:** `call rc_network_step_exact(n, capacitance, g_out, g, dt, state, t_out, heat, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `n` | `integer` | in |
| `capacitance` | `real(c_double)(:)` | in |
| `g_out` | `real(c_double)(:)` | in |
| `g` | `real(c_double)(:)` | in |
| `dt` | `real(c_double)` | in |
| `state` | `real(c_double)(:)` | in |
| `t_out` | `real(c_double)` | in |
| `heat` | `real(c_double)(:)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node).
- **Result:** `out` holds the node temperatures after `dt`, in deg C. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `dt` is negative, or as for `rc_network_steady`. Read the code with `error_kind` and `error_kind_name`.

### `rc_network_step_cn`

**In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.

- **Call:** `call rc_network_step_cn(n, capacitance, g_out, g, dt, state, t_out, heat, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `n` | `integer` | in |
| `capacitance` | `real(c_double)(:)` | in |
| `g_out` | `real(c_double)(:)` | in |
| `g` | `real(c_double)(:)` | in |
| `dt` | `real(c_double)` | in |
| `state` | `real(c_double)(:)` | in |
| `t_out` | `real(c_double)` | in |
| `heat` | `real(c_double)(:)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** The same as `rc_network_step_exact`.
- **Result:** `out` holds the node temperatures after `dt`, in deg C. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: Same as `rc_network_step_exact`. Read the code with `error_kind` and `error_kind_name`.

### `iso13790_5r1c_step_exact`

**In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.

- **Call:** `call iso13790_5r1c_step_exact(building, dt, mass, input, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `building` | `type(five_r_one_c)` | in |
| `dt` | `real(c_double)` | in |
| `mass` | `real(c_double)` | in |
| `input` | `type(five_r_one_c_input)` | in |
| `out` | `type(five_r_one_c_state)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W).
- **Result:** A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: `dt` is negative, a conductance or the capacity is not positive, or an input is not finite. Read the code with `error_kind` and `error_kind_name`.

### `iso13790_5r1c_step_cn`

**In plain words:** The same step with the Crank-Nicolson method.

- **Call:** `call iso13790_5r1c_step_cn(building, dt, mass, input, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `building` | `type(five_r_one_c)` | in |
| `dt` | `real(c_double)` | in |
| `mass` | `real(c_double)` | in |
| `input` | `type(five_r_one_c_input)` | in |
| `out` | `type(five_r_one_c_state)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** The same as `iso13790_5r1c_step_exact`.
- **Result:** The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: Same as `iso13790_5r1c_step_exact`. Read the code with `error_kind` and `error_kind_name`.

### `iso13790_5r1c_demand_cn`

**In plain words:** Gives the heat power that keeps the air at a set temperature over one step.

- **Call:** `call iso13790_5r1c_demand_cn(building, dt, mass, input, set_air, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `building` | `type(five_r_one_c)` | in |
| `dt` | `real(c_double)` | in |
| `mass` | `real(c_double)` | in |
| `input` | `type(five_r_one_c_input)` | in |
| `set_air` | `real(c_double)` | in |
| `out` | `real(c_double)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C).
- **Result:** The power in W. A positive value is heating. A negative value is cooling. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: Same as `iso13790_5r1c_step_exact`. Read the code with `error_kind` and `error_kind_name`.

### `iso13790_gain_split`

**In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.

- **Call:** `call iso13790_gain_split(phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface, out, status)`. The form for single precision has the suffix `_f32` and uses `real(c_float)` in place of `real(c_double)`.
- **Arguments:**

| Name | Type | Direction |
|---|---|---|
| `phi_int` | `real(c_double)` | in |
| `phi_sol` | `real(c_double)` | in |
| `air_fraction` | `real(c_double)` | in |
| `a_m` | `real(c_double)` | in |
| `a_t` | `real(c_double)` | in |
| `h_w` | `real(c_double)` | in |
| `h_surface` | `real(c_double)` | in |
| `out` | `real(c_double)(3)` | out |
| `status` | `integer` | out |

- **Inputs, with units and limits:** `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them.
- **Result:** `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node. The last argument `status` is 0 on success.
- **Errors:** `status` is not 0 when this happens: An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not positive, `a_m` is more than `a_t`, `h_w` is negative or `h_surface` is not positive. The call gives a status other than 0 and names the first bad input. Read the code with `error_kind` and `error_kind_name`.
- **Example:** the page test builds this program and runs it. The block after it is its output.

```fortran
program iso13790_gain_split_example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: out(3)
  integer :: status

  call iso13790_gain_split(1000.0_c_double, 0.0_c_double, 0.25_c_double, 100.0_c_double, &
                           500.0_c_double, 0.0_c_double, 8.0_c_double, out, status)
  if (status == 0) print '(a,3f9.3)', 'iso13790_gain_split ', out
end program iso13790_gain_split_example
```

```text
iso13790_gain_split   250.000  600.000  150.000
```


Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel, balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate, heating_energy_year, heating_energy_from_degree_days

The batch functions are in the Rust library only. The names that end in `_u` and `_propagate` have no routine of their own. The module `ricemath_energybasic_uncertain` gives the same result under the plain name: call the plain name with inputs that have a deviation, as the next section shows.

## Numbers with a measured deviation

The module `ricemath_energybasic_uncertain` (`fortran/src/ricemath_energybasic_uncertain.f90`, made
by `tools/gen_fortran_uncertain.py`) adds a second form to the same names. The plain calls above do
not change: the same calls give the same results, the same errors and the same bits.

The second form takes one `measured` number (a value and a `std_dev`) for each input, in the order
of the plain call, and gives a `measured_result` in place of the plain output.

```fortran
use ricemath_energybasic_uncertain
type(measured_result) :: r
real(c_double) :: plain
call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, plain, status)
call hdd_mean(measured(5.0_c_double, 0.1_c_double), measured(15.0_c_double, 0.1_c_double), &
              measured(12.0_c_double, 0.1_c_double), r, status)
! r%value equals plain; r%std_dev is the standard deviation of the result;
! r%gradient(i) is the partial derivative for input i.
```

- An optional last argument `corr` is the n by n correlation matrix of the inputs. When you leave
  it out, the inputs are independent.
- An optional argument `field` receives the name of the input that caused an error, for example
  `std_dev` when a deviation is negative, infinite or not a number.
- `r%note_kind` is 0 (no note), 1 (`near_limit`: the value is valid, but the interval of two
  standard deviations of the input at position `r%note_input` leaves its range) or 2
  (unavailable: the value and `std_dev` are NaN). `note_text(r%note)` gives the text of the note.
  A call that sets a note still has `status` 0.
- A function with more than one output (`iso13790_gain_split`) takes an array of `measured_result`.

## Release notes

Newest first. The Fortran module wraps the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md) for the full list.

- This page now has a section for each routine of the module, with its call, inputs, result and errors.

## Help

Ask a question or report a problem on the issues page: https://github.com/ricemath/ricemath-energy-basic/issues

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Yearly heating summaries

`call heating_energy_from_degree_days(degree_days_year, ua, efficiency, out, status)`
returns a `type(heating_degree_days)` with `heat_kwh` and `energy_kwh`.
Degree days are nonnegative K d, `ua` is positive W/K, and efficiency is positive.

`call heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency, out, status)`
returns a `type(heating_year)`. Give twelve monthly means and twelve positive daily
standard deviations in the same temperature unit, a logical leap-year flag, a finite set
temperature, finite gains in W, positive `ua` in W/K and positive efficiency.
The result holds `base_temperature`, `degree_days(12)`, `degree_days_year`,
`energy_kwh_months(12)`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.
Both calls use `real(c_double)` and return status 0 on success; use `error_kind(status)`
on failure. The replay in `test/heating.f90` checks the generated whole-task reference data.
