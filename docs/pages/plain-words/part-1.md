# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### hdd_single_triangle

**In plain words:** Gives a daily measure of cold for heating, assuming temperature rises and falls along straight lines between the daily low and high. Use it to compare cold days from weather records.

### cdd_single_triangle

**In plain words:** Gives a daily measure of warmth for cooling, with straight temperature rises and falls between the daily low and high. Use it to compare warm days when you only have daily weather extremes.

### hdd_double_triangle

**In plain words:** Gives a heating measure that allows the next morning to have a different low, with straight temperature changes around the shared high. Use it with weather records when successive mornings differ.

### cdd_double_triangle

**In plain words:** Gives a cooling measure from straight temperature changes that join a daily high to different morning lows. Use it to include the next morning in a warm day's estimate.

### degree_day_regression

**In plain words:** Finds how energy use relates to cold or warmth at a chosen temperature threshold, including use unrelated to weather and how well the relationship fits. Use it to study building energy records for equal periods.

### variable_base_fit

**In plain words:** Finds a temperature threshold and an energy relationship that best fit the records within your search range. Use it when building energy records are available but the temperature where heating or cooling starts is unknown.

### ach_from_decay

**In plain words:** Tells how quickly room air is replaced from a fall in the amount of a well mixed test gas between readings. Use it for an air exchange test, accounting for the gas already outdoors.

### ach_from_decay_series

**In plain words:** Finds an air replacement rate by fitting a trend through several test gas readings over time. Use it when an air exchange test records a series rather than just a starting and ending reading.

### ach_from_constant_injection

**In plain words:** Gives an air replacement rate from a steady supply of test gas and its steady amount in a room of known size. Use it when gas is supplied continuously rather than left to fade away.

### hdd_monthly_hitchin

**In plain words:** Gives an estimate of a month's accumulated cold for heating from its average temperature, length and a chosen adjustment. Use it when weather records give monthly averages rather than daily readings.

### cdd_monthly_hitchin

**In plain words:** Gives an estimate of a month's accumulated warmth for cooling from its average temperature, length and a chosen adjustment. Use it to assess warm weather from monthly records without daily temperatures.

### degree_days_hitchin_months

**In plain words:** Adds monthly estimates of cold for heating or warmth for cooling into a total. Use it to cover a season from monthly average temperatures and month lengths, using the same temperature threshold and adjustment throughout.

### wind_speed_power_law

**In plain words:** Gives wind speed at another height using a chosen rule for how speed changes with height. Use it when a wind measurement was taken above or below the part of a building you are studying.

### wind_speed_log_law

**In plain words:** Gives wind speed at another height using a curved height profile shaped by ground roughness. Use it for building wind estimates when you have a roughness description and both heights are above that roughness length.

### wind_speed_site

**In plain words:** Gives an estimated wind speed at a site from a weather station reading, allowing different height profiles at each place. Use it when the station and the building have different surroundings.

### wind_pressure_at_height

**In plain words:** Gives wind pressure at a chosen height after adjusting a measured wind speed for height. Use it when estimating wind pressure on a building from a reading taken at a different height.

### neutral_level

**In plain words:** Finds the height where indoor and outdoor pressure match as a temperature difference drives air through openings. Use it when studying air leaks at different heights in a room or building treated as a single space.

### stack_flows

**In plain words:** Gives the air flow through each opening and the total air entering because indoor and outdoor temperatures differ. Use it to see which building openings admit air and which let it leave.

### rc1_simulate

**In plain words:** Gives a sequence of indoor temperature estimates from changing outdoor temperatures and heat supplies, treating the building as a single heat store. Use it to follow a building through a schedule of equal time steps.

### rc1_heat_for_setpoints

**In plain words:** Finds the steady heat supply needed during each time step to reach each requested indoor temperature, treating the building as a single heat store. Use it to explore a heating or cooling schedule.

### two_node_simulate

**In plain words:** Gives separate temperature histories for indoor air and a building's heat store as weather and heat supplies change. Use it when a building model needs to distinguish the air from the material that stores heat.

### temperature_bins

**In plain words:** Counts hourly weather readings into temperature ranges, adding to any counts already there and putting extremes in the end ranges. Use it to turn a long weather record into a shorter table of hours.

### degree_days_from_bins

**In plain words:** Gives accumulated cold for heating or warmth for cooling from temperature ranges and the hours spent in them. Use it when a weather summary lists hours at representative temperatures instead of individual readings.

### bin_energy

**In plain words:** Gives estimated heating energy from hours at different temperatures, allowing for building heat loss and heating efficiency. Use it to turn a table of weather hours into an energy estimate for a building.

### cdd_single_sine_horizontal

**In plain words:** Gives a daily warmth measure with a smooth temperature rise and fall, treating temperatures above a chosen ceiling as equal to that ceiling. Use it when a weather calculation should limit the contribution of extreme heat.

### cdd_single_sine_vertical

**In plain words:** Gives a daily warmth measure with a smooth temperature rise and fall, leaving out times hotter than a chosen ceiling. Use it when very hot periods should contribute nothing to a weather calculation.

### cdd_double_sine_horizontal

**In plain words:** Gives a warmth measure with smooth temperature changes and different morning lows, counting heat above a chosen ceiling only up to that ceiling. Use it when weather records include the next morning and extreme heat should be capped.

### cdd_double_sine_vertical

**In plain words:** Gives a warmth measure with smooth temperature changes and different morning lows, excluding times above a chosen ceiling. Use it when weather records include the next morning and very hot periods should be left out.
