# Compute balance temperature and degree-day energy

Compute building balance-point temperature (°C), heating energy (Wh), and the heat loss coefficient UA (W/K) with `balance_point`, `degree_day_energy`, and `ua_from_energy`. The degree-day energy method uses mean gains to lower the setpoint to a balance temperature, then converts degree days to energy with the heat loss coefficient and efficiency.

## Compute a base, energy, and inverse UA

Run this body in a function returning `Result<(), Error>`. It prints the balance temperature, one day's HDD, input energy, and recovered UA.

```rust
use ricemath_energy_basic::{
    Error, balance_point, degree_day_energy, hdd_mean, ua_from_energy,
};
let (setpoint, gains, ua) = (21.0_f64, 600.0, 200.0); // °C, W, W/K
let base = balance_point(setpoint, gains, ua)?;
let dd = hdd_mean(5.0, 15.0, base)?; // °C extrema; result °C·day
let efficiency = 1.0; // ratio, not percent
let energy = degree_day_energy(ua, dd, efficiency)?; // Wh
let recovered = ua_from_energy(energy, dd, efficiency)?; // W/K
println!("Base {base} °C, HDD {dd} °C·day, energy {energy} Wh, UA {recovered} W/K");
assert_eq!(ua.to_bits(), recovered.to_bits());
Ok::<(), Error>(())
```

## Inputs and units

All numeric inputs must be finite. These units form one consistent example system.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `t_set` | °C | Any finite value | `InvalidInput` |
| `gains` | W | Any finite value, including negative | `InvalidInput` |
| `ua` | W/K | > 0 for balance; >= 0 for energy | `InvalidInput` |
| `degree_days` | °C·day | >= 0 for energy; > 0 for inverse UA | `InvalidInput` |
| `efficiency` | Ratio | > 0; may exceed 1 | `InvalidInput` |
| `energy` (inverse UA) | Wh | >= 0 | `InvalidInput` |

## Errors and how to handle them

Use `?` as above, or correct the argument named by `Error::InvalidInput { name, reason }`. Inverse UA requires positive degree days, even for zero energy. `Error::NoValue { reason }` means the computed value is not finite. Include a fallback arm when matching the non-exhaustive `Error`.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `balance_point` | 0.000 | 0.088 |
| `degree_day_energy` | 0.000 | 0.073 |
| `ua_from_energy` | 0.180 | 0.111 |

The [report](../validation-report.json) measures `worst` as error divided by epsilon times the fixture scale; [PLAN C8](../../PLAN.md#design-points) defines it. These are fixture results, not a universal relative-error bound or validation against building energy measurements. The [balance spec](../../spec/balance.yaml) records the equations, mpmath validation, coarse numpy checks, and inverse property tests.

## Pitfalls with energy units and f32 limits

Use W with W/K, or kW with kW/K throughout. The function already multiplies degree days by 24 to convert days to hours; W/K yields Wh, not kWh. Supply efficiency as a ratio, not a percentage. Zero gains return the setpoint; zero UA is allowed only for the energy calculation. Finite inputs can overflow, especially with `f32`; use `f64` when its precision or range is needed. Compute degree days against the chosen balance temperature.

## Related functions and guides

Obtain degree days from [daily extrema](daily-heating-and-cooling-degree-days.md), [hourly or daily series](degree-days-from-hourly-and-daily-temperatures.md), or [Erbs monthly estimates](monthly-degree-days-erbs.md). The balance spec lists all three balance and energy functions; the example also calls `hdd_mean` from the daily guide.
