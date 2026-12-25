# ricemath-energy-basic for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

This package does the small sums that a building energy study needs, from R. It gives degree
days, degree-day energy, air infiltration, a blower-door fit and simple thermal models.

## Install

You need R 4.1 or later, a C compiler, git and Rust (cargo). These steps are for Linux.

```sh
git clone https://github.com/ricemath/ricemath-energy-basic.git
cd ricemath-energy-basic
cargo build --release -p ricemath-energy-basic-capi
export RICEMATH_ENERGY_BASIC_INCLUDE="$PWD/capi/include"
export RICEMATH_ENERGY_BASIC_STATICLIB="$PWD/target/release/libricemath_energy_basic_capi.a"
R CMD INSTALL r
```

## Example

```r
library(ricemath.energybasic)

# Heating degree days of one day, then of three days.
print(hdd_mean(2, 12, 15.5))
days <- matrix(c(2, 12, 5, 16, -1, 7), ncol = 2, byrow = TRUE)
print(degree_day_sum(days, 15.5, "heating", "mean"))

# The highest temperature cannot be below the lowest one.
problem <- tryCatch(hdd_mean(12, 2, 15.5), energybasic_error = function(e) e)
cat(conditionMessage(problem), "\n")
```

The output is:

<!-- expected output of r/examples/example.R -->
```text
[1] 8.5
[1] 26
invalid_input (t_max): must be at least t_min 
```

## Uncertain inputs

Plain calls do not change. A call with numbers gives numbers, as in the example above. This part is
for the case where you know how far an input can be wrong.

An uncertain input is an object of the S3 class `"uncertain"`. The package looks for the
functions `nominal(x)` and `std_dev(x)` in your session, and for `correlation(x, y)` if you
define it. The package adds no new dependency. Pass the object in the same place and in the same
argument order as a number. Two results that come from one input are linked, so their difference
has the combined deviation and not that of independent values.

Plain and uncertain calls side by side:

```r
plain <- hdd_met_office(5, 20, 15.5)          # a number
measured <- hdd_met_office(outside, 20, 15.5) # an uncertain value, with outside = 5 plus or minus 0.5
std_dev(measured)                             # the deviation of the result
nominal(measured) == plain                    # TRUE
```

- A deviation of 0 adds no deviation to the result. A temperature deviation is a difference in degrees.
- When an input is within two standard deviations of a limit or of a switch in a formula, the call
  gives the result and a warning of class `near_limit`. The result is valid.
- When the deviation is not available at a formula seam, the call stops with an error of class
  `energybasic_unavailable`.
- An input outside its range raises `energybasic_error`, and the error names the input.
- Give one uncertain value per input. A list of uncertain values is not accepted: call once for each.

## Read an error

A function stops with an R error when the library rejects an input. Your R session goes on.
Catch the error with `tryCatch(..., energybasic_error = function(e) e)`. The error has these parts:

- `kind`: `invalid_input` (correct the input) or `no_value` (there is no finite result).
- `field`: the name of the input, for example `t_max`. It can be `NA`.
- `reason`: a short text.
- `status`: the number of the C library.

R itself also stops you, with a plain error, when an input is not a number.

## Inputs and results

- Each function also has a single precision form. Its name ends in `_f32`.
- `kind` is `"heating"` or `"cooling"`. `method` is `"mean"`, `"met_office"` or `"single_sine"`.
- Some lists have a fixed shape. `days` and `months` are matrices with 2 columns, and `leaks`
  is a matrix with 3 columns.
- `net` is a named list or vector with `c_air` and `c_mass` (heat capacities) and `g_air_out`, `g_air_mass` and `g_mass_out` (heat flow per degree).
- `energybasic_version()` gives the version of the C library.

## Functions

### hdd_mean

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### cdd_mean

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### hdd_met_office

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### cdd_met_office

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

### hdd_single_sine

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

### cdd_single_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

### hdd_double_sine

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs.

**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

### cdd_double_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs.

**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

### hdd_hourly

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.

**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.

**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

### cdd_hourly

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.

**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.

**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

### degree_day_sum

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.

**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.

**Result:** The sum of the degree days of all days, in the unit of the inputs.

