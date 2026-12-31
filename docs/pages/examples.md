# Worked examples

These examples use the daily work of a building energy check.
Each Rust block is the body of a function that returns `Result<(), Error>`.

## Find the heating degree days of one day

A day has a minimum of 5.0 °C and a maximum of 20.0 °C.
The base temperature is 15.5 °C. The result is in kelvin-days (K·d).

```rust
use ricemath_energy_basic::hdd_met_office;
let hdd = hdd_met_office(5.0_f64, 20.0, 15.5)?;
assert_eq!(format!("{hdd:?}"), "4.125");
println!("{hdd:?}");
Ok(())
```

```python
import pyrmathenergybasic as energy

hdd = energy.hdd_met_office(5.0, 20.0, 15.5)
print(hdd)
```

Result: `4.125` K·d.

This value says the building needs heat on this day. A higher value means a colder day.

## Find the daily heat loss of a room

A room has a heat loss coefficient of 100 W/K. It has 4.125 K·d of heating degree days.
The efficiency of the heater is 1.0. The result is in watt-hours (Wh).

```rust
use ricemath_energy_basic::{degree_day_energy, hdd_met_office};
let hdd = hdd_met_office(5.0_f64, 20.0, 15.5)?;
let energy = degree_day_energy(100.0_f64, hdd, 1.0)?;
assert_eq!(format!("{energy:?}"), "9900.0");
println!("{energy:?}");
Ok(())
```

```python
import pyrmathenergybasic as energy

hdd = energy.hdd_met_office(5.0, 20.0, 15.5)
energy_wh = energy.degree_day_energy(100.0, hdd, 1.0)
print(energy_wh)
```

Result: `9900.0` Wh, which is 9.9 kWh.

This value is the heat the room loses on this day. The heater must supply this heat.

## Find the air change rate of a room

Air flows into a room at 0.05 m³/s. The room volume is 120 m³.
The result is in air changes per hour (1/h).

```rust
use ricemath_energy_basic::air_changes_per_hour;
let rate = air_changes_per_hour(0.05_f64, 120.0)?;
assert_eq!(format!("{rate:?}"), "1.5");
println!("{rate:?}");
Ok(())
```

```python
import pyrmathenergybasic as energy

rate = energy.air_changes_per_hour(0.05, 120.0)
print(rate)
```

Result: `1.5` 1/h.

The room air changes 1.5 times each hour. A higher rate means more heat loss by air.

## Find the balance point of a room

The set point is 20.0 °C. The internal and solar gains are 500 W.
The heat loss coefficient is 100 W/K. The result is in degrees Celsius (°C).

```rust
use ricemath_energy_basic::balance_point;
let point = balance_point(20.0_f64, 500.0, 100.0)?;
assert_eq!(format!("{point:?}"), "15.0");
println!("{point:?}");
Ok(())
```

```python
import pyrmathenergybasic as energy

point = energy.balance_point(20.0, 500.0, 100.0)
print(point)
```

Result: `15.0` °C.

Outside air at 15.0 °C or warmer needs no heating. The gains carry the room.
