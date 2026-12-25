# Methods: infiltration

The stack and wind coefficients and the shelter factor are caller inputs.

## sherman_grimsrud_flow

Flow `Q = ela * sqrt(c_stack * |dt| + c_wind * wind^2)`. The code checks `ela`, `wind`, `c_stack`, `c_wind` at least 0
and `dt` finite, then computes the formula in this order. `NoValue` if the result is not finite.
The model is attributed to Sherman and Grimsrud (1980); that work was not read.

## enhanced_flow

`qs = c * c_stack * |dt|^n`, `qw = c * c_wind * (shelter * wind)^(2 n)`, `Q = sqrt(qs^2 + qw^2)`, with `0 < n <= 1`.
The code checks `c`, `wind`, `c_stack`, `c_wind`, `shelter` at least 0 and `dt` finite. No source was read.

## air_changes_per_hour

Definition: air changes per hour is the volume flow per second times 3600 seconds, divided by the volume:
`ach = 3600 * flow / volume`. Range: `flow >= 0`, `volume > 0`.

## ach_from_decay

Derivation. A well-mixed volume `V` with air flow `Q` and outdoor level `c_out` obeys `V dC/dt = -Q (C - c_out)`.
With `a = Q / V` the solution is `C - c_out = (C0 - c_out) exp(-a t)`. Two readings `c0`, `c1` taken `dt` apart give
`a = ln((c0 - c_out) / (c1 - c_out)) / dt`. The code writes the logarithm as `ln_1p((c0 - c1) / (c1 - c_out))`, equal
and without loss of digits for close readings. Range: all finite, `dt > 0`, `c0 > c_out`, `c1 > c_out`.

## ach_from_decay_series

Derivation: by the solution above, `ln(C_i - c_out) = ln(C0 - c_out) - a t_i`, a straight line in time. The code fits
the line by least squares with centred sums and returns minus the slope: `a = -Stu / Stt` with `Stt = sum (t_i - mean t)^2`
and `Stu` the centred product sum of `t` and `ln(C - c_out)`. Range: at least 2 points, equal lengths, finite, every
reading above `c_out`, times not all equal.

## ach_from_constant_injection

Derivation. At steady state the injected tracer rate `rate` leaves with the air: `rate = Q (C - c_out)`, so
`Q = rate / (C - c_out)` and `a = Q / V = rate / ((C - c_out) V)`. The code computes
`rate / ((conc - c_out) * volume)`. Range: `rate > 0`, `volume > 0`, `conc > c_out`.
