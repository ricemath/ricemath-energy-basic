# Compute air leakage from stack and wind pressure

Compute signed stack and wind pressure differences (Pa), power-law air leakage (m³/s), reference leakage area (m²), and Walker–Wilson flow superposition with caller-supplied coefficients in SI units.

## Compute pressures, leakage flow, and reference area

Run this body in a function returning `Result<(), Error>`. The interaction and discharge coefficients are illustrative caller inputs.

```rust
use ricemath_energy_basic::{
    Error, leakage_area, power_law_flow, stack_pressure, superpose_flows, wind_pressure,
};
let stack = stack_pressure(1.2_f64, 9.81, 3.0, 293.15, 273.15)?; // kg/m³, m/s², m, K, K
let wind = wind_pressure(1.2, -0.5, 3.0)?; // kg/m³, pressure coefficient, m/s
let (c, n) = (0.01, 0.65); // m³/s/Paⁿ, dimensionless
let qs = power_law_flow(c, n, stack)?;
let qw = power_law_flow(c, n, wind)?;
let combined = superpose_flows(qs.abs(), qw.abs(), n, 0.0)?;
let area = leakage_area(c, n, 4.0, 1.2, 1.0)?; // Pa, kg/m³, discharge coefficient
println!("Stack {stack} Pa, wind {wind} Pa, combined {combined} m³/s, area {area} m²");
assert!(qs > 0.0 && qw < 0.0 && area > 0.0);
assert!(matches!(
    superpose_flows(1.0, 1.0, 0.5, -3.0),
    Err(Error::NoValue { .. })
));
Ok::<(), Error>(())
```

## Inputs and units

All numeric inputs must be finite. These units form one consistent example system.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `rho_out`, `rho` | kg/m³ | > 0 | `InvalidInput` |
| `g` | m/s² | > 0 | `InvalidInput` |
| `height` | m from neutral pressure plane | Either sign | `InvalidInput` |
| `t_in`, `t_out` | Absolute K | > 0 | `InvalidInput` |
| `cp`, `b` | Dimensionless pressure / interaction coefficient | Either sign | `InvalidInput` |
| `speed` | m/s | >= 0 | `InvalidInput` |
| `c`, `n` | m³/s/Paⁿ, dimensionless | c >= 0; 0 < n <= 1 | `InvalidInput` |
| `dp`, `dp_ref` | Pa | dp either sign; dp_ref > 0 | `InvalidInput` |
| `cd` | Dimensionless discharge coefficient | > 0 | `InvalidInput` |
| `q_stack`, `q_wind` | m³/s | >= 0 | `InvalidInput` |

## Errors and how to handle them

Propagate errors with `?`, or correct the first argument named by `Error::InvalidInput { name, reason }`. `Error::NoValue { reason }` reports overflow or a negative inner sum in superposition. Include a fallback arm when matching the non-exhaustive error enum.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `stack_pressure` | 0.031 | 0.034 |
| `wind_pressure` | 0.152 | 0.040 |
| `power_law_flow` | 0.189 | 0.100 |
| `leakage_area` | 0.235 | 0.102 |
| `superpose_flows` | 0.391 | 0.391 |

The [report](../validation-report.json) measures error divided by epsilon times the fixture scale; see [PLAN C8](../../PLAN.md#design-points). These are fixture results, not a universal relative-error bound or validation against measured buildings. The [spec](../../spec/power_law.yaml) records citations as `read: none`. The Walker–Wilson form was written from memory; route X has no superposition comparison.

## Pitfalls with signed flows and f32 limits

Stack pressure requires absolute temperatures, not °C. Height is relative to the neutral pressure plane. `power_law_flow` preserves the pressure sign; superposition takes nonnegative flow magnitudes and a caller-chosen interaction factor. Taking magnitudes does not determine that factor or model pressure cancellation. The leakage area depends on reference pressure and discharge coefficient; do not substitute it into another model without matching conventions. Intermediate powers can overflow with finite inputs, especially in `f32`.

## Related functions and guides

Estimate `c` and `n` with [blower-door fitting](blower-door-power-law-fit.md). Use [infiltration models and ACH](infiltration-and-air-changes-per-hour.md) for weather-driven flow estimates and volume conversion. See [all guides](index.md).
