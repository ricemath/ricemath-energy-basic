# Estimate monthly degree days with Erbs

Estimate monthly heating and cooling degree days (°C·day or °F·day) with the Erbs, Klein and Beckman method from monthly mean temperature and the standard deviation of daily mean temperatures. Use `hdd_monthly_erbs` for heating and `cdd_monthly_erbs` for cooling.

## Compute monthly heating and cooling totals

Run this body in a function returning `Result<(), Error>`. It prints both monthly totals.

```rust
use ricemath_energy_basic::{Error, cdd_monthly_erbs, hdd_monthly_erbs};
let (mean, sigma, base, days) = (-12.0_f64, 1.0, 18.0, 30.0); // °C, K, °C, days
let heating = hdd_monthly_erbs(mean, sigma, base, days)?;
let cooling = cdd_monthly_erbs(mean, sigma, base, days)?;
println!("Erbs HDD {heating}, CDD {cooling} °C·day for the month");
assert!((heating - cooling - days * (base - mean)).abs() <= f64::EPSILON * heating);
Ok::<(), Error>(())
```

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `t_mean` | °C or °F | Any finite monthly mean | `InvalidInput` named `t_mean` |
| `sigma` | Temperature difference: K or °F interval | Finite and > 0; standard deviation of daily means | `InvalidInput` named `sigma` |
| `base` | Same temperature scale as mean | Any finite value | `InvalidInput` named `base` |
| `days` | Days | Finite and > 0; real values allowed | `InvalidInput` named `days` |

A kelvin interval equals a Celsius interval; Fahrenheit intervals require a consistent conversion.

## Errors and how to handle them

Propagate errors with `?`, or correct the input named by `Error::InvalidInput { name, reason }`. Zero standard deviation is rejected. `Error::NoValue { reason }` reports a result that overflows. Include a fallback arm when matching the non-exhaustive `Error`.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `hdd_monthly_erbs` | 0.320 | 0.384 |
| `cdd_monthly_erbs` | 0.388 | 0.310 |

The [report](../validation-report.json) measures `worst` as error divided by epsilon times the fixture scale; see [PLAN C8](../../PLAN.md#design-points). These are fixture results, not a universal relative-error bound or an accuracy claim for measured weather. The [monthly spec](../../spec/monthly.yaml) records mpmath checks and a coarse numpy comparison of the same form. Its Erbs citation has `read: none`; the form was written from memory.

## Pitfalls with statistics and f32 limits

Pass standard deviation, not variance or the spread of hourly temperatures. The result already covers `days`; do not multiply by the month length again. The implementation uses a stable logarithmic form at large normalized temperature differences. Very small positive `sigma` and extreme finite inputs still need care: `f32` has less precision and range than `f64`, and overflow can return `NoValue`. A mean equal to the base is valid and does not imply zero heating and cooling totals.

## Related functions and guides

With measurements, use [hourly or daily sums](degree-days-from-hourly-and-daily-temperatures.md) or [daily extrema](daily-heating-and-cooling-degree-days.md). Use [balance temperature and energy](balance-temperature-and-degree-day-energy.md) to select a base and convert degree days to energy. The monthly spec links both heating and cooling functions.
