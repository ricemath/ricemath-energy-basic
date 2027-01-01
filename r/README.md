# ricemath-energy-basic for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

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

# Two rooms in a network: steady node temperatures, then the gain split of the 5R1C model.
g <- matrix(c(0, 500, 500, 0), 2)
print(rc_network_steady(c(1e6, 1e7), c(100, 20), g, -5, c(900, 50)))
print(iso13790_gain_split(100, 0, 0.5, 1, 4, 0, 8))
```

The output is:

<!-- expected output of r/examples/example.R -->
```text
[1] 8.5
[1] 26
invalid_input (t_max): must be at least t_min 
[1] 2.951613 2.741935
    air surface    mass 
   50.0    37.5    12.5 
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

- Functions other than `heating_energy_year` and `heating_energy_from_degree_days` also have a single precision form. Its name ends in `_f32`.
- `kind` is `"heating"` or `"cooling"`. `method` is `"mean"`, `"met_office"` or `"single_sine"`.
- Some lists have a fixed shape. `days` and `months` are matrices with 2 columns, and `leaks`
  is a matrix with 3 columns.
- `net` is a named list or vector with `c_air` and `c_mass` (heat capacities) and `g_air_out`, `g_air_mass` and `g_mass_out` (heat flow per degree).
- Results of the 5R1C step functions are named lists; the network functions give a vector.
- `energybasic_version()` gives the version of the C library.

## Functions

### hdd_mean

**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Example:** For a day from 4 to 16 degrees against a base of 18, the mean is 10 and the result is 8 degree days. The method ignores the path of the temperature inside the day. A cold night with a warm afternoon can give 0. The result is never below 0.

**Sources:** definition (no outside source is named). Method: `docs/methods/daily.md#hdd_mean`.

### cdd_mean

**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Example:** For a day from 20 to 30 degrees against a base of 18, the mean is 25 and the result is 7 degree days. The method ignores the path of the temperature inside the day. The result is never below 0.

**Sources:** definition (no outside source is named). Method: `docs/methods/daily.md#cdd_mean`.

### hdd_met_office

**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Example:** For `t_min` 5, `t_max` 20 and base 15.5, the result is 4.125.

**Sources:** algorithm (no outside source is named). Open gap: no source was read for this method. Method: `docs/methods/daily.md#hdd_met_office`.

### cdd_met_office

**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.

**Example:** For every day, heating minus cooling equals the base minus the mean.

**Sources:** algorithm (no outside source is named). Open gap: no source was read for this method. Method: `docs/methods/daily.md#cdd_met_office`.

### hdd_single_sine

**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**Example:** For a day from 4 to 16 degrees against a base of 18, the result is 8.

**Sources:** Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work). Method: `docs/methods/sine.md#hdd_single_sine`.

### cdd_single_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.

**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.

**Example:** For a day from 20 to 30 degrees against a base of 18, the result is 7.

**Sources:** Rapid Estimation of Heat Accumulation from Maximum and Minimum Temperatures (not read; the formula is not yet traced to this work). Method: `docs/methods/sine.md#cdd_single_sine`.

### hdd_double_sine

**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs.

**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**Example:** For a day from 4 to 16 degrees, a next minimum of 8 and a base of 18, the two values are 8 and 6, and the result is 7. Both minimums must not be above `t_max`.

**Sources:** A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work). Method: `docs/methods/sine.md#hdd_double_sine`.

### cdd_double_sine

**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.

**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.

**Result:** Degree days, in the unit of the inputs.

**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.

**Example:** For a day from 20 to 30 degrees, a next minimum of 22 and a base of 18, the two values are 7 and 8, and the result is 7.5. Both minimums must not be above `t_max`.

**Sources:** A Modified Sine Wave Method for Calculating Degree Days 1 (not read; the formula is not yet traced to this work). Method: `docs/methods/sine.md#cdd_double_sine`.

### hdd_hourly

**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.

**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.