**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.

### hdd_monthly_erbs

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.

**Result:** Degree days for the whole month, in the unit of the temperatures.

**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

### cdd_monthly_erbs

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.

**Result:** Degree days for the whole month, in the unit of the temperatures.

**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

### balance_point

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.

**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).

**Result:** The balance point, in the temperature unit of `t_set`.

**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.

### degree_day_energy

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.

**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).

**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).

**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.

### ua_from_energy

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.

**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).

**Result:** The heat loss coefficient. Wh and kelvin days give W/K.

**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.

### stack_pressure

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.

**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).

**Result:** A pressure difference, in pascals when you use the units above.

**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.

### wind_pressure

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.

**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).

**Result:** A pressure difference, in pascals when you use the units above.

**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.

### power_law_flow

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).

**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.

**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.

### leakage_area

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).

**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.

**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.

### superpose_flows

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.

**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).

**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.

**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.

### sherman_grimsrud_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.

**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.

**Result:** An air flow, in the flow unit of your coefficients.

**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.

### enhanced_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.

**Result:** An air flow, in the flow unit of `c`.

**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.

### air_changes_per_hour

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.

**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).

**Result:** Air changes per hour.

**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.

### power_law_fit

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.

**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).

**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).

**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.

### rc1_time_constant

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).

**Result:** A time, in seconds when you use the units above.

**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.

### rc1_steady

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).

**Result:** A temperature, in the unit of `t_out`.

**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.

### rc1_step

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.

**Result:** The temperature at the end of the step, in the unit of `t0`.

**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.

### rc1_heat_for_setpoint

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.

**Result:** A constant heat input, for example in W. A negative value means cooling.

**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.

### two_node_steady

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.

**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.

**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.

**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### two_node_time_constants

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.

**Inputs:** `net` (the `TwoNode` value, all fields finite).

**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.

**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### two_node_step

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.

**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.

**Result:** A pair `[air, mass]` of temperatures at the end of the step.

**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.

### temperature_bins

**In plain words:** Counts hours of hourly temperatures into equal bins of temperature. Use it to turn a year of hourly data into a short table for the bin method.

**Inputs:** `temps` (hourly temperatures), `lowest` (lower edge of the first bin) and `width` (bin width, above 0), all in the same temperature unit. `out` holds the hours of each bin and its length is the number of bins. Hours that already stand in `out` are kept and added to.

**Result:** One hour is added to a bin for each temperature. A temperature below the first bin or above the last one goes into the end bin. The result is in `out`, in hours.

**It fails when:** A temperature or `lowest` is not finite, `width` is not above 0, or a count in `out` is not finite or is negative. An interior edge that overflows gives No Value. `out` is not changed after an error.

**Example:** temperatures -1, 1 and 9 with `lowest` 0 and `width` 1 fill two bins: `out` is 1 and 2 hours (test: `bins.tsv`, 50 rows).

### degree_days_from_bins

**In plain words:** Gives the degree days of a period from a table of bin temperatures and the hours of each bin. It is the bin method for degree days.

**Inputs:** `bin_temps` (one temperature for each bin), `hours` (hours in each bin, 0 or more, the same length), `base` (base temperature) and `kind` (0 heating, 1 cooling).

**Result:** Degree days, in the unit of the temperatures: the sum of hours times the distance from the base, divided by 24.

**It fails when:** A list is empty or the lists differ in length, a value is not finite, or an hour count is negative. An overflow gives No Value.

**Example:** one bin of 10 degrees for 24 hours with base 18 gives 8 heating degree days (test: `bins.tsv`, 46 rows).

### bin_energy

**In plain words:** Gives the heating energy of a building from a table of bin temperatures and hours. Use it for the bin method of a yearly estimate.

**Inputs:** `bin_temps` and `hours` as above, `ua` (heat loss in W/K, 0 or more), `balance` (balance temperature) and `efficiency` (above 0, for example 0.85).

**Result:** Energy in watt hours, when `hours` is in hours and `ua` in W/K: the sum of hours times `ua` times the drop below `balance`, divided by `efficiency`.

