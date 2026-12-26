# Methods: daily

Symbols: `t_min`, `t_max` lowest and highest temperature of the day, `base` the base temperature, all in one unit.
Inputs are checked first: all finite, `t_max >= t_min`; for the double triangle also `t_min_next <= t_max`.

## hdd_mean

Heating degree days of one day from the daily mean.

Definition: the mean is `m = t_min / 2 + t_max / 2` and `hdd = max(base - m, 0)`. The code forms the mean
as the sum of the two halves, so it does not overflow.

## cdd_mean

Cooling degree days of one day from the daily mean.

Definition: `cdd = max(m - base, 0)` with `m` as in `hdd_mean`.

## hdd_single_triangle

Heating degree days when the day rises in a straight line from `t_min` to `t_max` and falls back in a straight line.

Derivation. Cooling area first. The temperature rises linearly over half a day and falls linearly over the other
half. The area above `base` (in degree days) is the same for both halves. On the rising half, if `base <= t_min` the
area is the whole trapezoid, `(t_min + t_max) / 2 - base` per day. If `base >= t_max` the area is 0. Between, the part
above base is a triangle of height `t_max - base`, whose base length is the fraction `(t_max - base) / (t_max - t_min)`
of the half day: area `= (t_max - base)^2 / (2 (t_max - t_min))` per day (the two halves give the same value).
Heating is the same area on the reflected temperatures `-t_max`, `-t_min` and `-base`. The code computes this with
the helper `triangle`. Range: `NoValue` when the result is not finite.

## cdd_single_triangle

Cooling degree days for the same day shape. It is the cooling area derived in `hdd_single_triangle`:
`triangle(t_min, t_max, base)`.

## hdd_double_triangle

Heating degree days when the day rises from `t_min` to `t_max` and falls to the next minimum `t_min_next`.

Derivation: the rising half has the area of `hdd_single_triangle` with `t_min`; the falling half has the area with
`t_min_next` in its place. Each half counts for half a day, so the result is `triangle(-t_max, -t_min, -base) / 2 +
triangle(-t_max, -t_min_next, -base) / 2`. The extra range rule: `t_min_next` finite and at most `t_max`.

## cdd_double_triangle

The cooling form of `hdd_double_triangle`: `triangle(t_min, t_max, base) / 2 + triangle(t_min_next, t_max, base) / 2`.

## hdd_met_office

Heating degree days by four cases. The code does not derive it from a source; it does this:

1. `t_max <= base`: `base - mean`.
2. else `mean <= base`: `(base - t_min) / 2 - (t_max - base) / 4`.
3. else `t_min < base`: `(base - t_min) / 4`.
4. else 0.

`mean` is `t_min / 2 + t_max / 2`. The four cases join without a jump. No work is named: no source was read.

## cdd_met_office

The mirror of `hdd_met_office`: `t_min >= base`: `mean - base`; else `mean >= base`:
`(t_max - base) / 2 - (base - t_min) / 4`; else `t_max > base`: `(t_max - base) / 4`; else 0.