**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**Example:** For 24 hours at 10 degrees against a base of 18, the result is 8. A list of 12 hours gives the value of half a day, so the list does not need to hold whole days.

**Sources:** definition (no outside source is named). Method: `docs/methods/series.md#hdd_hourly`.

### cdd_hourly

**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.

**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.

**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.

**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.

**Example:** For 12 hours at 22 degrees against a base of 18, the result is 12 × 4 / 24 = 2. The list does not need to hold whole days.

**Sources:** definition (no outside source is named). Method: `docs/methods/series.md#cdd_hourly`.

### degree_day_sum

**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.

**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.

**Result:** The sum of the degree days of all days, in the unit of the inputs.

**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.

**Example:** For the two days `[0, 10]` and `[10, 20]` against a base of 15, with heating and the mean method, the daily means are 5 and 15. The results are 10 and 0, and the sum is 10. If one day is not valid, the error of that day comes back.

**Sources:** definition (no outside source is named). Method: `docs/methods/series.md#degree_day_sum`.

### hdd_monthly_erbs

**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.

**Result:** Degree days for the whole month, in the unit of the temperatures.

**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**Example:** For a mean of -12 degrees, `sigma` 1, a base of 18 and 30 days, the result is 900 within 1e-8 relative.

**Sources:** Estimation of degree-days and ambient temperature bin data from monthly-average temperatures (not read; the formula is not yet traced to this work). Open gap: the named work was not read; the formula is not traced to it. Method: `docs/methods/monthly.md#hdd_monthly_erbs`.

### cdd_monthly_erbs

**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.

**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.

**Result:** Degree days for the whole month, in the unit of the temperatures.

**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.

**Example:** For a mean of 42 degrees, `sigma` 1, a base of 12 and 30 days, the result is 900 within 1e-8 relative.

**Sources:** Estimation of degree-days and ambient temperature bin data from monthly-average temperatures (not read; the formula is not yet traced to this work). Open gap: the named work was not read; the formula is not traced to it. Method: `docs/methods/monthly.md#cdd_monthly_erbs`.

### balance_point

**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.

**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).

**Result:** The balance point, in the temperature unit of `t_set`.

**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.

**Example:** With a wanted 21 degrees, 600 W of free heat and a heat loss coefficient of 200 W/K, the result is 18 degrees. Give `gains` and `ua` in matching units, for example W and W/K.

**Sources:** derived (no outside source is named). Method: `docs/methods/balance.md#balance_point`.

### degree_day_energy

**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.

**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).

**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).

**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.

**Example:** For `ua` 200 W/K, 2000 kelvin days and an efficiency of 0.8, the result is 12 000 000 Wh, which is 12 MWh.

**Sources:** derived (no outside source is named). Method: `docs/methods/balance.md#degree_day_energy`.

### ua_from_energy

**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.

**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).

**Result:** The heat loss coefficient. Wh and kelvin days give W/K.

**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.

**Example:** For 12 MWh, 2000 kelvin days and an efficiency of 0.8, the result is 200 W/K. Use energy and degree days of the same period, and the same base temperature for the degree days.

**Sources:** derived (no outside source is named). Method: `docs/methods/balance.md#ua_from_energy`.

### heating_energy_year

**In plain words:** Tells you the heating energy of a building for a whole year, when you know the mean outside temperature of each month. Use it to get the complete answer in one call.

**Inputs:** twelve monthly mean temperatures in degC (January first), twelve standard deviations of the daily means in K (above 0), `leap_year`, `t_set` in degC, `gains` in W (0 or more), `ua` in W/K (above 0) and `efficiency` (a fraction above 0; 0.9 for a boiler, about 3 for a heat pump).

**Result:** A record with `base_temperature`, `degree_days`, `degree_days_year`, `energy_kwh_months`, `energy_kwh_year`, `heat_kwh_year` and `mean_power_w`.

**It fails when:** An input is not finite or outside its range. The error names the argument; for the arrays it names the month number. Common mistakes: efficiency 90 for 0.9, and `ua` in kW/K.