**It fails when:** A list is empty or the lists differ in length, a value is not finite, `ua` or an hour count is negative, or `efficiency` is not above 0. An overflow gives No Value.

**Example:** 10 degrees for 24 hours, `ua` 2, `balance` 18 and `efficiency` 0.5 give 768 (test: `bins.tsv`, 53 rows).

### ach_from_decay_series

**In plain words:** Finds the air changes per hour of a room from a series of tracer gas readings that fall with time. It fits a straight line to the logarithm of the readings.

**Inputs:** `times` (hours, rising), `conc` (concentration at each time, same unit as `c_out`, same length as `times`) and `c_out` (outdoor concentration).

**Result:** Air changes per hour (1/h).

**It fails when:** A list has fewer than 2 values, the lists differ in length, a value is not finite, times do not rise, or a reading is not above `c_out`.

**Example:** times 0 and 0.3125 hours, readings 1600 and 1572.2020299400745 ppm and `c_out` 400 give 0.075 air changes per hour (test: `tracer_gas.tsv`, 17 rows).

### degree_day_regression

**In plain words:** Fits a straight line of energy against degree days for one base temperature. The slope is the heat loss for each degree day.

**Inputs:** `t_mean` (mean temperature of each period), `energy` (energy of each period, same length), `base` (base temperature) and `kind` (0 heating, 1 cooling).

**Result:** Three numbers: `intercept` (energy with no degree days), `slope` (energy for each degree day) and `r_squared` (fit, 0 to 1).

**It fails when:** A list has fewer than 2 values or the lists differ in length, a value is not finite, or all degree days are equal (No Value).

**Example:** `t_mean` 5, 10, 20, `energy` 23, 13, 3 and base 15 give intercept 3, slope 2 and r squared 1 (test: `variable_base.tsv`, 74 rows).

### variable_base_fit

**In plain words:** Searches the base temperature that fits the energy data best. It tries `steps` bases from `base_lo` to `base_hi`.

**Inputs:** `t_mean`, `energy` and `kind` as above, `base_lo` and `base_hi` (the search range, `base_lo` below `base_hi`) and `steps` (2 or more).

**Result:** Four numbers: the best `base`, then `intercept`, `slope` and `r_squared` at that base.

**It fails when:** An input is not finite, the range is empty, `steps` is below 2, or no base gives a fit (No Value).

**Example:** `t_mean` 0, 5, 10, 14, 18, 22 and `energy` 33, 23, 13, 5, 3, 3 with the range 5 to 25 in 20 steps give a base near 18 and r squared above 0.9 (test: `variable_base.tsv`).

### neutral_level

**In plain words:** Finds the height of the neutral level of a building: the height where the air pressure inside equals the pressure outside. Below it air flows in. Above it air flows out (or the other way round when it is warmer outside).

**Inputs:** `leaks` (a table of records of three numbers: height `z` in metres, flow coefficient `c`, and flow exponent `n` between 0.5 and 1), `rho_out` (outdoor air density, kg/m3), `g` (gravity, m/s2), `t_in` and `t_out` (temperatures in kelvin).

**Result:** The height of the neutral level in metres, in `out`.

**It fails when:** A leak record, `rho_out`, `g` or a temperature is not allowed or not finite, `n` is outside its range, or `c` is negative. When no neutral level exists, the call gives No Value.

**Example:** `rho_out` 1.2, `g` 9.81, `t_in` 300, `t_out` 280 and two leaks at -3 m (c 0.01, n 0.5) and -1 m (c 0.02, n 0.6) give a level of -1.4680 m (test: `neutral_level.tsv`).

### stack_flows

**In plain words:** Gives the air flow through each leak of a building when only the stack effect (the difference of temperature) drives the air. It also gives the total inflow.

**Inputs:** The same inputs as `neutral_level`, and `out` (a table with one place for each leak).

**Result:** `out` holds the flow of each leak in m3/s (positive means in) and the separate result `inflow` is the total of the flows that go in, in m3/s.

**It fails when:** Same as `neutral_level`. The length of `out` must be the number of leaks.

**Example:** the leaks of the example above, with `t_in` 280 and `t_out` 300 and a third leak at 1 m, give an inflow of 0.03069 m3/s (test: `neutral_level.tsv`).

