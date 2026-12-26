# Methods: fit

## power_law_fit

Fits `q = c dp^n` to the points of a blower-door test.

Equation: with `x = ln dp` and `y = ln q`, a straight line `y = ln c + n x` is fitted by least squares:
`n = Sxy / Sxx`, `c = exp(mean y - n mean x)`, and `r_squared = Sxy^2 / (Sxx Syy)`. The formulas for n and C are
published in Kolsch and Walker (2021), eq. 2 to 5, p. 3; the r squared of a fit with an intercept is eq. 1065.602-14
of 40 CFR 1065.602. Both were read on 2026-12-25; nothing of their text is copied.

Steps of the code: check `dp.len() >= 2` and `q.len() == dp.len()`; check every `dp` and then every `q` is positive.
Pass 1 sums `ln dp` and `ln q` and forms the means. Pass 2 sums the centred products `Sxx`, `Sxy`, `Syy`.
`Sxx == 0` (all `dp` equal) is `NoValue`. `r_squared` is 1 when `Syy == 0`, else the smaller of the ratio and 1.
The centred second pass avoids the cancellation of the one-pass form. Errors are `InvalidInput` and `NoValue`.

## degree_day_regression

Fits `energy = intercept + slope * x` where `x` is the degrees below (heating) or above (cooling) the base.

Derivation. Let `x_i = max(base - t_i, 0)` (heating) or `max(t_i - base, 0)` (cooling). Least squares minimises
`sum (y_i - a - b x_i)^2`. Setting the derivatives in `a` and `b` to 0 gives the normal equations; their solution is
`b = Sxy / Sxx` and `a = mean y - b mean x` with centred sums. `r_squared = Sxy^2 / (Sxx Syy)`, 1 when `Syy = 0`.
Range: at least 3 points, equal lengths, finite values, finite base; `Sxx = 0` is `NoValue`. The code returns
`[intercept, slope, r_squared]`. Fels (1986) is named only as background and was not read.

## variable_base_fit

Finds the base with the best fit.

Steps of the code: check the inputs as in `degree_day_regression`, then `base_lo` and `base_hi` finite with
`base_hi > base_lo` and `steps >= 2`. Evaluate `r_squared` at `steps + 1` equal bases from `base_lo` to `base_hi`
(a base with no spread scores -1; the first largest wins). Then run 60 steps of a golden-section search on the two grid
intervals around the winner, clipped to the range. Return `[base, intercept, slope, r_squared]` at that base.
`NoValue` when no base has spread. The fit may not be unimodal, so a coarse grid can miss a narrow best base.
The idea of a variable base is described by Fels (1986), which was not read; the search is this repository's own.
