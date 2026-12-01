# Compute infiltration and air changes per hour

Compute building air infiltration flow and air changes per hour (ACH, h⁻¹) with the Sherman–Grimsrud (basic LBL) model or the enhanced model. Flow units follow your coefficients; `air_changes_per_hour` takes volume per second and returns h⁻¹.

## Compute flow and convert it to ACH

Run this body in a function returning `Result<(), Error>`. The coefficients are illustrative inputs, not handbook values. Here they are chosen for flows in m³/s.

```rust
use ricemath_energy_basic::{
    Error, air_changes_per_hour, enhanced_flow, sherman_grimsrud_flow,
};
let basic = sherman_grimsrud_flow(0.01_f64, -16.0, 3.0, 1.0, 1.0)?;
let enhanced = enhanced_flow(0.01, 0.5, -16.0, 3.0, 1.0, 1.0, 1.0)?;
let volume = 300.0; // m³; both flows are m³/s with these illustrative coefficients
let ach = air_changes_per_hour(basic, volume)?;
println!("Basic {basic} m³/s, enhanced {enhanced} m³/s, basic ACH {ach} h⁻¹");
assert!(basic > 0.0 && enhanced > 0.0 && ach > 0.0);
assert!(matches!(
    air_changes_per_hour(basic, 0.0),
    Err(Error::InvalidInput { .. })
));
Ok::<(), Error>(())
```

## Inputs and units

All numeric inputs must be finite. Coefficient units must make each model's output a flow in your chosen units.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `ela` (basic model) | Area, e.g. m² | >= 0 | `InvalidInput` |
| `c` (enhanced model) | Flow coefficient, coefficient-dependent | >= 0 | `InvalidInput` |
| `n` (enhanced model) | Dimensionless | 0 < n <= 1 | `InvalidInput` |
| `dt` | Temperature difference, e.g. K | Either sign | `InvalidInput` |
| `wind` | Speed, e.g. m/s | >= 0 | `InvalidInput` |
| `c_stack`, `c_wind` | Model-specific coefficient units | >= 0 | `InvalidInput` |
| `shelter` (enhanced model) | Dimensionless wind multiplier | >= 0 | `InvalidInput` |
| `flow`, `volume` (ACH) | m³/s, m³, or matching volume units | flow >= 0; volume > 0 | `InvalidInput` |

## Errors and how to handle them

Use `?` or correct the first argument named by `Error::InvalidInput { name, reason }`. `Error::NoValue { reason }` reports a nonfinite result. Include a fallback arm when matching the non-exhaustive error enum.

## Accuracy in the validation fixtures

| Function | f64 worst | f32 worst |
|---|---|---|
| `sherman_grimsrud_flow` | 0.307 | 0.238 |
| `enhanced_flow` | 0.194 | 0.153 |
| `air_changes_per_hour` | 0.289 | 0.174 |

The [report](../validation-report.json) measures error divided by epsilon times the fixture scale; [PLAN C8](../../PLAN.md#design-points) defines it. These are fixture results, not a universal relative-error bound or measured-building validation. The [spec](../../spec/infiltration.yaml) records citations as `read: none`; the method text has not been checked against them. Route X has no enhanced-model comparison.

## Pitfalls with coefficients and f32 limits

Supply the temperature difference, not an absolute temperature. Its sign does not change the flow. Shelter multiplies wind speed before exponentiation in the enhanced model. Coefficients for the basic and enhanced models are not interchangeable. Convert L/s to m³/s before combining with a volume in m³ for ACH. Handbook coefficient tables are not included. Finite inputs can still overflow, particularly with `f32`.

## Related functions and guides

Use [pressure-driven leakage](air-leakage-from-stack-and-wind-pressure.md) with known pressures, or [blower-door fitting](blower-door-power-law-fit.md) to estimate a flow coefficient and exponent. See [all guides](index.md).