### rc1_simulate

**In plain words:** Runs a one-node model (one resistance, one heat store) over a series of steps and gives the temperature after each step.

**Inputs:** `r` (K/W), `c` (J/K), `dt` (s), `t0` (the start temperature, deg C), `t_out` (a table of outdoor temperatures, deg C, one per step), `q` (a table of heat inputs in W, one per step) and `out` (a table with one place for each step).

**Result:** `out` holds the temperature after each step in deg C.

**It fails when:** An input is not finite, `r`, `c` or `dt` is not positive, the tables have different lengths, or `out` is too short.

**Example:** `r` 0.002, `c` 200000, `dt` 60, `t0` -5, one step with `t_out` 10 and `q` 110 gives -2.8800 deg C (test: `rc1_series.tsv`).

### rc1_heat_for_setpoints

**In plain words:** Gives the heat power that is needed in each step to reach a set temperature at the end of the step.

**Inputs:** `r`, `c`, `dt` and `t0` as for `rc1_simulate`, `t_out` (a table, deg C), `t_set` (a table of set temperatures, deg C) and `out` (a table with one place for each step).

**Result:** `out` holds the power of each step in W. Negative means cooling.

**It fails when:** Same as `rc1_simulate`.

**Example:** The values of the example above with `t_set` -3 give -320.84 W for the step (test: `rc1_series.tsv`).

### two_node_simulate

**In plain words:** Runs a model with an air node and a mass node over a series of steps.

**Inputs:** `net` (a record of five numbers: `c_air` and `c_mass` in J/K, `g_air_out`, `g_air_mass` and `g_mass_out` in W/K), `dt` (s), `state` (the air and mass temperatures at the start, deg C), `t_out`, `q_air` and `q_mass` (tables with one value for each step, deg C and W) and `out` (a table of pairs, air then mass, one pair for each step).

**Result:** `out` holds the air and mass temperature after each step in deg C.

**It fails when:** An input is not finite, `dt` is negative, the tables differ in length, or the network has no path to the outside (No Value).

**Example:** `c_air` 1000000, `c_mass` 10000000, `g_air_out` 100, `g_air_mass` 500, `g_mass_out` 0, `dt` 0.1, `state` 20 and -5, `t_out` -4, no heat gives an air temperature of 19.99851 deg C (test: `rc2_series.tsv`).

### degree_days_hitchin_months

**In plain words:** Adds up the degree days of many months with the Hitchin method. The method gives the degree days of one month from the mean temperature of the month.

**Inputs:** `months` (a table of pairs: the mean temperature in deg C and the number of days), `base` (deg C), `k` (the spread of the day temperatures, in K, above 0) and `kind` (0 heating, 1 cooling).

**Result:** The total degree days in K days.

**It fails when:** An input is not finite, `k` is not above 0, or a month has no days.

**Example:** One month with a mean of -60 deg C, 28 days, base 0 and `k` 0.2 gives 1680.01 K days (test: `hitchin.tsv`).

### cdd_single_sine_horizontal

**In plain words:** Counts cooling degree days, and treats temperatures above `upper` as equal to `upper`.

**Inputs:** `t_min`, `t_max`, `base` and `upper`. All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_single_sine_vertical

**In plain words:** Counts cooling degree days, and counts nothing while the temperature is above `upper`.

**Inputs:** `t_min`, `t_max`, `base` and `upper`. All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_double_sine_horizontal

**In plain words:** Like `cdd_single_sine_horizontal`, with the lowest temperature of the next day too.

**Inputs:** `t_min`, `t_max`, `t_min_next`, `base` and `upper`. All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_double_sine_vertical

**In plain words:** Like `cdd_single_sine_vertical`, with the lowest temperature of the next day too.

**Inputs:** `t_min`, `t_max`, `t_min_next`, `base` and `upper`. All temperatures are in one temperature unit.

**Result:** Degree days.

### hdd_single_triangle

**In plain words:** Counts the heating degree days of one day when the temperature goes up and down in straight lines.

**Inputs:** `t_min`, `t_max` and `base`. All temperatures are in one temperature unit.

**Result:** Degree days.