**Example:** The [whole-year example](https://github.com/ricemath/ricemath-energy-basic/blob/main/tests/whole_task.rs) calls `heating_energy_year(&MEAN, &SIGMA, false, 20.0, 500.0, 200.0, 0.9)` for a house with a boiler. It returns monthly and yearly energy in kWh; the test checks each result against the generated reference.

**Sources:** derived (no outside source is named). Method: `docs/methods/whole_task.md#heating_energy_year`.

### heating_energy_from_degree_days

**In plain words:** Tells you the heat and the energy of a year, when you know its degree days already.

**Inputs:** `degree_days_year` in K d (0 or more), `ua` in W/K (0 or more) and `efficiency` (above 0).

**Result:** `(heat_kwh, energy_kwh)`.

**It fails when:** An input is not finite or outside its range, or the result is not finite.

**Example:** For 2000 K d, 200 W/K and an efficiency of 0.8 the result is 9600 kWh of heat and 12000 kWh of energy. `heating_energy_from_degree_days_u` takes a measured value for each input.

**Sources:** derived (no outside source is named). Method: `docs/methods/whole_task.md#heating_energy_from_degree_days`.

### stack_pressure

**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.

**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).

**Result:** A pressure difference, in pascals when you use the units above.

**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.

**Example:** For air of 1.2 kg/m^3, a height of 2.5 m, 293.15 K inside and 273.15 K outside, the result is about 2.008 Pa. Use kelvin, not degrees Celsius.

**Sources:** derived (no outside source is named). Method: `docs/methods/power_law.md#stack_pressure`.

### wind_pressure

**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.

**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).

**Result:** A pressure difference, in pascals when you use the units above.

**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.

**Example:** For air of 1.2 kg/m^3, `cp` 0.5 and 4 m/s, the result is 4.8 Pa.

**Sources:** definition (no outside source is named). Method: `docs/methods/power_law.md#wind_pressure`.

### power_law_flow

**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).

**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.

**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.

**Example:** For `c` 0.02, `n` 0.5 and `dp` -25, the result is -0.1.

**Sources:** definition (no outside source is named). Method: `docs/methods/power_law.md#power_law_flow`.

### leakage_area

**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).

**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.

**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.

**Example:** For `c` 0.01, `n` 0.5, `dp_ref` 4 Pa, `rho` 1.2 kg/m^3 and `cd` 1, the result is about 0.0077 m^2.

**Sources:** derived (no outside source is named). Method: `docs/methods/power_law.md#leakage_area`.

### superpose_flows

**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.

**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).

**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.

**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.

**Example:** For `n` 0.5, `b` 0 and flows of 0.03 and 0.04, the result is 0.05. A negative sum inside the power gives an error.

**Sources:** Field Validation of Algebraic Equations for Stack and Wind Driven Air Infiltration Calculations (not read; the formula is not yet traced to this work). Open gap: the named work was not read; the formula is not traced to it. Method: `docs/methods/power_law.md#superpose_flows`.

### sherman_grimsrud_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.

**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.

**Result:** An air flow, in the flow unit of your coefficients.

**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.

**Example:** For `ela` 100, `dt` -16, wind 3 and both coefficients 1, the result is 500.

**Sources:** Infiltration-pressurization correlation: simplified physical modeling (not read; the formula is not yet traced to this work). Open gap: the named work was not read; the formula is not traced to it. Method: `docs/methods/infiltration.md#sherman_grimsrud_flow`.

### enhanced_flow

**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.

**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.

**Result:** An air flow, in the flow unit of `c`.

**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.

**Example:** For `c` 0.05, `n` 0.5, `dt` 16, wind 3 and the other three inputs 1, `qs` is 0.2, `qw` is 0.15 and the result is 0.25.

**Sources:** published (no outside source is named). Open gap: no source was read for this method. Method: `docs/methods/infiltration.md#enhanced_flow`.

### air_changes_per_hour

**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.

**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).

**Result:** Air changes per hour.

**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.

