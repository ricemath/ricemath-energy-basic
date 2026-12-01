# Compute daily heating and cooling degree days

Compute daily heating degree days (HDD) and cooling degree days (CDD), in °C·day or °F·day, from daily minimum and maximum temperatures. Choose the mean, UK Met Office, Baskerville–Emin single sine, or Allen double sine method.

## Compute degree days from daily extrema

Run this body in a function returning `Result<(), Error>`. It prints all four methods in the same order for heating and cooling.

```rust
use ricemath_energy_basic::{Error, cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
use ricemath_energy_basic::{
    cdd_double_sine, cdd_single_sine, hdd_double_sine, hdd_single_sine,
};
let (minimum, maximum, next_minimum, base) = (5.0_f64, 20.0, 6.0, 15.5); // °C
let heating = [
    hdd_mean(minimum, maximum, base)?,
    hdd_met_office(minimum, maximum, base)?,
    hdd_single_sine(minimum, maximum, base)?,
    hdd_double_sine(minimum, maximum, next_minimum, base)?,
];
let cooling = [
    cdd_mean(minimum, maximum, base)?,
    cdd_met_office(minimum, maximum, base)?,
    cdd_single_sine(minimum, maximum, base)?,
    cdd_double_sine(minimum, maximum, next_minimum, base)?,
];
println!("Mean, Met Office, single sine, double sine: HDD {heating:?}, CDD {cooling:?} °C·day");
assert!(
    heating
        .iter()
        .chain(&cooling)
        .all(|dd| dd.is_finite() && *dd >= 0.0)
);
Ok::<(), Error>(())
```

## Inputs and units

All numeric inputs must be finite. The crate converts no units.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `t_min`, `t_max` | °C or °F | `t_min <= t_max`; either may be negative | `InvalidInput` |
| `t_min_next` (double sine) | Same temperature scale | `t_min_next <= t_max` | `InvalidInput` |
| `base` | Same temperature scale | Any finite value | `InvalidInput` |

## Errors and how to handle them

Propagate failures with `?`, as above, or match `Error::InvalidInput { name, reason }` to correct the named input. `Error::NoValue { reason }` means no finite result, including overflow. `Error` is non-exhaustive: include a fallback arm when matching it.

## Accuracy in the validation fixtures

The [report](../validation-report.json) gives `worst` for heating/cooling respectively:

| Method | f64 | f32 |
|---|---|---|
| Mean | 0.000 / 0.317 | 0.000 / 0.238 |
| Met Office | 0.000 / 0.317 | 0.000 / 0.238 |
| Single sine | 0.122 / 0.317 | 0.081 / 0.238 |
| Double sine | 0.076 / 0.104 | 0.095 / 0.047 |

`worst` is error divided by epsilon times the fixture scale; [PLAN C8](../../PLAN.md#design-points) defines that scale. These are fixture results, not a universal relative-error bound. Met Office has no route X comparison. [Daily](../../spec/daily.yaml) and [sine](../../spec/sine.yaml) specs record the methods and validation; method citations have `read: none`.

## Pitfalls at the base and at numeric limits

Keep the base and extrema on the same temperature scale. Equal extrema are allowed. Bases at an extremum or the mean are valid; fixtures also test nearby values. Double sine needs the next day's minimum, which must not exceed this day's maximum. Choose `f64` when `f32` precision or range is insufficient; valid finite inputs can still overflow.

## Related functions and guides

Use [hourly or daily sums](degree-days-from-hourly-and-daily-temperatures.md) for a series, [Erbs monthly estimates](monthly-degree-days-erbs.md) for monthly statistics, and [degree-day energy](balance-temperature-and-degree-day-energy.md) to convert HDD to energy. The specs above list all eight daily functions.