### hdd_double_triangle

**In plain words:** Like `hdd_single_triangle`, but the second half of the day ends at the lowest temperature of the next day.

**Inputs:** `t_min`, `t_max`, `t_min_next` and `base`. All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_single_triangle

**In plain words:** Counts the cooling degree days of one day when the temperature goes up and down in straight lines.

**Inputs:** `t_min`, `t_max` and `base`. All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_double_triangle

**In plain words:** Like `cdd_single_triangle`, but the second half of the day ends at the lowest temperature of the next day.

**Inputs:** `t_min`, `t_max`, `t_min_next` and `base`. All temperatures are in one temperature unit.

**Result:** Degree days.

### ach_from_decay

**In plain words:** Gives the air change rate from the fall of a tracer gas.

**Inputs:** `c0` and `c1` (first and last concentration), `c_out` (outside concentration) and `dt` (time between them).

**Result:** Air changes for each time unit.

### ach_from_constant_injection

**In plain words:** Gives the air change rate when tracer gas goes in at a constant rate.

**Inputs:** `rate` (gas volume for each time unit), `conc` and `c_out` (volume fractions) and `volume` of the room.

**Result:** Air changes for each time unit.

### hdd_monthly_hitchin

**In plain words:** Estimates the heating degree days of a month from its mean temperature, by the Hitchin formula.

**Inputs:** `t_mean`, `base`, `k` (spread factor of the formula, per degree) and `days` (days in the month). All temperatures are in one temperature unit.

**Result:** Degree days.

### cdd_monthly_hitchin

**In plain words:** Estimates the cooling degree days of a month from its mean temperature, by the Hitchin formula.

**Inputs:** `t_mean`, `base`, `k` (spread factor of the formula, per degree) and `days` (days in the month). All temperatures are in one temperature unit.

**Result:** Degree days.

### wind_speed_power_law

**In plain words:** Changes a wind speed to another height, by a power law.

**Inputs:** `speed_ref`, `z_ref` (its height), `z` and `alpha` (exponent).

**Result:** Wind speed.

### wind_speed_log_law

**In plain words:** Changes a wind speed to another height, by a logarithm law.

**Inputs:** `speed_ref`, `z_ref`, `z` and `z0` (roughness length).

**Result:** Wind speed.

### wind_speed_site

**In plain words:** Changes a weather station wind speed to the wind speed at a building.

**Inputs:** `speed_met`, `z_met`, `alpha_met`, `delta_met` (station height, exponent and boundary layer height), `z`, `alpha` and `delta` (the same for the building).

**Result:** Wind speed.

### wind_pressure_at_height

**In plain words:** Gives the wind pressure at a height.

**Inputs:** `rho` (air density), `cp` (pressure coefficient), `speed_ref`, `z_ref`, `z` and `alpha`. Use one consistent set of units.

**Result:** Pressure difference.

Not in this language: ach_from_constant_injection_propagate, ach_from_constant_injection_u, ach_from_decay_propagate, ach_from_decay_u, air_changes_per_hour_batch, air_changes_per_hour_propagate, air_changes_per_hour_u, balance_point_batch, balance_point_propagate, balance_point_u, batch_kernel, cdd_double_triangle_propagate, cdd_double_triangle_u, cdd_mean_propagate, cdd_mean_u, cdd_met_office_propagate, cdd_met_office_u, cdd_single_triangle_propagate, cdd_single_triangle_u, degree_day_energy_batch, degree_day_energy_propagate, degree_day_energy_u, enhanced_flow_propagate, enhanced_flow_u, hdd_double_triangle_propagate, hdd_double_triangle_u, hdd_mean_propagate, hdd_mean_u, hdd_met_office_propagate, hdd_met_office_u, hdd_single_triangle_propagate, hdd_single_triangle_u, sherman_grimsrud_flow_propagate, sherman_grimsrud_flow_u, ua_from_energy_batch, ua_from_energy_propagate, ua_from_energy_u

## Release notes

- 0.1.1 (not on CRAN): the first R package. It uses version 0.1.1 of the library.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).
The [source folder](https://github.com/ricemath/ricemath-energy-basic/tree/main/r) holds the code of this package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
