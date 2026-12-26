# Methods: series

Degree days from many values. Symbols: `temps` hourly temperatures, `base` the base temperature, `days` the
`[t_min, t_max]` pairs, `bin_temps` and `hours` the representative temperature and the hours of each bin. All
temperatures are in one unit. Sums run left to right in the float type, with no compensation; the tolerance of the
fixture rows was measured for this order.

## hdd_hourly

Heating degree days from hourly temperatures.

Definition: `hdd = sum(max(base - t, 0)) / 24`, the sum over the hourly samples. Each sample stands for one hour,
so the sum is in degree hours and the division by 24 gives degree days. Steps of the code: check that `temps` is not
empty and every value is finite (error name `temps`), check that `base` is finite (`base`); add `base - t` for each
`t` below the base; divide by 24. Range: `NoValue` when the result is not finite. Any number of hours is allowed.

## cdd_hourly

Cooling degree days from hourly temperatures.

Definition: `cdd = sum(max(t - base, 0)) / 24`. The code is the same as for `hdd_hourly` with the difference
`t - base`.

## degree_day_sum

The sum of the daily degree days of many days.

Definition: `sum over days of daily(t_min, t_max, base)`. `kind` (heating or cooling) and `method` (`Mean`,
`MetOffice` or `SingleSine`) choose one of the six daily functions: `hdd_mean`, `cdd_mean`, `hdd_met_office`,
`cdd_met_office`, `hdd_single_sine`, `cdd_single_sine`. Steps: an empty `days` is `InvalidInput` with the name
`days`; the daily function is called for each day in order, and the first error is returned (the daily function
checks the day and the base); the daily values are added; the sum must be finite, else `NoValue`. For one day the
result equals the daily function.

## temperature_bins

Counts hourly samples into equal-width temperature bins.

Definition: bin `j` (0 up to `n - 1`, `n` = the length of `hours`) holds the temperatures `t` with
`lowest + j * width <= t < lowest + (j + 1) * width`; the first bin also takes every `t` below its upper edge and the
last bin also takes every `t` from its lower edge up. Each sample adds 1 to the count of its bin; the counts
already in `hours` are kept. Steps: check `temps` (not empty, finite), `lowest` (finite), `width` (greater than 0),
`hours` (not empty, finite, not negative); compute every inner edge once and return `NoValue` when one is not
finite; then count. On an error `hours` is not changed.

## degree_days_from_bins

Degree days from bins of representative temperature and hours.

Definition: `dd = sum(hours_i * max(base - t_i, 0)) / 24`; for cooling the difference is `t_i - base`. The slices
must have the same length (error name `hours`). Steps: check `bin_temps` (finite), `hours` (finite, not negative),
the length, `base` (finite); add `h * d` for each bin with `d > 0`; divide by 24; `NoValue` when not finite.

## bin_energy

Heating energy from bins.

Derivation. In one bin the building at the balance temperature `balance` has a heat flow `ua * (balance - t)` when
`t` is below the balance temperature, and none otherwise. The fuel energy is the heat divided by the efficiency, and
the bin lasts `hours` hours, so `E = sum(hours_i * ua * max(balance - t_i, 0) / efficiency)`. The unit of the
result is the unit of `hours * ua * temperature` (for `ua` in W/K, `hours` in h and `balance` in K or deg C: Wh).
Steps: check the slices as in `degree_days_from_bins`, `ua` (finite, not negative), `balance` (finite), `efficiency`
(finite, greater than 0); add the terms with `balance > t`; `NoValue` when not finite.