**Example:** For a flow of 0.05 m^3/s in a house of 360 m^3, the result is 0.5 air changes per hour. Because the volume is in the divisor, you can compare leaks of buildings of different size.

**Sources:** definition (no outside source is named). Method: `docs/methods/infiltration.md#air_changes_per_hour`.

### power_law_fit

**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.

**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).

**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).

**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.

**Example:** For the points (4, 4), (16, 8) and (64, 16), the fit gives `c` 2, `n` 0.5 and `r_squared` 1. The fitted `n` is not limited to 0 to 1, so check it before you call `power_law_flow`.

**Sources:** Reducing wind sensitivity for blower door testing (read directly); 40 CFR 1065.602 (read directly). Method: `docs/methods/fit.md#power_law_fit`.

### rc1_time_constant

**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).

**Result:** A time, in seconds when you use the units above.

**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.

**Example:** For `r` 0.005 K/W and `c` 2e6 J/K, the result is 10 000 s. A large resistance or a large capacity gives a slow node.

**Sources:** definition (no outside source is named). Method: `docs/methods/rc1.md#rc1_time_constant`.

### rc1_steady

**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).

**Result:** A temperature, in the unit of `t_out`.

**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.

**Example:** For `r` 0.005 K/W, `t_out` -5 degrees and `q` 2000 W, the result is 5 degrees. The capacity `c` does not change the final value. It only changes the time to get there.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc1.md#rc1_steady`.

### rc1_step

**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.

**Result:** The temperature at the end of the step, in the unit of `t0`.

**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.

**Example:** After one time constant (`dt = r × c`), a node of 20 degrees next to 0 degrees reaches 20 × exp(-1), about 7.36 degrees.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc1.md#rc1_step`.

### rc1_heat_for_setpoint

**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.

**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.

**Result:** A constant heat input, for example in W. A negative value means cooling.

**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.

**Example:** For `r` 0.01 K/W, `c` 1e6 J/K, `dt` 600 s, `t0` 15 degrees, `t_out` 0 and `t_set` 20, a step with the result as `q` ends at 20 degrees.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc1.md#rc1_heat_for_setpoint`.

### two_node_steady

**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.

**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.

**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.

**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Example:** With `g_air_out` 100 W/K, `g_air_mass` 500 W/K, `t_out` -5 degrees and 1000 W into the air, both temperatures are 5 degrees.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc2.md#two_node_steady`.

### two_node_time_constants

**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.

**Inputs:** `net` (the `TwoNode` value, all fields finite).

**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.

