# ricemath-energy-basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does the small sums of a building energy study. You give it temperatures, wind speeds, air flows or heat flows, and it gives back one number, such as the heat that a house needs in a cold month.

**What you can do with it:**

- Count how cold a day was for a heating system: [hdd_mean](#hdd_mean), [hdd_met_office](#hdd_met_office) and [hdd_single_sine](#hdd_single_sine) turn the lowest and the highest temperature of a day into [degree days](https://en.wikipedia.org/wiki/Degree_day).
- Do the same for hourly temperatures or for many days: [hdd_hourly](#hdd_hourly) and [degree_day_sum](#degree_day_sum). With only a monthly mean, use [hdd_monthly_erbs](#hdd_monthly_erbs).
- Find the outside temperature below which a building needs heat: [balance_point](#balance_point).
- Estimate the heating energy of a period, or the heat loss of a building from its energy meter: [degree_day_energy](#degree_day_energy) and [ua_from_energy](#ua_from_energy).
- Describe how leaky a building is from a [blower-door test](https://en.wikipedia.org/wiki/Blower_door): [power_law_fit](#power_law_fit), [power_law_flow](#power_law_flow) and [leakage_area](#leakage_area).
- Estimate the air that leaks in because of wind and warm air: [stack_pressure](#stack_pressure), [wind_pressure](#wind_pressure), [sherman_grimsrud_flow](#sherman_grimsrud_flow), [enhanced_flow](#enhanced_flow) and [air_changes_per_hour](#air_changes_per_hour).
- Follow how fast a room warms or cools: [rc1_step](#rc1_step) for one <abbr title="one point of a model that has one temperature and can store heat">thermal node</abbr>, [two_node_step](#two_node_step) for the air and the walls.
- Run the same sum for many inputs in one call: [balance_point_batch](#balance_point_batch).

**Who uses it:**

- Energy auditors, who compare the heating use of a building with the weather to see if it is high.
- Building envelope testers, who fit a leakage curve to blower-door readings.
- Heating engineers, who size a heater for a room from its time constant and its heat loss.
- Software authors, who need a small, checked set of building energy formulas.

**Main topics:**

- [Degree days](https://en.wikipedia.org/wiki/Degree_day): a number that says how far, and for how long, the outside temperature is away from a base temperature.
- [Balance point temperature](https://en.wikipedia.org/wiki/Balance_point_temperature): the outside temperature at which a building needs no heat.
- [Infiltration](https://en.wikipedia.org/wiki/Infiltration_(HVAC)): air that leaks into a building, and how many [air changes per hour](https://en.wikipedia.org/wiki/Air_changes_per_hour) it makes.
- [Stack effect](https://en.wikipedia.org/wiki/Stack_effect) and [wind pressure](https://en.wikipedia.org/wiki/Dynamic_pressure): the two forces that push air through the gaps.
- [Blower-door test](https://en.wikipedia.org/wiki/Blower_door) and [power law](https://en.wikipedia.org/wiki/Power_law): how a fan test gives the leakage curve of a building.
- [Thermal resistance](https://en.wikipedia.org/wiki/Thermal_resistance), [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) and the [lumped-element model](https://en.wikipedia.org/wiki/Lumped-element_model): simple models of how a room warms and cools.
- [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation): the spread of the daily temperatures, used to get monthly degree days from a monthly mean.

**A small example.** A house is kept at 21 degrees. People, lights and sun give 600 W on average, and the house loses 200 W for each kelvin of temperature difference. `balance_point(21.0, 600.0, 200.0)` returns 18.0, so 18 degrees is a good <abbr title="the outside temperature above which a building needs no heating">base temperature</abbr>. A day from 4 to 16 degrees against this base gives `hdd_mean(4.0, 16.0, 18.0)` = 8.0 degree days. Over a season with 2000 kelvin days, a heating [efficiency](https://en.wikipedia.org/wiki/Energy_conversion_efficiency) of 0.8 and 200 W/K, `degree_day_energy(200.0, 2000.0, 0.8)` returns 12 000 000 Wh, which is 12 MWh.

Every function works in one consistent set of units. The library does not convert units. Use `f64` or `f32` numbers. Each function returns a result or an error, and it tells you which input is not valid.

## Words to know

- **Base temperature:** the outside temperature above which a building needs no heating (or below which it needs no cooling). See [degree days](https://en.wikipedia.org/wiki/Degree_day).
- **[Degree days](https://en.wikipedia.org/wiki/Degree_day):** a measure of how far, and for how long, the outside temperature is away from the base temperature. One day, one degree away = one degree day.
- **[Heating degree days](https://en.wikipedia.org/wiki/Heating_degree_day):** degree days for the days when it is colder than the base temperature.
- **[Cooling degree days](https://en.wikipedia.org/wiki/Cooling_degree_day):** degree days for the days when it is warmer than the base temperature.
- **[Balance point](https://en.wikipedia.org/wiki/Balance_point_temperature):** the outside temperature at which the free heat in a building (people, lights, sun) is just enough to keep it at the wanted temperature.
- **[Heat loss coefficient (UA)](https://en.wikipedia.org/wiki/Heat_transfer_coefficient):** the heat that a building loses for each degree of temperature difference. A common unit is watts per kelvin (W/K).
- **[Efficiency](https://en.wikipedia.org/wiki/Energy_conversion_efficiency):** the part of the heat that the heating system makes from the energy that it uses. It is a plain number with no unit.
- **[Infiltration](https://en.wikipedia.org/wiki/Infiltration_(HVAC)):** air that leaks into a building through cracks and gaps.
- **[Air changes per hour](https://en.wikipedia.org/wiki/Air_changes_per_hour):** how many times the air of a building is replaced in one hour.
- **[Stack effect](https://en.wikipedia.org/wiki/Stack_effect):** the air movement that warm air causes when it rises in a building.
- **[Pressure difference](https://en.wikipedia.org/wiki/Pressure):** the difference in air pressure between inside and outside. A common unit is the [pascal](https://en.wikipedia.org/wiki/Pascal_(unit)) (Pa).
- **[Power law](https://en.wikipedia.org/wiki/Power_law):** a rule that says the air flow is a coefficient times the pressure difference raised to a power (the exponent).
- **[Blower-door test](https://en.wikipedia.org/wiki/Blower_door):** a test where a large fan pulls air through a door frame. It measures how much air a building leaks at different pressures.
- **Effective leakage area:** the size of one round hole that leaks as much air as all the gaps of the building together. See also the [discharge coefficient](https://en.wikipedia.org/wiki/Discharge_coefficient).
- **[Thermal node](https://en.wikipedia.org/wiki/Lumped-element_model):** one point in a model that has one temperature and can store heat.
- **[Thermal resistance (R)](https://en.wikipedia.org/wiki/Thermal_resistance):** how much a path resists heat flow. Conductance is the opposite: it is 1 divided by the resistance.
- **[Heat capacity (C)](https://en.wikipedia.org/wiki/Heat_capacity):** the heat that a node needs for a one degree rise in temperature. A common unit is joules per kelvin (J/K).
- **[Time constant](https://en.wikipedia.org/wiki/Time_constant):** the time that a node needs to cover about two thirds of the way to its final temperature.
- **[Sigma](https://en.wikipedia.org/wiki/Standard_deviation):** the standard deviation. It tells you how much the daily temperatures spread around their mean.
- **[Steady state](https://en.wikipedia.org/wiki/Steady_state):** the state in which the temperatures no longer change because the heat in equals the heat out.
- **[Sine wave](https://en.wikipedia.org/wiki/Sine_wave):** a smooth up-and-down curve. The sine methods use it as the shape of the temperature in one day.
- **[Thermal mass](https://en.wikipedia.org/wiki/Thermal_mass):** the walls, floors and furniture that store heat. The two-node model calls it the mass node.
- **[Watt (W)](https://en.wikipedia.org/wiki/Watt), [joule (J)](https://en.wikipedia.org/wiki/Joule) and [kelvin (K)](https://en.wikipedia.org/wiki/Kelvin):** the units of power, energy and temperature difference that the examples use. A watt hour (Wh) is 3600 J.
- **[Least squares](https://en.wikipedia.org/wiki/Least_squares):** a way to draw the line that is closest to a set of points. The blower-door fit uses it.
- **[Coefficient of determination](https://en.wikipedia.org/wiki/Coefficient_of_determination) (`r_squared`):** a number from 0 to 1 that says how well a fit follows the points. 1 is a perfect fit.
- **Lane:** one position in the slices of a batch function. Each lane has its own inputs and its own result.

## How the parts fit together

![Map of the function groups and the usual order of calls: temperatures give degree days, the balance point gives their base, degree days and the heat loss coefficient give energy, a blower-door fit gives the air flows, and the thermal models stand alone](../images/call-map.svg)

- **Degree days** (one day, many days or hours, one month): start here with temperature data. The result is one number for the period. See [hdd_mean](#hdd_mean), [hdd_met_office](#hdd_met_office), [hdd_single_sine](#hdd_single_sine), [hdd_double_sine](#hdd_double_sine), [hdd_hourly](#hdd_hourly), [degree_day_sum](#degree_day_sum) and [hdd_monthly_erbs](#hdd_monthly_erbs). Each has a `cdd_` twin for cooling.
- **Balance point and energy:** call [balance_point](#balance_point) first to get the base temperature for the degree day functions. Then call [degree_day_energy](#degree_day_energy) to get energy. [ua_from_energy](#ua_from_energy) goes the other way: it gets the heat loss coefficient from a meter reading.
- **Pressure and air flow:** call [power_law_fit](#power_law_fit) on blower-door points to get `c` and `n`. Get the pressures from [stack_pressure](#stack_pressure) and [wind_pressure](#wind_pressure). Then call [power_law_flow](#power_law_flow) for the flows, and [superpose_flows](#superpose_flows) to join the two effects. [leakage_area](#leakage_area) gives the same leakage as an area.
- **Air infiltration:** use [sherman_grimsrud_flow](#sherman_grimsrud_flow) when you have a leakage area, and [enhanced_flow](#enhanced_flow) when you have `c` and `n`. Divide a flow by the volume with [air_changes_per_hour](#air_changes_per_hour).
- **Batch functions:** [balance_point_batch](#balance_point_batch), [degree_day_energy_batch](#degree_day_energy_batch), [ua_from_energy_batch](#ua_from_energy_batch) and [air_changes_per_hour_batch](#air_changes_per_hour_batch) run the scalar function on many inputs. [batch_kernel](#batch_kernel) names the kernel.
- **Thermal models:** these stand alone. Use the `rc1_` functions for one node and the `two_node_` functions for an air node and a mass node. In both, call the time constant first to choose a step, then the step function.
- **Which one instead of which:** use the mean method for a quick estimate, the Met Office or sine method when days cross the base, and the hourly functions when you have hourly data.

## Degree days of one day

![One day of temperature as a wave against a base temperature: the blue area below the base counts as heating degree days and the orange area above it counts as cooling degree days (illustration, not to scale)](../images/degree-days.svg)

### hdd_mean
**In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**More detail:** The result is how far the daily mean temperature is below the base. The daily mean is half of `t_min` plus half of `t_max`, the [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean) of the two. For a day from 4 to 16 degrees against a base of 18, the mean is 10 and the result is 8 degree days. The method ignores the path of the temperature inside the day. A cold night with a warm afternoon can give 0. The result is never below 0.
**How it fits:** Use [cdd_mean](#cdd_mean) for cooling. Use [hdd_met_office](#hdd_met_office) or [hdd_single_sine](#hdd_single_sine) when the day crosses the base. Use [hdd_hourly](#hdd_hourly) when you have hourly data, and [degree_day_sum](#degree_day_sum) to add many days.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### cdd_mean
**In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
**More detail:** The result is how far the daily mean temperature is above the base. The daily mean is half of `t_min` plus half of `t_max`. For a day from 20 to 30 degrees against a base of 18, the mean is 25 and the result is 7 degree days. The method ignores the path of the temperature inside the day. The result is never below 0.
**How it fits:** Use [hdd_mean](#hdd_mean) for heating. Use [cdd_met_office](#cdd_met_office) or [cdd_single_sine](#cdd_single_sine) when the day crosses the base. Use [cdd_hourly](#cdd_hourly) for hourly data, and [degree_day_sum](#degree_day_sum) to add many days.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### hdd_met_office
**In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**More detail:** The rule of the [UK Met Office](https://en.wikipedia.org/wiki/Met_Office) picks one of four cases from the place of the base between `t_min` and `t_max`. If `t_max` is at or below the base, the result is the base minus the mean. If `t_max` is above the base and the mean is at or below it, the result is `0.5 (base - t_min) - 0.25 (t_max - base)`. If the mean is above the base and `t_min` is below it, the result is `0.25 (base - t_min)`. Otherwise it is 0. The four cases join without a jump. For `t_min` 5, `t_max` 20 and base 15.5, the result is 4.125.
**How it fits:** Use [cdd_met_office](#cdd_met_office) for cooling. The mean method of [hdd_mean](#hdd_mean) is simpler but misses days that cross the base. [hdd_single_sine](#hdd_single_sine) is a smooth alternative, and [degree_day_sum](#degree_day_sum) adds many days with this rule.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### cdd_met_office
**In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
**More detail:** The rule of the [UK Met Office](https://en.wikipedia.org/wiki/Met_Office) picks one of four cases from the place of the base between `t_min` and `t_max`. If `t_min` is at or above the base, the result is the mean minus the base. If `t_min` is below the base and the mean is at or above it, the result is `0.5 (t_max - base) - 0.25 (base - t_min)`. If the mean is below the base and `t_max` is above it, the result is `0.25 (t_max - base)`. Otherwise it is 0. For `t_min` 6, `t_max` 26 and base 18, the mean is 16 and the result is 2. For every day, heating minus cooling equals the base minus the mean.
**How it fits:** Use [hdd_met_office](#hdd_met_office) for heating. The mean method of [cdd_mean](#cdd_mean) is simpler but misses days that cross the base. [cdd_single_sine](#cdd_single_sine) is a smooth alternative, and [degree_day_sum](#degree_day_sum) adds many days with this rule.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is too large to hold.
**Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### hdd_single_sine
**In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**More detail:** The method assumes that the temperature of the day follows a [sine wave](https://en.wikipedia.org/wiki/Sine_wave). The wave has its mean halfway between `t_min` and `t_max`, and its amplitude is half of the range. The result is the average, over one full period, of the part of the wave that is below the base. If the base is at or above `t_max`, the whole day counts and the result is the base minus the mean. If the base is at or below `t_min`, the result is 0. In between, a closed formula with an [arcsine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) gives the value. For a day from 4 to 16 degrees against a base of 18, the result is 8.
**How it fits:** Use [cdd_single_sine](#cdd_single_sine) for cooling. [hdd_double_sine](#hdd_double_sine) also uses the minimum of the next day. [hdd_mean](#hdd_mean) and [hdd_met_office](#hdd_met_office) are simpler ways to treat one day, and [degree_day_sum](#degree_day_sum) can add many days with this method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is below the base over one full period.

### cdd_single_sine
**In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
**More detail:** The method assumes that the temperature of the day follows a [sine wave](https://en.wikipedia.org/wiki/Sine_wave) between `t_min` and `t_max`. The result is the average, over one full period, of the part of the wave that is above the base. If the base is at or below `t_min`, the whole day counts and the result is the mean minus the base. If the base is at or above `t_max`, the result is 0. In between, a closed formula with an [arcsine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) gives the value. For a day from 20 to 30 degrees against a base of 18, the result is 7.
**How it fits:** Use [hdd_single_sine](#hdd_single_sine) for heating. [cdd_double_sine](#cdd_double_sine) also uses the minimum of the next day. [cdd_mean](#cdd_mean) and [cdd_met_office](#cdd_met_office) are simpler ways to treat one day, and [degree_day_sum](#degree_day_sum) can add many days with this method.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day, not below `t_min`) and `base` (base temperature). All three are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
**It fails when:** An input is not finite, or `t_max` is below `t_min`. It also fails when the result is not finite.
**Method:** It averages the part of a sine wave that is above the base over one full period.

### hdd_double_sine
**In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**More detail:** The method splits the day into two [sine waves](https://en.wikipedia.org/wiki/Sine_wave). The first goes from `t_min` to `t_max`. The second goes from `t_min_next` to `t_max`. The result is half of the single sine value of each. For a day from 4 to 16 degrees, a next minimum of 8 and a base of 18, the two values are 8 and 6, and the result is 7. Both minimums must not be above `t_max`.
**How it fits:** Use [cdd_double_sine](#cdd_double_sine) for cooling. Use [hdd_single_sine](#hdd_single_sine) when you do not have the next minimum. Call it for each day of a series, with the next day's minimum.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### cdd_double_sine
**In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
**More detail:** The method splits the day into two [sine waves](https://en.wikipedia.org/wiki/Sine_wave). The first goes from `t_min` to `t_max`. The second goes from `t_min_next` to `t_max`. The result is half of the single sine value of each. For a day from 20 to 30 degrees, a next minimum of 22 and a base of 18, the two values are 7 and 8, and the result is 7.5. Both minimums must not be above `t_max`.
**How it fits:** Use [hdd_double_sine](#hdd_double_sine) for heating. Use [cdd_single_sine](#cdd_single_sine) when you do not have the next minimum. Call it for each day of a series, with the next day's minimum.
**Inputs:** `t_min` (lowest temperature of the day), `t_max` (highest temperature of the day), `t_min_next` (lowest temperature of the next day) and `base` (base temperature). Both minimums must not be above `t_max`. All are in the same temperature unit and must be finite numbers.
**Result:** Degree days, in the unit of the inputs.
**It fails when:** An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. It also fails when the result is not finite.
**Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

## Degree days of many days or hours

### hdd_hourly
**In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**More detail:** Each hour counts how far its temperature is below the base. An hour at or above the base counts 0. The sum of these shortfalls is in degree hours, and the division by 24 turns it into degree days. For 24 hours at 10 degrees against a base of 18, the result is 8. A list of 12 hours gives the value of half a day, so the list does not need to hold whole days.
**How it fits:** Use [cdd_hourly](#cdd_hourly) for cooling. Use [hdd_mean](#hdd_mean) or [hdd_met_office](#hdd_met_office) when you only have the minimum and the maximum of each day. Use [balance_point](#balance_point) to choose the base.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is below the base and divides the total by 24.

### cdd_hourly
**In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
**More detail:** Each hour counts how far its temperature is above the base. An hour at or below the base counts 0. The sum of these excesses is in degree hours, and the division by 24 turns it into degree days. For 12 hours at 22 degrees against a base of 18, the result is 12 × 4 / 24 = 2. The list does not need to hold whole days.
**How it fits:** Use [hdd_hourly](#hdd_hourly) for heating. Use [cdd_mean](#cdd_mean) or [cdd_met_office](#cdd_met_office) when you only have the minimum and the maximum of each day.
**Inputs:** `temps` (hourly temperatures, at least one, all finite) and `base` (base temperature, finite). Both are in the same temperature unit.
**Result:** Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
**It fails when:** The list is empty, or a temperature or the base is not finite. It also fails when the sum is too large to hold.
**Method:** It adds how far each hour is above the base and divides the total by 24.

### degree_day_sum
**In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
**More detail:** The function adds the degree days of every day in the list. The kind (`Heating` or `Cooling`) and the method (`Mean`, `MetOffice` or `SingleSine`) are the same for all days. For the two days `[0, 10]` and `[10, 20]` against a base of 15, with heating and the mean method, the daily means are 5 and 15. The results are 10 and 0, and the sum is 10. If one day is not valid, the error of that day comes back.
**How it fits:** It calls [hdd_mean](#hdd_mean), [hdd_met_office](#hdd_met_office) or [hdd_single_sine](#hdd_single_sine) (or the cooling twins) for each day. For hourly data use [hdd_hourly](#hdd_hourly) instead. Feed the result to [degree_day_energy](#degree_day_energy).
**Inputs:** `days` (a list of pairs `[t_min, t_max]`, at least one pair, `t_max` not below `t_min`), `base` (base temperature), `kind` (`Heating` or `Cooling`) and `method` (`Mean`, `MetOffice` or `SingleSine`). The temperatures are finite and in one unit.
**Result:** The sum of the degree days of all days, in the unit of the inputs.
**It fails when:** The list is empty. It also fails with the error of the daily function for the first day that is not valid. It fails when a sum is too large to hold.
**Method:** It calls the daily function that you chose for each day and adds the results.

## Monthly degree days

### hdd_monthly_erbs
**In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**More detail:** You have only the mean temperature of the month and the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) `sigma` of the daily means. The idea is that cold days add degree days and warm days add none. The code first scales the gap to the base: `h = (base - t_mean) / (sigma × sqrt(days))`. It then adds a smooth correction that is large near `h = 0` and small for large `h`. For a large positive `h`, the result tends to `days × (base - t_mean)`. For a mean of -12 degrees, `sigma` 1, a base of 18 and 30 days, the result is 900 within 1e-8 relative.
**How it fits:** Use it when you have no daily data. With daily data use [degree_day_sum](#degree_day_sum). Use [cdd_monthly_erbs](#cdd_monthly_erbs) for cooling. Pass the result to [degree_day_energy](#degree_day_energy).
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### cdd_monthly_erbs
**In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
**More detail:** You have only the mean temperature of the month and the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) `sigma` of the daily means. The idea is that warm days add degree days and cold days add none. The code uses the same formula as the heating function, with the gap `t_mean - base`. For the same inputs, heating minus cooling is `days × (base - t_mean)`. For a mean of 42 degrees, `sigma` 1, a base of 12 and 30 days, the result is 900 within 1e-8 relative.
**How it fits:** Use it when you have no daily data. With daily data use [degree_day_sum](#degree_day_sum) with `Cooling`. Use [hdd_monthly_erbs](#hdd_monthly_erbs) for heating.
**Inputs:** `t_mean` (mean temperature of the month, finite), `sigma` (standard deviation of the daily mean temperatures, greater than 0), `base` (base temperature, finite) and `days` (number of days in the month, greater than 0). The temperatures are in one unit.
**Result:** Degree days for the whole month, in the unit of the temperatures.
**It fails when:** `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. It also fails when the result is too large to hold.
**Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

## Balance point and energy

### balance_point
**In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
**More detail:** Free heat from people, lights and sun covers part of the heat loss. The [balance point](https://en.wikipedia.org/wiki/Balance_point_temperature) is the outside temperature at which this free heat covers all of it. The formula is `t_set - gains / ua`. With a wanted 21 degrees, 600 W of free heat and a heat loss coefficient of 200 W/K, the result is 18 degrees. Give `gains` and `ua` in matching units, for example W and W/K.
**How it fits:** Use the result as the `base` of the degree day functions, for example [hdd_mean](#hdd_mean) or [hdd_hourly](#hdd_hourly). Then call [degree_day_energy](#degree_day_energy) for the energy.
**Inputs:** `t_set` (wanted indoor temperature, finite), `gains` (mean free heat from people, lights and sun, finite, for example in W) and `ua` (heat loss coefficient, greater than 0, for example in W/K).
**Result:** The balance point, in the temperature unit of `t_set`.
**It fails when:** `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. It also fails when the result is not finite.
**Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### degree_day_energy
**In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
**More detail:** The energy is `24 × ua × degree_days / efficiency`. The factor 24 turns degree days into degree hours. The division by the efficiency adds the loss of the heating system. A value above 1 is allowed. For `ua` 200 W/K, 2000 kelvin days and an efficiency of 0.8, the result is 12 000 000 Wh, which is 12 MWh.
**How it fits:** Get the degree days from [degree_day_sum](#degree_day_sum), [hdd_hourly](#hdd_hourly) or [hdd_monthly_erbs](#hdd_monthly_erbs). [ua_from_energy](#ua_from_energy) does the reverse. [balance_point](#balance_point) helps you choose the base of the degree days.
**Inputs:** `ua` (heat loss coefficient, at least 0, for example in W/K), `degree_days` (degree days of the period, at least 0) and `efficiency` (a plain number greater than 0, for example 0.9; it can be above 1).
**Result:** Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
**It fails when:** An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### ua_from_energy
**In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
**More detail:** The function reverses [degree_day_energy](#degree_day_energy). The heat loss coefficient is `energy × efficiency / (24 × degree_days)`. The result is a [heat transfer coefficient](https://en.wikipedia.org/wiki/Heat_transfer_coefficient) of the whole building, here called UA. For 12 MWh, 2000 kelvin days and an efficiency of 0.8, the result is 200 W/K. Use energy and degree days of the same period, and the same base temperature for the degree days.
**How it fits:** Get the degree days from [degree_day_sum](#degree_day_sum) or [hdd_hourly](#hdd_hourly). Use the result as `ua` in [balance_point](#balance_point) and in [degree_day_energy](#degree_day_energy).
**Inputs:** `energy` (energy used, at least 0, for example in Wh), `degree_days` (degree days of the same period, greater than 0) and `efficiency` (a plain number greater than 0; it can be above 1).
**Result:** The heat loss coefficient. Wh and kelvin days give W/K.
**It fails when:** An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

## Pressure and air flow

### stack_pressure
**In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
**More detail:** Warm air is lighter than cold air, so it rises in a building. This makes a pressure difference between inside and outside, which changes with the height. This is the [stack effect](https://en.wikipedia.org/wiki/Stack_effect). The formula is `rho_out × g × height × (t_in - t_out) / t_in`. The height is measured from the neutral level, where the pressure difference is 0. For air of 1.2 kg/m^3, a height of 2.5 m, 293.15 K inside and 273.15 K outside, the result is about 2.008 Pa. Use kelvin, not degrees Celsius.
**How it fits:** For wind use [wind_pressure](#wind_pressure). Pass the pressure to [power_law_flow](#power_law_flow) to get a flow. [superpose_flows](#superpose_flows) joins the flows of the stack effect and of the wind.
**Inputs:** `rho_out` (outside air density, greater than 0, for example in kg/m^3), `g` (gravity, greater than 0, for example 9.81 m/s^2), `height` (height above the neutral level, finite, can be negative, for example in m), `t_in` and `t_out` (inside and outside absolute temperatures, greater than 0, for example in kelvin).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. It also fails when the result is too large to hold.
**Method:** It multiplies density, gravity and height by the relative temperature difference.

### wind_pressure
**In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
**More detail:** Wind that hits a wall makes a pressure on it. The formula is `rho × cp × speed^2 / 2`. This is the [dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure) of the wind times a coefficient `cp` that you choose. The coefficient can be negative, which means suction. For air of 1.2 kg/m^3, `cp` 0.5 and 4 m/s, the result is 4.8 Pa.
**How it fits:** For the stack effect use [stack_pressure](#stack_pressure). Pass the pressure to [power_law_flow](#power_law_flow). [superpose_flows](#superpose_flows) joins the flows of the wind and of the stack effect.
**Inputs:** `rho` (air density, greater than 0, for example in kg/m^3), `cp` (wind pressure coefficient, a plain number that you choose; it can be negative) and `speed` (wind speed, at least 0, for example in m/s).
**Result:** A pressure difference, in pascals when you use the units above.
**It fails when:** An input is not finite, `rho` is not greater than 0, or `speed` is below 0. It also fails when the result is too large to hold.
**Method:** It takes half of the density times the coefficient times the square of the speed.

### power_law_flow
**In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
**More detail:** The flow through the leaks of a building follows a [power law](https://en.wikipedia.org/wiki/Power_law) of the pressure difference. The formula is `sign(dp) × c × |dp|^n`. The coefficient `c` and the exponent `n` come from a test of the building. A negative `dp` gives a negative flow, and a `dp` of 0 gives 0. For `c` 0.02, `n` 0.5 and `dp` -25, the result is -0.1.
**How it fits:** Get `c` and `n` from [power_law_fit](#power_law_fit). Get `dp` from [stack_pressure](#stack_pressure) or [wind_pressure](#wind_pressure). [leakage_area](#leakage_area) states the same leakage as an area. Pass the flow to [air_changes_per_hour](#air_changes_per_hour).
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1) and `dp` (pressure difference, finite, can be negative, for example in Pa).
**Result:** The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
**It fails when:** An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold.
**Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### leakage_area
**In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
**More detail:** The function first finds the flow at the reference pressure `dp_ref`. It then gives the area of an ideal round hole that passes this flow at the same pressure. The formula is `c × dp_ref^n × sqrt(rho / (2 × dp_ref)) / cd`. The [discharge coefficient](https://en.wikipedia.org/wiki/Discharge_coefficient) `cd` is 1 for an effective leakage area. For `c` 0.01, `n` 0.5, `dp_ref` 4 Pa, `rho` 1.2 kg/m^3 and `cd` 1, the result is about 0.0077 m^2.
**How it fits:** Get `c` and `n` from [power_law_fit](#power_law_fit). [power_law_flow](#power_law_flow) gives the flow itself. With `cd` 1, the area is the kind of value that the `ela` input of [sherman_grimsrud_flow](#sherman_grimsrud_flow) expects, when the units agree.
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dp_ref` (reference pressure difference, greater than 0, for example 4 Pa), `rho` (air density, greater than 0) and `cd` (discharge coefficient, greater than 0; use 1 for an effective leakage area).
**Result:** An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
**It fails when:** An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold.
**Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### superpose_flows
**In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
**More detail:** The stack effect and the wind work at the same time, and their flows do not simply add. The function adds the two flows after it raises each to the power `1/n`. It also adds an interaction term with the factor `b`, and it raises the sum to the power `n`. With no wind the result is `q_stack`. For `n` 0.5, `b` 0 and flows of 0.03 and 0.04, the result is 0.05. A negative sum inside the power gives an error.
**How it fits:** Get the flows from [power_law_flow](#power_law_flow) with the pressures of [stack_pressure](#stack_pressure) and [wind_pressure](#wind_pressure). [enhanced_flow](#enhanced_flow) does both effects in one model.
**Inputs:** `q_stack` (flow from the stack effect, at least 0), `q_wind` (flow from the wind, at least 0, same unit), `n` (flow exponent, greater than 0 and at most 1) and `b` (interaction factor, finite, your own choice).
**Result:** The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
**It fails when:** An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the sum inside the power is negative or the result is too large to hold.
**Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

## Air infiltration

### sherman_grimsrud_flow
**In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
**More detail:** This is the basic model of [air infiltration](https://en.wikipedia.org/wiki/Infiltration_(HVAC)) of Sherman and Grimsrud. The flow is `ela × sqrt(c_stack × |dt| + c_wind × wind^2)`. The first term under the root is the stack effect, and the second is the wind. The sign of `dt` does not matter. The coefficients are your own input, and the units must agree with them. For `ela` 100, `dt` -16, wind 3 and both coefficients 1, the result is 500.
**How it fits:** Get the leakage area from [leakage_area](#leakage_area). With a fitted `c` and `n`, use [enhanced_flow](#enhanced_flow). Divide the flow by the volume with [air_changes_per_hour](#air_changes_per_hour).
**Inputs:** `ela` (effective leakage area, at least 0), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients for the stack and the wind effect, at least 0). All are finite and in units that agree with your coefficients.
**Result:** An air flow, in the flow unit of your coefficients.
**It fails when:** An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. It also fails when the result is not finite.
**Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### enhanced_flow
**In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
**More detail:** This is the enhanced model of [air infiltration](https://en.wikipedia.org/wiki/Infiltration_(HVAC)). It uses a flow coefficient `c` and an exponent `n`. The stack flow is `qs = c × c_stack × |dt|^n`. The wind flow is `qw = c × c_wind × (shelter × wind)^(2n)`. The result is `sqrt(qs^2 + qw^2)`. For `c` 0.05, `n` 0.5, `dt` 16, wind 3 and the other three inputs 1, `qs` is 0.2, `qw` is 0.15 and the result is 0.25.
**How it fits:** Get `c` and `n` from [power_law_fit](#power_law_fit). Without them, use [sherman_grimsrud_flow](#sherman_grimsrud_flow) with a leakage area. [superpose_flows](#superpose_flows) is another way to join the two effects. Divide the flow by the volume with [air_changes_per_hour](#air_changes_per_hour).
**Inputs:** `c` (flow coefficient, at least 0), `n` (exponent, greater than 0 and at most 1), `dt` (indoor minus outdoor temperature, can be negative), `wind` (wind speed, at least 0), `c_stack` and `c_wind` (your coefficients, at least 0) and `shelter` (how much nearby objects slow the wind, at least 0). All are finite.
**Result:** An air flow, in the flow unit of `c`.
**It fails when:** An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. It also fails when the result is not finite.
**Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### air_changes_per_hour
**In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
**More detail:** The result is `3600 × flow / volume`. The factor 3600 turns seconds into hours. For a flow of 0.05 m^3/s in a house of 360 m^3, the result is 0.5 air changes per hour. Because the volume is in the divisor, you can compare leaks of buildings of different size.
**How it fits:** Get the flow from [power_law_flow](#power_law_flow), [sherman_grimsrud_flow](#sherman_grimsrud_flow) or [enhanced_flow](#enhanced_flow). [air_changes_per_hour_batch](#air_changes_per_hour_batch) does many buildings at once.
**Inputs:** `flow` (air flow per second, at least 0, for example in m^3/s) and `volume` (volume of the building, greater than 0, same volume unit, for example in m^3).
**Result:** Air changes per hour.
**It fails when:** `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. It also fails when the result is not finite.
**Method:** It multiplies the flow by 3600 seconds and divides by the volume.

## Batch functions

The batch functions are in the Rust library only. Each takes slices and writes one result for each lane. Each lane has the bits or the error of the scalar function. A slice of the wrong length gives a length error and nothing is written.

### balance_point_batch
**In plain words:** Runs `balance_point` over many inputs in one call.
**More detail:** The function runs [balance_point](#balance_point) for each lane (each position in the slices) and writes one result for each lane. A lane has the same bits, or the same error, as a single call. The slices must all have one length, or nothing is written. The code works in chunks of at most 64 lanes. For one lane with 21 degrees, 600 W and 200 W/K, the lane holds 18.
**How it fits:** Use it when you have many inputs, for example the rows of a table. For one input call [balance_point](#balance_point).
**Inputs:** `t_set`, `gains` and `ua` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `balance_point`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.
**Method:** Each lane calls `balance_point` in order, in chunks of at most 64 lanes.

### degree_day_energy_batch
**In plain words:** Runs `degree_day_energy` over many inputs in one call.
**More detail:** The function runs [degree_day_energy](#degree_day_energy) for each lane (each position in the slices) and writes one result for each lane. A lane has the same bits, or the same error, as a single call. The slices must all have one length, or nothing is written. The code works in chunks of at most 64 lanes. For one lane with 200 W/K, 2000 kelvin days and an efficiency of 0.8, the lane holds 12 000 000 Wh.
**How it fits:** Use it when you have many inputs, for example the rows of a table. For one input call [degree_day_energy](#degree_day_energy).
**Inputs:** `ua`, `degree_days` and `efficiency` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `degree_day_energy`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.
**Method:** Each lane calls `degree_day_energy` in order, in chunks of at most 64 lanes.

### ua_from_energy_batch
**In plain words:** Runs `ua_from_energy` over many inputs in one call.
**More detail:** The function runs [ua_from_energy](#ua_from_energy) for each lane (each position in the slices) and writes one result for each lane. A lane has the same bits, or the same error, as a single call. The slices must all have one length, or nothing is written. The code works in chunks of at most 64 lanes. For one lane with 12 000 000 Wh, 2000 kelvin days and an efficiency of 0.8, the lane holds 200 W/K.
**How it fits:** Use it when you have many inputs, for example the rows of a table. For one input call [ua_from_energy](#ua_from_energy).
**Inputs:** `energy`, `degree_days` and `efficiency` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `ua_from_energy`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.
**Method:** Each lane calls `ua_from_energy` in order, in chunks of at most 64 lanes.

### air_changes_per_hour_batch
**In plain words:** Runs `air_changes_per_hour` over many inputs in one call.
**More detail:** The function runs [air_changes_per_hour](#air_changes_per_hour) for each lane (each position in the slices) and writes one result for each lane. A lane has the same bits, or the same error, as a single call. The slices must all have one length, or nothing is written. The code works in chunks of at most 64 lanes. For one lane with 0.05 m^3/s and 180 m^3, the lane holds 1 air change per hour.
**How it fits:** Use it when you have many inputs, for example the rows of a table. For one input call [air_changes_per_hour](#air_changes_per_hour).
**Inputs:** `flow` and `volume` (slices of the same length) and `out` (a slice of results, same length).
**Result:** Each lane of `out` holds the result or the error of `air_changes_per_hour`.
**It fails when:** A slice has the wrong length. A lane fails when the scalar function fails.
**Method:** Each lane calls `air_changes_per_hour` in order, in chunks of at most 64 lanes.

### batch_kernel
**In plain words:** Tells you which kernel the batch functions run: `scalar`, `avx2` or `neon`.
**More detail:** The batch functions run on a kernel, which is a small loop. In the default build the kernel is `scalar`. With the `simd` feature, it can be `avx2` or `neon`, when the processor has it. The name is useful for logs and tests. The results do not depend on the kernel.
**How it fits:** Call it next to [balance_point_batch](#balance_point_batch) or any other batch function when you want to know which kernel runs.
**Inputs:** None.
**Result:** `scalar` when the `simd` feature is disabled or no supported SIMD kernel is available; `neon` when the `simd` feature is enabled and available on AArch64; `avx2` when the `simd` feature is enabled and available on another supported architecture.
**It fails when:** It does not fail.
**Method:** It reports the available SIMD kernel when the `simd` feature is enabled, or `scalar` otherwise.

## Blower-door fit

![Air flow against pressure difference: a curve q = 2 times dp to the power 0.5 with three measured points on it](../images/power-law.svg)

### power_law_fit
**In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
**More detail:** The [blower-door test](https://en.wikipedia.org/wiki/Blower_door) gives pairs of pressure difference and flow. The fit takes the logarithm of both and draws a straight line by [least squares](https://en.wikipedia.org/wiki/Least_squares). The slope of the line is `n`, and `c` is the flow at a pressure difference of 1. `r_squared` is the [coefficient of determination](https://en.wikipedia.org/wiki/Coefficient_of_determination): 1 means all points lie on the line. For the points (4, 4), (16, 8) and (64, 16), the fit gives `c` 2, `n` 0.5 and `r_squared` 1. The fitted `n` is not limited to 0 to 1, so check it before you call `power_law_flow`.
**How it fits:** Pass `c` and `n` to [power_law_flow](#power_law_flow), [leakage_area](#leakage_area) or [enhanced_flow](#enhanced_flow).
**Inputs:** `dp` (measured pressure differences, at least 2, all finite and greater than 0, not all equal) and `q` (measured flows in the same order, same length, all finite and greater than 0).
**Result:** A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
**It fails when:** There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. It also fails when a result is not finite.
**Method:** It fits a straight line through the logarithms of the points by least squares.

## One-node thermal model

![A one-node model with a resistance r to the outside, a heat capacity c and a heat input q, next to a two-node model with an air node and a mass node (illustration, not to scale)](../images/rc-models.svg)

### rc1_time_constant
**In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
**More detail:** The [time constant](https://en.wikipedia.org/wiki/Time_constant) is the product of the [thermal resistance](https://en.wikipedia.org/wiki/Thermal_resistance) `r` and the [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) `c`. After one time constant, the node covers about 63 percent (1 - 1/e) of the way to its final temperature. For `r` 0.005 K/W and `c` 2e6 J/K, the result is 10 000 s. A large resistance or a large capacity gives a slow node.
**How it fits:** Use it to choose a good step `dt` for [rc1_step](#rc1_step). [two_node_time_constants](#two_node_time_constants) is the same idea for two nodes.
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W) and `c` (heat capacity, greater than 0, for example in J/K).
**Result:** A time, in seconds when you use the units above.
**It fails when:** `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold.
**Method:** It multiplies the resistance by the heat capacity.

### rc1_steady
**In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
**More detail:** In the end, the node reaches a [steady state](https://en.wikipedia.org/wiki/Steady_state) where the heat that flows out equals the heat that comes in. The temperature is then `t_out + r × q`. For `r` 0.005 K/W, `t_out` -5 degrees and `q` 2000 W, the result is 5 degrees. The capacity `c` does not change the final value. It only changes the time to get there.
**How it fits:** [rc1_step](#rc1_step) moves a temperature toward this value. [rc1_time_constant](#rc1_time_constant) tells you how fast. For two nodes use [two_node_steady](#two_node_steady).
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `t_out` (outside temperature, finite) and `q` (heat input, finite, for example in W; negative means cooling).
**Result:** A temperature, in the unit of `t_out`.
**It fails when:** `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. It also fails when the result is too large to hold.
**Method:** It adds the resistance times the heat input to the outside temperature.

### rc1_step
**In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
**More detail:** The node follows a simple [lumped-element model](https://en.wikipedia.org/wiki/Lumped-element_model): one temperature, one resistance and one heat capacity. With constant `t_out` and `q`, the temperature after the step is `t_ss + (t0 - t_ss) × exp(-dt / (r × c))`. Here `t_ss` is the steady temperature. This is an [exponential decay](https://en.wikipedia.org/wiki/Exponential_decay) toward `t_ss`. The result is exact for the whole step, so a long step is as correct as a short one. After one time constant (`dt = r × c`), a node of 20 degrees next to 0 degrees reaches 20 × exp(-1), about 7.36 degrees.
**How it fits:** Use [rc1_steady](#rc1_steady) for the end value and [rc1_time_constant](#rc1_time_constant) for the speed. [rc1_heat_for_setpoint](#rc1_heat_for_setpoint) solves for the heat input. For air and mass as two nodes, use [two_node_step](#two_node_step).
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, at least 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `q` (heat input, for example in W). All are finite.
**Result:** The temperature at the end of the step, in the unit of `t0`.
**It fails when:** An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. It also fails when the result is not finite.
**Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### rc1_heat_for_setpoint
**In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
**More detail:** The function turns the formula of [rc1_step](#rc1_step) around. It solves for the constant heat input that moves the node from `t0` to `t_set` in one step. A negative result means that the room needs cooling. A very short `dt` needs a very large heat, which can overflow. For `r` 0.01 K/W, `c` 1e6 J/K, `dt` 600 s, `t0` 15 degrees, `t_out` 0 and `t_set` 20, a step with the result as `q` ends at 20 degrees.
**How it fits:** Check the result with [rc1_step](#rc1_step). Compare it with the steady heat that [rc1_steady](#rc1_steady) implies. For air and mass as two nodes, use [two_node_step](#two_node_step).
**Inputs:** `r` (thermal resistance, greater than 0, for example in K/W), `c` (heat capacity, greater than 0, for example in J/K), `dt` (length of the step, greater than 0, for example in s), `t0` (start temperature), `t_out` (outside temperature) and `t_set` (wanted temperature at the end). All are finite.
**Result:** A constant heat input, for example in W. A negative value means cooling.
**It fails when:** An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small.
**Method:** It reverses the step formula to solve for the heat input.

## Two-node thermal model

The three two-node functions use a `TwoNode` value. It has `c_air` and `c_mass` (heat capacities of the air and of the mass, greater than 0) and `g_air_out`, `g_air_mass` and `g_mass_out` (conductances, at least 0). Each node must have a path to the outside.

### two_node_steady
**In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
**More detail:** The model has an air node and a mass node, such as walls and furniture. Each has a heat balance: the heat that flows in must equal the heat that flows out. At the [steady state](https://en.wikipedia.org/wiki/Steady_state), this gives two linear equations, which the code solves in closed form. Each node needs a path to the outside, directly or through the other node. In the example of the repository, the mass node has no direct path (`g_mass_out` 0), but it joins the air node. With `g_air_out` 100 W/K, `g_air_mass` 500 W/K, `t_out` -5 degrees and 1000 W into the air, both temperatures are 5 degrees.
**How it fits:** [two_node_step](#two_node_step) moves the temperatures toward these values. [two_node_time_constants](#two_node_time_constants) says how fast. For one node use [rc1_steady](#rc1_steady).
**Inputs:** `net` (the `TwoNode` value), `t_out` (outside temperature), `q_air` (heat input to the air, for example in W) and `q_mass` (heat input to the mass, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures, in the unit of `t_out`.
**It fails when:** An input is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It solves the two heat balance equations of the nodes for the steady state.

### two_node_time_constants
**In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
**More detail:** Two coupled nodes have two ways to settle, one slow and one fast. The times are the inverse of the two [eigenvalues](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of the model, with the sign changed. The result is `[long, short]`. For two nodes that do not touch (`g_air_mass` 0) with 1e6 J/K and 100 W/K each, both times are 10 000 s. A heavy [thermal mass](https://en.wikipedia.org/wiki/Thermal_mass) gives a long time.
**How it fits:** Use it to choose the step of [two_node_step](#two_node_step). For one node use [rc1_time_constant](#rc1_time_constant).
**Inputs:** `net` (the `TwoNode` value, all fields finite).
**Result:** A pair `[long, short]` of times, in seconds when you use J/K and W/K.
**It fails when:** A field is not finite, a capacity is not greater than 0, or a conductance is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### two_node_step
**In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
**More detail:** The function uses the exact solution of the two linked equations over the step. This means that a long step is as correct as a short one. With constant `t_out`, `q_air` and `q_mass`, the temperatures move from `state` toward the steady values with the two [time constants](https://en.wikipedia.org/wiki/Time_constant) of the model. At equilibrium a step keeps the temperatures: in the example of the repository, `[5, 5]` stays `[5, 5]`. Each node must have a path to the outside, also when `dt` is 0.
**How it fits:** Get the end values from [two_node_steady](#two_node_steady) and the speeds from [two_node_time_constants](#two_node_time_constants). For one node use [rc1_step](#rc1_step).
**Inputs:** `net` (the `TwoNode` value), `dt` (length of the step, at least 0, for example in s), `state` (the start temperatures `[air, mass]`), `t_out` (outside temperature), `q_air` and `q_mass` (heat inputs, for example in W). All are finite.
**Result:** A pair `[air, mass]` of temperatures at the end of the step.
**It fails when:** An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. It also fails when a node has no path to the outside, or a result is not finite.
**Method:** It uses the exact solution of the two linked equations over the step.

## Native Ada stack functions

The native Ada power-law package provides both functions for `Float` and `Long_Float`:

- [`neutral_level`](../ada.md#neutral_level): `F32_Power_Law.Power_Law.Neutral_Level` and `F64_Power_Law.Power_Law.Neutral_Level` find the height where inside and outside pressures are equal.
- [`stack_flows`](../ada.md#stack_flows): `F32_Power_Law.Power_Law.Stack_Flows` and `F64_Power_Law.Power_Law.Stack_Flows` give each opening's flow and the total inflow.

The linked Ada entries give the inputs, units, limits, errors and checked examples.


## Uncertain inputs

The plain calls above need only numbers. To carry standard deviations, use the paired forms below.
For example, `balance_point(21.0, 600.0, 200.0)` becomes
`balance_point_u(Measured::exact(21.0), Measured::new(600.0, 10.0)?, Measured::new(200.0, 2.0)?)`.
A temperature standard deviation is a temperature difference. The result displays any warning.

The `_propagate` forms accept arrays in plain argument order and an optional correlation matrix,
and return the full gradient. All uncertainty calculations use f64; f32 nominal values keep the
plain f32 result bits. No function in these three groups has a jump on its valid domain.
A missing finite slope makes the single output unavailable. At smooth zero-slope joins,
the first-order std_dev is 0 at such a join although the real spread is a little above 0;
within 2 standard deviations of it, `_u` gives the near_limit warning that names the input.
### balance_point_u

**In plain words:** Carries input uncertainties through `balance_point`.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### balance_point_propagate

**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### degree_day_energy_u

**In plain words:** Carries input uncertainties through `degree_day_energy`.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### degree_day_energy_propagate

**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### ua_from_energy_u

**In plain words:** Carries input uncertainties through `ua_from_energy`.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### ua_from_energy_propagate

**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.

Positive denominators and nonnegative energy inputs warn when two standard deviations reach zero. There are no formula seams or jumps.
### hdd_single_triangle_u

**In plain words:** Carries input uncertainties through `hdd_single_triangle`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_single_triangle_u

**In plain words:** Carries input uncertainties through `cdd_single_triangle`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_single_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_double_triangle_u

**In plain words:** Carries input uncertainties through `hdd_double_triangle`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_double_triangle_u

**In plain words:** Carries input uncertainties through `cdd_double_triangle`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_double_triangle_propagate

**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_mean_u

**In plain words:** Carries input uncertainties through `hdd_mean`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_mean_propagate

**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_mean_u

**In plain words:** Carries input uncertainties through `cdd_mean`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_mean_propagate

**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_met_office_u

**In plain words:** Carries input uncertainties through `hdd_met_office`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### hdd_met_office_propagate

**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_met_office_u

**In plain words:** Carries input uncertainties through `cdd_met_office`.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### cdd_met_office_propagate

**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.

The daily temperature ordering limit and formula seams warn. Mean methods join at the daily mean; triangle methods join at each minimum and maximum; Met Office methods also join at the mean. Collapsed triangle or Met Office days can have unavailable direction-dependent slopes.
### sherman_grimsrud_flow_u

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### sherman_grimsrud_flow_propagate

**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### enhanced_flow_u

**In plain words:** Carries input uncertainties through `enhanced_flow`.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### enhanced_flow_propagate

**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### air_changes_per_hour_u

**In plain words:** Carries input uncertainties through `air_changes_per_hour`.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### air_changes_per_hour_propagate

**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### ach_from_decay_u

**In plain words:** Carries input uncertainties through `ach_from_decay`.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### ach_from_decay_propagate

**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### ach_from_constant_injection_u

**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.
### ach_from_constant_injection_propagate

**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.

Nonnegative inputs and positive denominators warn at zero; concentration differences warn at zero and the enhanced exponent also warns at one. Flow formulas have a seam at zero temperature difference, and unavailable infinite or direction-dependent slopes at zero driving flow. There are no jumps.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
