# Methods: monthly

Symbols: `t_mean` mean temperature of the month, `sigma` standard deviation of the daily mean temperatures, `days`
number of days, `base` base temperature. The functions below are open gaps: no work was read.

## hdd_monthly_erbs

Code steps: check `t_mean` finite, `sigma > 0`, `base` finite, `days > 0`. `rn = sqrt(days)`,
`h = (base - t_mean) / (sigma rn)`, `x = ln(1 + exp(-2 * 1.698 * |h|)) / 3.396`, `br = h + x` if `h > 0` else `x`,
`dd = sigma * days * rn * br`. This is `h/2 + ln(2 cosh(a h)) / (2a)` with `a = 1.698`, written so that a large `|h|`
does not cancel. Erbs et al. (1983) is the named source; it was not read.

## cdd_monthly_erbs

The same steps with `h = (t_mean - base) / (sigma rn)`. Heating minus cooling is `days * (base - t_mean)`.

## hdd_monthly_hitchin

With `x = base - t_mean` and the caller's `k > 0`: `x > 0`: `days * x / (1 - exp(-k x))`; `x < 0`:
`days * |x| * exp(k x) / (1 - exp(k x))`; `x = 0`: `days / k`. Result must be finite, else `NoValue`.
The formula is published in Hitchin (1983); the work was not read.

## cdd_monthly_hitchin

The same with `x = t_mean - base`.

## degree_days_hitchin_months

Sums the Hitchin value of each `[t_mean, days]` pair from left to right for heating or cooling. An empty list is
`InvalidInput` for `months`; a sum that is not finite is `NoValue`.
