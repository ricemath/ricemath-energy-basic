# Methods: sine

Symbols: `t_min`, `t_max` lowest and highest temperature of the day, `base` the base temperature, `upper` the upper
cutoff, all in one unit. `mean = t_min / 2 + t_max / 2`, `amp = t_max / 2 - t_min / 2`. Inputs are checked first, in
the order of the arguments: `t_min` and `t_max` finite with `t_max >= t_min`; for the double sine then `t_min_next`
finite with `t_min_next <= t_max` (else `InvalidInput` with the name `t_min_next`); then `base` finite; for a cutoff
then `upper` finite and greater than `base`. A result that is not finite is `NoValue`.

Model of the day (the same for every function of this page). The temperature over one day is
`T(theta) = mean + amp * sin(theta)`, with `theta` over one period of length `2 pi`; it goes from `t_min` to `t_max`
and back. The degree days are the mean over the period of the part of `T` below the base (heating) or above the base
(cooling). The work of Baskerville and Emin (1969) names the single sine method and the work of Allen (1976) the
double sine method; neither was read, so the sections below derive the results from this model.

## hdd_single_sine

Derivation. Heating is `(1 / 2 pi) * integral of max(base - T, 0) d theta`. If `base >= t_max` the part is never
zero, and the mean of `base - T` is `base - mean`. If `base <= t_min` the part is always zero. Between, let
`s = (base - mean) / amp` (it is in (-1, 1)) and `th = asin(s)`. Then `base - T > 0` exactly for `theta` from
`-pi - th` to `th`, a length `pi + 2 th`. On that range
`integral of (base - mean - amp sin(theta)) d theta = (base - mean)(pi + 2 th) + amp (cos th - cos(pi + th))
= (base - mean)(pi + 2 th) + 2 amp cos th`. Divide by `2 pi`:
`hdd = ((base - mean)(pi/2 + th) + amp cos th) / pi`.
The code writes `cos th` as `sqrt((1 - s)(1 + s))`, which is equal to `sqrt(1 - s^2)` but does not lose digits
when `s` is near 1 or -1. Check: with `base = t_max`, `th = pi/2`, `cos th = 0` and the result is `base - mean`.
Range: the result is never negative; `NoValue` when not finite.

## cdd_single_sine

Derivation. Cooling is the mean of `max(T - base, 0)`. If `base <= t_min` it is `mean - base`; if `base >= t_max` it
is 0. Between, `T > base` exactly for `theta` from `th` to `pi - th`, a length `pi - 2 th`, and
`integral of (mean - base + amp sin(theta)) d theta = (mean - base)(pi - 2 th) + amp (cos th - cos(pi - th))
= (mean - base)(pi - 2 th) + 2 amp cos th`. Divide by `2 pi`:
`cdd = ((mean - base)(pi/2 - th) + amp cos th) / pi`, with `s`, `th` as above. Property used by the tests:
`hdd - cdd = base - mean`, because `max(x, 0) - max(-x, 0) = x`.

## hdd_double_sine

The double sine method takes the mean of two single sine days: the day from `t_min` to `t_max`, and the day from
`t_min_next` (the minimum of the next day) to `t_max`. `hdd = hdd_single_sine(t_min, t_max, base) / 2 +
hdd_single_sine(t_min_next, t_max, base) / 2`. This is the definition of the method in the code: the rising half
of the day uses `t_min`, the falling half uses `t_min_next`, and each half has the average of its sine day. The
code checks all inputs before it computes either part.

## cdd_double_sine

The same as `hdd_double_sine` with the cooling single sine: `cdd = (cdd_single_sine(t_min, t_max, base) +
cdd_single_sine(t_min_next, t_max, base)) / 2`, with each half weighted `0.5` as in the code.

## cdd_single_sine_horizontal

Cooling with the temperature capped at `upper` (a horizontal cutoff).

Derivation. The capped excess is `min(max(T - base, 0), upper - base) = max(T - base, 0) - max(T - upper, 0)`,
because `upper > base`. The mean over the period is `cdd(base) - cdd(upper)`, with `cdd` the function
`cdd_single_sine`. The code computes the two single sine values in the order base, upper and subtracts them. The
result is between 0 and `upper - base`. For `upper >= t_max` it is the ordinary cooling value.

## cdd_single_sine_vertical

Cooling where the periods with `T` above `upper` give nothing (a vertical cutoff).

Derivation. Start from the horizontal value. In the periods with `T > upper` the horizontal value counts
`upper - base` for each; the vertical value counts 0. So `vertical = horizontal - (upper - base) * f`, where `f`
is the fraction of the period with `T > upper`. For `upper >= t_max`, `f = 0`. For `upper < t_min`, `f = 1`. In
between `T > upper` exactly for `theta` from `th_u` to `pi - th_u` with `th_u = asin((upper - mean) / amp)`, so
`f = (pi - 2 th_u) / (2 pi) = (pi/2 - th_u) / pi`. The code has the same three cases. Check: for `upper = t_min`
`th_u = -pi/2` and `f = 1`.

## cdd_double_sine_horizontal

The mean of two horizontal cutoff days: `cdd_double_sine_horizontal = (H(t_min) + H(t_min_next)) / 2`, where `H(m)`
is the horizontal value of the day from `m` to `t_max`. The weights are `0.5`. All inputs, including
`t_min_next <= t_max`, are checked first, then `upper > base`.

## cdd_double_sine_vertical

The same with the vertical value: `(V(t_min) + V(t_min_next)) / 2`, where `V(m)` is the vertical value of the day
from `m` to `t_max`; the derivation of `cdd_single_sine_vertical` applies to each half.
