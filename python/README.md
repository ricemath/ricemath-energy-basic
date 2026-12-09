# pyrmathenergybasic

Building energy basics for Python. The package has no runtime dependency. It calls a C library
that is inside the wheel.

## Install

```sh
pip install pyrmathenergybasic
```

Read the [install guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathenergybasic as energy

print("hdd_met_office", energy.hdd_met_office(5, 20, 15.5))
print("balance_point", energy.balance_point(20, 500, 250))
net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
air, mass = energy.two_node_step(net, 3600, (20, 19), 5, 1000, 200)
print("two_node_step", air, mass)
print("hdd_single_sine_f32", energy.hdd_single_sine_f32(5, 20, 15.5))
try:
    energy.hdd_mean(10, 5, 18)
except energy.InvalidInputError as error:
    print("error", error.name, error.reason)
```

Output:

```text
hdd_met_office 4.125
balance_point 18.0
two_node_step 18.52556503634016 18.986967529512924
hdd_single_sine_f32 4.080987930297852
error t_max must be at least t_min
```

## What you can calculate

- Degree days: `hdd_mean`, `cdd_mean`, `hdd_met_office`, `cdd_met_office`, `hdd_single_sine`,
  `cdd_single_sine`, `hdd_double_sine`, `cdd_double_sine`, `hdd_monthly_erbs`,
  `cdd_monthly_erbs`, `hdd_hourly`, `cdd_hourly` and `degree_day_sum`.
- Balance point and energy: `balance_point`, `degree_day_energy` and `ua_from_energy`.
- One-node RC model: `rc1_time_constant`, `rc1_steady`, `rc1_step` and `rc1_heat_for_setpoint`.
- Two-node RC model: `two_node_steady`, `two_node_time_constants` and `two_node_step`.
- Air leakage: `sherman_grimsrud_flow`, `enhanced_flow`, `air_changes_per_hour`,
  `stack_pressure`, `wind_pressure`, `power_law_flow`, `leakage_area`, `superpose_flows` and
  `power_law_fit`.

## Errors and number types

Each function has an f64 form and an `_f32` form. Python floats carry both. The package does no
unit conversion: use one set of units for all inputs. An input that is not valid raises
`InvalidInputError`, which is also a `ValueError`. A result that is not finite raises
`NoValueError`, which is also an `ArithmeticError`. Both are subclasses of `EnergyBasicError`.
The error has the fields `code`, `status`, `status_name`, `position`, `name` and `reason`.
`LibraryNotFoundError` means that the C library did not load.

## Accuracy

The repository has a validation report of 32 functions in f64 and f32 against high-precision
reference values. The largest error in the report is 3.389 units of `eps * scale`. The bound is
16 units. The full report is at
https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json

## Rust core

The calculations are in the Rust crate `ricemath-energy-basic`. The wheel holds its C library.
The Python results have the same bits as the Rust results for all fixture rows. Source:
https://github.com/ricemath/ricemath-energy-basic

## Licence

MIT OR Apache-2.0.