**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Example:** For two nodes that do not touch (`g_air_mass` 0) with 1e6 J/K and 100 W/K each, both times are 10 000 s. A heavy [thermal mass](https://en.wikipedia.org/wiki/Thermal_mass) gives a long time.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc2.md#two_node_time_constants`.

### two_node_step

**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.

**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.

**Result:** A pair `[air, mass]` of temperatures at the end of the step.

**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.

**Example:** At equilibrium a step keeps the temperatures: in the example of the repository, `[5, 5]` stays `[5, 5]`. Each node must have a path to the outside, also when `dt` is 0.

**Sources:** derived (no outside source is named). Method: `docs/methods/rc2.md#two_node_step`.

### rc_network_steady

**In plain words:** Gives the steady temperature of each node in a network of up to 8 nodes, each with a heat store, joined by heat conductances, when heat flows have stayed constant for a long time.

**Inputs:** `n` (number of nodes, 1 to 8), `capacitance` (J/K, one per node), `g_out` (W/K, node to outside, one per node), `g` (W/K, an n by n table in row order, symmetric, zero on the diagonal), `t_out` (outdoor temperature, deg C) and `heat` (W, one per node).

**Result:** `out` holds the steady temperature of each node in deg C.

**It fails when:** `n` is 0 or above 8, an input is not finite, a conductance or capacitance is negative, or no steady state exists (No Value).

**Example:** Three nodes with `t_out` -5 and `heat` 500, 0 and 100 give 4.7203, 4.6737 and 4.4988 deg C (test: `rc_network.tsv`).

### rc_network_time_constants

**In plain words:** Gives the time constants of the network: how fast each mode of the network settles.

**Inputs:** `n`, `capacitance`, `g_out` and `g` as for `rc_network_steady`.

**Result:** `out` holds `n` time constants in seconds, from the largest to the smallest.

**It fails when:** Same as `rc_network_steady`.

**Example:** The five-node network of the test file gives 6743816.34 s as its largest time constant (test: `rc_network.tsv`).

### rc_network_step_exact

**In plain words:** Moves the node temperatures forward by one time step. The step is exact for constant inputs.

**Inputs:** `n`, `capacitance`, `g_out`, `g`, `dt` (s, zero or more), `state` (node temperatures, deg C), `t_out` (deg C) and `heat` (W, one per node).

**Result:** `out` holds the node temperatures after `dt`, in deg C.

**It fails when:** `dt` is negative, or as for `rc_network_steady`.

**Example:** The three-node network of the steady example, from 20, 15 and 10 deg C with `dt` 3600 s, gives 13.2963, 14.5609 and 10.1214 deg C (test: `rc_network.tsv`).

### rc_network_step_cn

**In plain words:** The same step with the Crank-Nicolson method. It is stable for any step and a little less exact than the exact step.

**Inputs:** The same as `rc_network_step_exact`.

**Result:** `out` holds the node temperatures after `dt`, in deg C.

**It fails when:** Same as `rc_network_step_exact`.

**Example:** The same inputs give 10.0469, 14.7017 and 10.1210 deg C (test: `rc_network.tsv`).

### iso13790_5r1c_step_exact

**In plain words:** Moves a building of the ISO 13790 5R1C model forward by one step. The step is exact for constant inputs.

**Inputs:** `building` (a record of six numbers: `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` in W/K and `c_m` in J/K), `dt` (s), `mass` (the mass temperature at the start, deg C) and `input` (a record of five numbers: `t_sup` and `t_ext` in deg C, `phi_air`, `phi_surface` and `phi_mass` in W).

**Result:** A record of four temperatures in deg C: `mass_end`, `mass_mean`, `surface` and `air`.

**It fails when:** `dt` is negative, a conductance or the capacity is not positive, or an input is not finite.

**Example:** The building of the test file with `dt` 3600 s, `mass` 20 deg C, `t_sup` -5, `t_ext` -5 and the gains 200, 300 and 250 W gives an air temperature of 17.5522 deg C (test: `iso13790.tsv`).

### iso13790_5r1c_step_cn

**In plain words:** The same step with the Crank-Nicolson method.

**Inputs:** The same as `iso13790_5r1c_step_exact`.

**Result:** The same four temperatures. For the example of the exact step the air temperature is 17.5542 deg C.

**It fails when:** Same as `iso13790_5r1c_step_exact`.

**Example:** See the exact step (test: `iso13790.tsv`).

### iso13790_5r1c_demand_cn

**In plain words:** Gives the heat power that keeps the air at a set temperature over one step.

**Inputs:** The same as `iso13790_5r1c_step_exact`, and `set_air` (the wanted air temperature, deg C).

**Result:** The power in W. A positive value is heating. A negative value is cooling.

**It fails when:** Same as `iso13790_5r1c_step_exact`.

**Example:** The example of the exact step with `set_air` 21 deg C gives 2284.33 W (test: `iso13790.tsv`).

### iso13790_gain_split

**In plain words:** Splits the internal and solar heat gains of a room into the three nodes of the ISO 13790 5R1C model: air, surface and mass.

**Inputs:** `phi_int` and `phi_sol` (W), `air_fraction` (0 to 1, the part of the internal gain that goes to the air), `a_m` (effective mass area, m2), `a_t` (total surface area, m2, `a_m` at most `a_t`), `h_w` (W/K, 0 or more) and `h_surface` (W/(m2 K), more than 0). You give all seven as numbers. The library has no default for them.

**Result:** `out` holds three numbers in W: air, surface and mass. A part `h_w / (h_surface * a_t)` of the rest goes to no node.

**It fails when:** An input is not finite, `air_fraction` is outside 0 to 1, `a_m` or `a_t` is not positive, `a_m` is more than `a_t`, `h_w` is negative or `h_surface` is not positive. The call gives a status other than 0 and names the first bad input.

**Example:** `phi_int` 1000, `phi_sol` 0, `air_fraction` 0.25, `a_m` 100, `a_t` 500, `h_w` 0 and `h_surface` 8 give 250, 600 and 150 W (test: `iso13790.tsv`, row `split`, run by `cobol/test/funcs.cob`).

### degree_day_regression

**In plain words:** Fits a straight line of energy against degree days at one base temperature.

**Inputs:** `t_mean`, `energy`, `base` and `kind`. Use one consistent set of units.

**Result:** A list with `intercept`, `slope` and `r_squared`.

### variable_base_fit

**In plain words:** Tries several base temperatures and keeps the best line.

**Inputs:** `t_mean`, `energy`, `kind`, `base_lo`, `base_hi` and `steps` (a count). Use one consistent set of units.

**Result:** A list with `base`, `intercept`, `slope` and `r_squared`.

### ach_from_decay_series

**In plain words:** Gives the air change rate from many tracer gas readings.

**Inputs:** `times`, `conc` (concentrations) and `c_out`.

**Result:** Air changes for each time unit.

### degree_days_hitchin_months

**In plain words:** Adds the Hitchin degree days of many months.

**Inputs:** `months` (matrix with columns mean temperature and days), `base`, `k` and `kind`. All temperatures are in one temperature unit.

**Result:** Degree days.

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

### neutral_level

**In plain words:** Finds the height where the stack effect moves no air.

**Inputs:** `leaks` (matrix with columns height, coefficient and exponent), `rho_out` (outside air density), `g`, `t_in` and `t_out` (absolute temperatures).

**Result:** A height.

### degree_days_from_bins

**In plain words:** Counts degree days from hours in temperature bins.

**Inputs:** `bin_temps`, `hours` (hours in each bin), `base` and `kind`. All temperatures are in one temperature unit.

**Result:** Degree days.

### bin_energy

**In plain words:** Gives the heating energy from hours in temperature bins.

**Inputs:** `bin_temps`, `hours`, `ua` (heat loss coefficient), `balance` (balance point) and `efficiency`. Use one consistent set of units.

**Result:** Energy.

### rc1_simulate

**In plain words:** Gives the node temperature after each time step.

**Inputs:** `r`, `c`, `dt`, `t0`, `t_out` and `q` (one value per step). Use one consistent set of units.

**Result:** One temperature for each step.

### rc1_heat_for_setpoints

**In plain words:** Gives the heat for each time step that reaches each wanted temperature.

**Inputs:** `r`, `c`, `dt`, `t0`, `t_out` and `t_set` (one value per step). Use one consistent set of units.

**Result:** One heat input for each step.

### temperature_bins

**In plain words:** Adds each temperature to its bin.

**Inputs:** `temps`, `lowest` (lower edge of the first bin), `width` (width of a bin) and `hours` (the counts so far, one for each bin). All temperatures are in one temperature unit.

**Result:** The new counts.

### stack_flows

**In plain words:** Gives the air flow through each leak from the stack effect.

**Inputs:** `leaks` (matrix with columns height, coefficient and exponent), `rho_out`, `g`, `t_in` and `t_out` (absolute temperatures).

**Result:** A list with `flows` and `inflow`.

### two_node_simulate

**In plain words:** Gives the air and mass temperatures after each time step.

**Inputs:** `net` is a named list or vector with `c_air` and `c_mass` (heat capacities) and `g_air_out`, `g_air_mass` and `g_mass_out` (heat flow per degree). `dt`, `state` (air, mass), `t_out`, `q_air` and `q_mass`. Use one consistent set of units.

**Result:** A matrix with the columns `air` and `mass`.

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
