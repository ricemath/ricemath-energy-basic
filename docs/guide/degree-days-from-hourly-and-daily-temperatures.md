# Sum degree days from hourly or daily temperatures

Compute heating and cooling degree days (°C·day or °F·day) from hourly temperatures with `hdd_hourly` and `cdd_hourly`, or from daily extrema with `degree_day_sum`. Hourly sums count each sample as one hour and divide degree hours by 24.

## Compute a series total

Run this body in a function returning `Result<(), Error>`. It prints hourly heating and cooling totals and a daily mean-method heating total.

```rust
use ricemath_energy_basic::{DailyMethod, DegreeDayKind, Error};
use ricemath_energy_basic::{cdd_hourly, degree_day_sum, hdd_hourly};
let hours = [10.0_f64; 24]; // °C, one sample per hour
let days = [[10.0, 10.0]]; // °C, [minimum, maximum] per day
let base = 18.0; // °C
let heating = hdd_hourly(&hours, base)?;
let cooling = cdd_hourly(&hours, base)?;
let daily = degree_day_sum(&days, base, DegreeDayKind::Heating, DailyMethod::Mean)?;
println!("Hourly HDD {heating}, CDD {cooling}; daily mean HDD {daily} °C·day");
assert_eq!(heating.to_bits(), daily.to_bits());
Ok::<(), Error>(())
```

## Inputs and units

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `temps` | °C or °F; hourly samples | Nonempty; every element finite | `InvalidInput` named `temps` |
| `days` | Same scale; daily `[minimum, maximum]` | Nonempty; finite extrema; minimum <= maximum | `InvalidInput`: `days`, `t_min`, or `t_max` |
| `base` | Same temperature scale | Any finite value | `InvalidInput` named `base` |
| `kind` | Selector | `DegreeDayKind::Heating` or `Cooling` | No numeric range |
| `method` | Selector | `DailyMethod::Mean`, `MetOffice`, or `SingleSine` | No numeric range |

## Errors and how to handle them

Use `?` to propagate errors. For `Error::InvalidInput { name, reason }`, correct the named input or slice element. Empty slices are errors, not zero totals. `Error::NoValue { reason }` reports overflow. If matching the non-exhaustive `Error`, include a fallback arm.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `hdd_hourly` | 1.385 | 2.139 |
| `cdd_hourly` | 0.856 | 0.657 |
| `degree_day_sum` | 0.175 | 0.205 |

Values come from the [validation report](../validation-report.json). `worst` is error divided by epsilon times the fixture scale, as defined in [PLAN C8](../../PLAN.md#design-points). These are fixture results, not a universal relative-error bound. The [series spec](../../spec/series.yaml) records route O and property tests; there is no route X comparison.

## Pitfalls with sampling and f32 sums

Do not pass irregular samples or daily means as hourly data. Any nonempty hour count is allowed; do not divide the result by 24 again. Daily sums support the three selector methods above; double sine requires a separate call with the next minimum. Sums run left to right without compensation in the chosen type. Long `f32` sums can lose small increments or overflow; consider `f64`. A base equal to a sample is valid and adds zero for that sample.

## Related functions and guides

Compare the [daily methods](daily-heating-and-cooling-degree-days.md), use [Erbs](monthly-degree-days-erbs.md) for monthly statistics, or compute [energy from the total](balance-temperature-and-degree-day-energy.md). See the series spec for `hdd_hourly`, `cdd_hourly`, and `degree_day_sum` signatures.
