# pyrmathenergybasic

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

This library does the small sums that a building energy study needs. You give it temperatures, wind speeds, air flows or heat flows. It gives back one number, such as the heat a house needs in a cold month. People who study energy use in buildings use it. So do the people who write software for them. An example: you know the outside temperature each hour for one month. You want to know how cold that month was for a heating system. The library turns the hourly temperatures into one number, called degree days. You can then compare one month with another, or one town with another. Each function checks its inputs. It tells you when an input is not valid.

`pyrmathenergybasic` is the Python package of this library. You need no knowledge of Rust. The package has no runtime dependency. The wheel holds the compiled library.

## Install

```sh
pip install pyrmathenergybasic
```

- Python: 3.11 or newer.
- Platforms: Linux, macOS and Windows. The wheel for each platform holds the compiled library.
- Import line: `import pyrmathenergybasic as energy`

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows | wheel | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | use the source install steps in the install guide when this platform has no wheel |
| Free-threaded Python 3.14t | wheel | use the source install steps in the install guide if the wheel is unavailable |

More help:

- The [install guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-install.md) has the steps for each platform.
- The [wheel notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-wheels.md) say what each wheel holds.
- The [Python notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-notes.md) have more details.
- The [package page](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python.md) has the details for people who build the package from a checkout.

Try it in a notebook: <https://colab.research.google.com/github/ricemath/ricemath-energy-basic/blob/main/notebooks/first_steps.ipynb>

## Quick start

A program that gets a result:

```python
import pyrmathenergybasic as energy

hdd = energy.hdd_met_office(5, 20, 15.5)
print("heating degree days:", hdd)
print("balance point:", energy.balance_point(20.0, 500, 250))
```

Output:

```text
heating degree days: 4.125
balance point: 18.0
```

A program that shows an error:

```python
import pyrmathenergybasic as energy

try:
    energy.hdd_mean(10, 5, 18)
except energy.InvalidInputError as error:
    print("error name:", error.name)
    print("reason:", error.reason)
    print("argument position:", error.position)
    print("status name:", error.status_name)
    print("is a ValueError:", isinstance(error, ValueError))
```

Output:

```text
error name: t_max
reason: must be at least t_min
argument position: 1
status name: invalid_input
is a ValueError: True
```

## Uncertain inputs

Plain calls do not change. A call with numbers gives a number, as in the quick start. This part is
for the case where you know how far an input can be wrong.

An uncertain input is any object that has the numbers `nominal` and `std_dev` (a standard
deviation), for example a value from the `pyrmathuncertain` package. This package does not import
that package. Pass it in the same place and in the same argument order as a number. The result is an
uncertain value of the same kind, and its `std_dev` follows from the inputs. Two inputs that come
from one measurement are treated as linked, so a difference of two results from the same input has
the combined deviation and not that of independent values.

Plain and uncertain calls side by side:

```python
import pyrmathenergybasic as energy

# `outside` is an uncertain input: outside.nominal is 5 and outside.std_dev is 0.5.
plain = energy.hdd_met_office(5, 20, 15.5)  # a number
measured = energy.hdd_met_office(outside, 20, 15.5)  # an uncertain value
print(measured.nominal == plain)  # True: the nominal result is the plain result
print(measured.std_dev)  # the deviation of the result
```

- A deviation of 0 adds no deviation to the result. A temperature deviation is a difference in degrees.
- When an input is within two standard deviations of a limit or of a switch in a formula, the call
  gives the result and a `NearLimitWarning`. The result is valid.
- An input outside its range raises the error class of the package, and the error names the input,
  as for a plain call.
- Give one uncertain value per input. A sequence of uncertain values is not accepted: call once for each.

## Functions

Each function takes plain Python numbers. The package does not convert units: use one set of units for all inputs. Each function also has an `_f32` form that does its sums in 32-bit numbers.

### Words to know

- **Base temperature:** the outside temperature above which a building needs no heating (or below which it needs no cooling).
- **Degree days:** a measure of how far, and for how long, the outside temperature is away from the base temperature. One day, one degree away = one degree day.
- **Heating degree days:** degree days for the days when it is colder than the base temperature.
- **Cooling degree days:** degree days for the days when it is warmer than the base temperature.
- **Balance point:** the outside temperature at which the free heat in a building (people, lights, sun) is just enough to keep it at the wanted temperature.
- **Heat loss coefficient (UA):** the heat that a building loses for each degree of temperature difference. A common unit is watts per kelvin (W/K).
- **Efficiency:** the part of the heat that the heating system makes from the energy that it uses. It is a plain number with no unit.
- **Infiltration:** air that leaks into a building through cracks and gaps.
- **Air changes per hour:** how many times the air of a building is replaced in one hour.
- **Stack effect:** the air movement that warm air causes when it rises in a building.
- **Pressure difference:** the difference in air pressure between inside and outside. A common unit is the pascal (Pa).
- **Power law:** a rule that says the air flow is a coefficient times the pressure difference raised to a power (the exponent).
- **Blower-door test:** a test where a large fan pulls air through a door frame. It measures how much air a building leaks at different pressures.
- **Effective leakage area:** the size of one round hole that leaks as much air as all the gaps of the building together.
- **Thermal node:** one point in a model that has one temperature and can store heat.
- **Thermal resistance (R):** how much a path resists heat flow. Conductance is the opposite: it is 1 divided by the resistance.
- **Heat capacity (C):** the heat that a node needs for a one degree rise in temperature. A common unit is joules per kelvin (J/K).
- **Time constant:** the time that a node needs to cover about two thirds of the way to its final temperature.
- **Sigma:** the standard deviation. It tells you how much the daily temperatures spread around their mean.

### Index

- Degree days of one day: [`hdd_mean`](#hdd_mean), [`cdd_mean`](#cdd_mean), [`hdd_met_office`](#hdd_met_office), [`cdd_met_office`](#cdd_met_office), [`hdd_single_sine`](#hdd_single_sine), [`cdd_single_sine`](#cdd_single_sine), [`hdd_double_sine`](#hdd_double_sine), [`cdd_double_sine`](#cdd_double_sine), [`cdd_single_sine_horizontal`](#cdd_single_sine_horizontal), [`cdd_single_sine_vertical`](#cdd_single_sine_vertical), [`cdd_double_sine_horizontal`](#cdd_double_sine_horizontal), [`cdd_double_sine_vertical`](#cdd_double_sine_vertical)
- Degree days of many days or hours: [`hdd_hourly`](#hdd_hourly), [`cdd_hourly`](#cdd_hourly), [`degree_day_sum`](#degree_day_sum)
- Monthly degree days: [`hdd_monthly_erbs`](#hdd_monthly_erbs), [`cdd_monthly_erbs`](#cdd_monthly_erbs)
- Balance point and energy: [`balance_point`](#balance_point), [`degree_day_energy`](#degree_day_energy), [`ua_from_energy`](#ua_from_energy)
- Pressure and air flow: [`stack_pressure`](#stack_pressure), [`wind_pressure`](#wind_pressure), [`power_law_flow`](#power_law_flow), [`leakage_area`](#leakage_area), [`superpose_flows`](#superpose_flows)
- Air infiltration: [`sherman_grimsrud_flow`](#sherman_grimsrud_flow), [`enhanced_flow`](#enhanced_flow), [`air_changes_per_hour`](#air_changes_per_hour)
- Blower-door fit: [`power_law_fit`](#power_law_fit)
- One-node thermal model: [`rc1_time_constant`](#rc1_time_constant), [`rc1_steady`](#rc1_steady), [`rc1_step`](#rc1_step), [`rc1_heat_for_setpoint`](#rc1_heat_for_setpoint)
- 5R1C building model: [`iso13790_5r1c_step_cn`](#iso13790_5r1c_step_cn), [`iso13790_5r1c_step_exact`](#iso13790_5r1c_step_exact), [`iso13790_5r1c_demand_cn`](#iso13790_5r1c_demand_cn), [`iso13790_gain_split`](#iso13790_gain_split)
- Networks of 1 to 8 nodes: [`rc_network_steady`](#rc_network_steady), [`rc_network_time_constants`](#rc_network_time_constants), [`rc_network_step_exact`](#rc_network_step_exact), [`rc_network_step_cn`](#rc_network_step_cn)
- Whole task, one call: [`heating_energy_year`](#heating_energy_year), [`heating_energy_from_degree_days`](#heating_energy_from_degree_days)
- Two-node thermal model: [`two_node_steady`](#two_node_steady), [`two_node_time_constants`](#two_node_time_constants), [`two_node_step`](#two_node_step)

### Result classes

- `TwoNode`: a frozen dataclass with the fields `c_air`, `c_mass` (heat capacities, J/K), `g_air_out`, `g_air_mass` and `g_mass_out` (conductances, W/K). It describes a room with an air node and a mass node. The three two-node functions use it.
- `FiveRoneC`, `FiveRoneCInput` and `FiveRoneCState`: the building, the step inputs and the step result of the 5R1C model.
- `HeatingYear` and `HeatingDegreeDays`: frozen dataclasses that the two whole-task functions return.
- `RcNetwork`: `capacitance`, `g_out` (one value for each node) and `g` (a list of rows), for the network functions.
- `PowerLawFit`: a frozen dataclass with the fields `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (fit quality, 0 to 1). `power_law_fit` returns it.
- `DegreeDayKind`: `HEATING` (0) or `COOLING` (1). `degree_day_sum` takes it as `kind`.
- `DailyMethod`: `MEAN` (0), `MET_OFFICE` (1) or `SINGLE_SINE` (2). `degree_day_sum` takes it as `method`.

```python
import pyrmathenergybasic as energy

net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
print(net)
fit = energy.power_law_fit([10, 20, 30, 50], [0.02, 0.031, 0.04, 0.056])
print(fit.c, fit.n, fit.r_squared)
print(list(energy.DegreeDayKind), list(energy.DailyMethod))
```

Output:

```text
TwoNode(c_air=1000000.0, c_mass=20000000.0, g_air_out=100, g_air_mass=500, g_mass_out=20)
0.00458404721697913 0.6385915549096924 0.9998876895195851
[<DegreeDayKind.HEATING: 0>, <DegreeDayKind.COOLING: 1>] [<DailyMethod.MEAN: 0>, <DailyMethod.MET_OFFICE: 1>, <DailyMethod.SINGLE_SINE: 2>]
```

### `hdd_mean`

- **In plain words:** Tells you how many heating degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `hdd_mean(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `hdd_mean_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the day is warmer than the base.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_mean(5, 15, 18))
```

Output:

```text
8.0
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is below the base.

### `cdd_mean`

- **In plain words:** Tells you how many cooling degree days one day gives, when you know the lowest and the highest temperature of the day. It is the simplest way to count them. Use it when the day does not cross the base temperature.
- **Call:** `cdd_mean(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `cdd_mean_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the day is colder than the base.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_mean(15, 25, 18))
```

Output:

```text
2.0
```

- **Method:** It takes the mean of the lowest and highest temperature and counts how far it is above the base.

### `hdd_met_office`

- **In plain words:** Tells you how many heating degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `hdd_met_office(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `hdd_met_office_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or above the base.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_met_office(5, 20, 15.5))
```

Output:

```text
4.125
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `cdd_met_office`

- **In plain words:** Tells you how many cooling degree days one day gives, also when the temperature crosses the base during the day. It uses the rule of the UK Met Office. Use it when the mean method is too rough.
- **Call:** `cdd_met_office(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `cdd_met_office_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the whole day is at or below the base.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_met_office(10, 30, 18))
```

Output:

```text
4.0
```

- **Method:** It picks one of four cases, from the place of the base between the lowest and the highest temperature.

### `hdd_single_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `hdd_single_sine(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `hdd_single_sine_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the base is at or below `t_min`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_single_sine(5, 15, 18))
```

Output:

```text
8.0
```

- **Method:** It averages the part of a sine wave that is below the base over one full period.

### `cdd_single_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you assume that the temperature moves up and down like a smooth wave. Use it when you have only the lowest and the highest temperature of the day, and you want a better value than the mean method.
- **Call:** `cdd_single_sine(t_min: float, t_max: float, base: float) -> float`
- **Float32 form:** `cdd_single_sine_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs. It is 0 when the base is at or above `t_max`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_single_sine(15, 25, 18))
```

Output:

```text
2.7206589087589084
```

- **Method:** It averages the part of a sine wave that is above the base over one full period.

### `hdd_double_sine`

- **In plain words:** Tells you how many heating degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `hdd_double_sine(t_min: float, t_max: float, t_min_next: float, base: float) -> float`
- **Float32 form:** `hdd_double_sine_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | none |
| `t_min_next` | `float` | any temperature unit, one for all | lowest temperature of the next day | none |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_double_sine(5, 15, 7, 18))
```

Output:

```text
7.5
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_double_sine`

- **In plain words:** Tells you how many cooling degree days one day gives, when you also know the lowest temperature of the next day. The night then has a better shape than in the single sine method. Use it when you have a series of daily values.
- **Call:** `cdd_double_sine(t_min: float, t_max: float, t_min_next: float, base: float) -> float`
- **Float32 form:** `cdd_double_sine_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | none |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | none |
| `t_min_next` | `float` | any temperature unit, one for all | lowest temperature of the next day | none |
| `base` | `float` | any temperature unit, one for all | base temperature | none |

- **Result:** `float`. Degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `t_max` is below `t_min`, or `t_min_next` is above `t_max`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_double_sine(15, 25, 17, 18))
```

Output:

```text
2.9363336694833224
```

- **Method:** It takes half of the single sine value for the day and half of the single sine value with the next minimum.

### `cdd_single_sine_horizontal`

- **In plain words:** Tells you how many cooling degree days one day gives with the single sine method, when the temperature is capped at an upper limit. Use it when a cooling system cannot work above that limit.
- **Call:** `cdd_single_sine_horizontal(t_min: float, t_max: float, base: float, upper: float) -> float`
- **Float32 form:** `cdd_single_sine_horizontal_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | finite |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | finite; not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `upper` | `float` | any temperature unit, one for all | upper limit of the temperature | finite; not below `base` |

- **Result:** `float`. Cooling degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`, or a minimum is above `t_max`, or `upper` is below `base`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_single_sine_horizontal(15, 25, 18, 22))
```

Output:

```text
2.0
```

- **Method:** It takes the cooling degree days at the base and subtracts the cooling degree days at the upper limit.

### `cdd_single_sine_vertical`

- **In plain words:** Tells you how many cooling degree days one day gives with the single sine method, with a vertical upper cutoff. It counts less than the horizontal form, because it also removes the share of the day above the limit. Use it when the cooling load ends above the limit.
- **Call:** `cdd_single_sine_vertical(t_min: float, t_max: float, base: float, upper: float) -> float`
- **Float32 form:** `cdd_single_sine_vertical_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | finite |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | finite; not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `upper` | `float` | any temperature unit, one for all | upper limit of the temperature | finite; not below `base` |

- **Result:** `float`. Cooling degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`, or a minimum is above `t_max`, or `upper` is below `base`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_single_sine_vertical(15, 25, 18, 22))
```

Output:

```text
0.5239595217378186
```

- **Method:** It takes the horizontal result and subtracts the part of the day above the upper limit, as a share of the sine wave.

### `cdd_double_sine_horizontal`

- **In plain words:** The double sine form of the horizontal cutoff. It uses the lowest temperature of the next day too. Use it for a series of daily values.
- **Call:** `cdd_double_sine_horizontal(t_min: float, t_max: float, t_min_next: float, base: float, upper: float) -> float`
- **Float32 form:** `cdd_double_sine_horizontal_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | finite |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | finite; not below `t_min` |
| `t_min_next` | `float` | any temperature unit, one for all | lowest temperature of the next day | finite |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `upper` | `float` | any temperature unit, one for all | upper limit of the temperature | finite; not below `base` |

- **Result:** `float`. Cooling degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`, or a minimum is above `t_max`, or `upper` is below `base`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_double_sine_horizontal(15, 25, 17, 18, 22))
```

Output:

```text
2.1693844594147853
```

- **Method:** It averages the horizontal result of the two halves of the day.

### `cdd_double_sine_vertical`

- **In plain words:** The double sine form of the vertical cutoff. It uses the lowest temperature of the next day too. Use it for a series of daily values.
- **Call:** `cdd_double_sine_vertical(t_min: float, t_max: float, t_min_next: float, base: float, upper: float) -> float`
- **Float32 form:** `cdd_double_sine_vertical_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_min` | `float` | any temperature unit, one for all | lowest temperature of the day | finite |
| `t_max` | `float` | any temperature unit, one for all | highest temperature of the day | finite; not below `t_min` |
| `t_min_next` | `float` | any temperature unit, one for all | lowest temperature of the next day | finite |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `upper` | `float` | any temperature unit, one for all | upper limit of the temperature | finite; not below `base` |

- **Result:** `float`. Cooling degree days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `t_max` is below `t_min`, or a minimum is above `t_max`, or `upper` is below `base`. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_double_sine_vertical(15, 25, 17, 18, 22))
```

Output:

```text
0.5922254667940272
```

- **Method:** It averages the vertical result of the two halves of the day.

### `hdd_hourly`

- **In plain words:** Tells you how many heating degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `hdd_hourly(temps: Sequence[float], base: float) -> float`
- **Float32 form:** `hdd_hourly_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temps` | `Sequence[float]` | any temperature unit, one for all | hourly temperatures | at least one; all finite |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |

- **Result:** `float`. Degree days, in the unit of the inputs. It is the sum of the hourly shortfalls divided by 24.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: The list is empty, or a temperature or the base is not finite. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the sum is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_hourly([10, 12, 15, 19, 20, 17], 18))
```

Output:

```text
0.75
```

- **Method:** It adds how far each hour is below the base and divides the total by 24.

### `cdd_hourly`

- **In plain words:** Tells you how many cooling degree days a list of hourly temperatures gives. Use it when you have measured the temperature every hour. The list can be any length.
- **Call:** `cdd_hourly(temps: Sequence[float], base: float) -> float`
- **Float32 form:** `cdd_hourly_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temps` | `Sequence[float]` | any temperature unit, one for all | hourly temperatures | at least one; all finite |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |

- **Result:** `float`. Degree days, in the unit of the inputs. It is the sum of the hourly excesses divided by 24.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: The list is empty, or a temperature or the base is not finite. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the sum is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_hourly([10, 12, 15, 19, 24, 17], 18))
```

Output:

```text
0.2916666666666667
```

- **Method:** It adds how far each hour is above the base and divides the total by 24.

### `degree_day_sum`

- **In plain words:** Tells you the total degree days of many days, when you know the lowest and the highest temperature of each day. You choose heating or cooling, and you choose the method for one day. Use it for a month or a year of daily data.
- **Call:** `degree_day_sum(days: Sequence[tuple[float, float]], base: float, kind: int, method: int) -> float`
- **Float32 form:** `degree_day_sum_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `days` | `Sequence[tuple[float, float]` | - | a list of pairs `[t_min | t_max]`; at least one pair; `t_max` not below `t_min` |
| `base` | `float` | any temperature unit, one for all | base temperature | none |
| `kind` | `int` | - | `Heating` or `Cooling` | none |
| `method` | `int` | - | `Mean` | `MetOffice` or `SingleSine` |

- **Result:** `float`. The sum of the degree days of all days, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: The list is empty. It also fails with the error of the daily function for the first day that is not valid. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It fails when a sum is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(
    energy.degree_day_sum(
        [(5, 15), (8, 18), (10, 20)],
        18,
        energy.DegreeDayKind.HEATING,
        energy.DailyMethod.MET_OFFICE,
    )
)
```

Output:

```text
16.5
```

- **Method:** It calls the daily function that you chose for each day and adds the results.

### `hdd_monthly_erbs`

- **In plain words:** Tells you how many heating degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `hdd_monthly_erbs(t_mean: float, sigma: float, base: float, days: float) -> float`
- **Float32 form:** `hdd_monthly_erbs_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_mean` | `float` | any temperature unit, one for all | mean temperature of the month | finite |
| `sigma` | `float` | any temperature unit, one for all | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `days` | `float` | - | number of days in the month | greater than 0 |

- **Result:** `float`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.hdd_monthly_erbs(8, 3, 18, 31))
```

Output:

```text
328.75976253153834
```

- **Method:** It uses the closed formula of Erbs, which assumes that the daily means follow a normal spread.

### `cdd_monthly_erbs`

- **In plain words:** Tells you how many cooling degree days a month gives, when you know only the mean temperature of the month and how much the daily means vary. Use it when you have no daily data.
- **Call:** `cdd_monthly_erbs(t_mean: float, sigma: float, base: float, days: float) -> float`
- **Float32 form:** `cdd_monthly_erbs_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_mean` | `float` | any temperature unit, one for all | mean temperature of the month | finite |
| `sigma` | `float` | any temperature unit, one for all | standard deviation of the daily mean temperatures | greater than 0 |
| `base` | `float` | any temperature unit, one for all | base temperature | finite |
| `days` | `float` | - | number of days in the month | greater than 0 |

- **Result:** `float`. Degree days for the whole month, in the unit of the temperatures.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `sigma` or `days` is not finite or not greater than 0, or `t_mean` or `base` is not finite. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.cdd_monthly_erbs(22, 3, 18, 31))
```

Output:

```text
179.95963240658043
```

- **Method:** It uses the closed formula of Erbs, with the sign of the temperature difference reversed.

### `balance_point`

- **In plain words:** Tells you the outside temperature below which a building needs heat. Use it to choose the base temperature for degree days. You need the wanted indoor temperature, the free heat and the heat loss coefficient.
- **Call:** `balance_point(t_set: float, gains: float, ua: float) -> float`
- **Float32 form:** `balance_point_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t_set` | `float` | any temperature unit, one for all | wanted indoor temperature | finite |
| `gains` | `float` | W | mean free heat from people | lights and sun; finite |
| `ua` | `float` | W/K | heat loss coefficient | greater than 0 |

- **Result:** `float`. The balance point, in the temperature unit of `t_set`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `t_set` or `gains` is not finite, or `ua` is not finite or not greater than 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.balance_point(20.0, 500, 250))
```

Output:

```text
18.0
```

- **Method:** It subtracts the free heat divided by the heat loss coefficient from the wanted temperature.

### `degree_day_energy`

- **In plain words:** Tells you how much energy a building needs over a period, when you know its heat loss coefficient and the degree days of the period. Use it to estimate a heating bill.
- **Call:** `degree_day_energy(ua: float, degree_days: float, efficiency: float) -> float`
- **Float32 form:** `degree_day_energy_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ua` | `float` | W/K | heat loss coefficient | at least 0 |
| `degree_days` | `float` | - | degree days of the period | at least 0 |
| `efficiency` | `float` | - | a plain number greater than 0 | for example 0.9; it can be above 1 |

- **Result:** `float`. Energy, in the power unit of `ua` times hours (watt hours for W/K and degree days in kelvin).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `ua` or `degree_days` is below 0, or `efficiency` is not greater than 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.degree_day_energy(250.0, 1200, 0.9))
```

Output:

```text
8000000.0
```

- **Method:** It multiplies 24 hours, the coefficient and the degree days, and divides by the efficiency.

### `ua_from_energy`

- **In plain words:** Tells you the heat loss coefficient of a building, when you know the energy that it used and the degree days of the same period. Use it to learn about a building from its energy meter.
- **Call:** `ua_from_energy(energy: float, degree_days: float, efficiency: float) -> float`
- **Float32 form:** `ua_from_energy_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | `float` | Wh | energy used | at least 0 |
| `degree_days` | `float` | - | degree days of the same period | greater than 0 |
| `efficiency` | `float` | - | a plain number greater than 0; it can be above 1 | none |

- **Result:** `float`. The heat loss coefficient. Wh and kelvin days give W/K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `energy` is below 0, or `degree_days` or `efficiency` is not greater than 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.ua_from_energy(7e6, 1200, 0.9))
```

Output:

```text
218.75
```

- **Method:** It multiplies the energy by the efficiency and divides by 24 hours times the degree days.

### `stack_pressure`

- **In plain words:** Tells you the pressure that warm air makes when it rises in a building. Use it when you want to know what pushes air through the gaps on a cold day.
- **Call:** `stack_pressure(rho_out: float, g: float, height: float, t_in: float, t_out: float) -> float`
- **Float32 form:** `stack_pressure_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho_out` | `float` | kg/m^3 | outside air density | greater than 0 |
| `g` | `float` | - | gravity | greater than 0; for example 9.81 m/s^2 |
| `height` | `float` | m | height above the neutral level | finite; can be negative |
| `t_in` | `float` | kelvin | inside and outside absolute temperatures | greater than 0 |
| `t_out` | `float` | kelvin | inside and outside absolute temperatures | greater than 0 |

- **Result:** `float`. A pressure difference, in pascals when you use the units above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `rho_out`, `g`, `t_in` or `t_out` is not greater than 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.stack_pressure(1.2, 9.81, 5, 293.15, 273.15))
```

Output:

```text
4.015691625447723
```

- **Method:** It multiplies density, gravity and height by the relative temperature difference.

### `wind_pressure`

- **In plain words:** Tells you the pressure that wind puts on a wall. Use it when you want to know what pushes air through the gaps on a windy day.
- **Call:** `wind_pressure(rho: float, cp: float, speed: float) -> float`
- **Float32 form:** `wind_pressure_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m^3 | air density | greater than 0 |
| `cp` | `float` | - | wind pressure coefficient | a plain number that you choose; it can be negative |
| `speed` | `float` | m/s | wind speed | at least 0 |

- **Result:** `float`. A pressure difference, in pascals when you use the units above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `rho` is not greater than 0, or `speed` is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.wind_pressure(1.2, 0.6, 5))
```

Output:

```text
9.0
```

- **Method:** It takes half of the density times the coefficient times the square of the speed.

### `power_law_flow`

- **In plain words:** Tells you how much air flows through the leaks of a building at a given pressure difference. You need the coefficient and the exponent of the building. Use it after a blower-door fit.
- **Call:** `power_law_flow(c: float, n: float, dp: float) -> float`
- **Float32 form:** `power_law_flow_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `float` | - | flow coefficient | at least 0 |
| `n` | `float` | - | exponent | greater than 0 and at most 1 |
| `dp` | `float` | Pa | pressure difference | finite; can be negative |

- **Result:** `float`. The air flow. It has the sign of `dp` and it is 0 when `dp` is 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `c` is below 0, or `n` is not in the range 0 to 1 (0 excluded). It also fails when the flow is too large to hold. Correct the input values and call again.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.power_law_flow(0.05, 0.65, 4))
```

Output:

```text
0.12311444133449163
```

- **Method:** It raises the size of the pressure difference to the power `n` and multiplies by `c`.

### `leakage_area`

- **In plain words:** Tells you the size of one hole that leaks as much air as all the gaps of a building, when you know the coefficient and exponent of the building. Use it to state the leakage of a building as one area.
- **Call:** `leakage_area(c: float, n: float, dp_ref: float, rho: float, cd: float) -> float`
- **Float32 form:** `leakage_area_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `float` | - | flow coefficient | at least 0 |
| `n` | `float` | - | exponent | greater than 0 and at most 1 |
| `dp_ref` | `float` | - | reference pressure difference | greater than 0; for example 4 Pa |
| `rho` | `float` | - | air density | greater than 0 |
| `cd` | `float` | - | discharge coefficient | greater than 0; use 1 for an effective leakage area |

- **Result:** `float`. An area, in square metres when flows are in m^3/s, pressures in Pa and density in kg/m^3.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `c` is below 0, `n` is not in the range 0 to 1 (0 excluded), or `dp_ref`, `rho` or `cd` is not greater than 0. It also fails when the area is too large to hold. Correct the input values and call again.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.leakage_area(0.05, 0.65, 4, 1.2, 1))
```

Output:

```text
0.047682018096611614
```

- **Method:** It finds the flow at the reference pressure and divides it by the flow of an ideal hole of unit area.

### `superpose_flows`

- **In plain words:** Tells you the total air flow when the stack effect and the wind work together. Use it when you know the flow that each one makes alone.
- **Call:** `superpose_flows(q_stack: float, q_wind: float, n: float, b: float) -> float`
- **Float32 form:** `superpose_flows_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q_stack` | `float` | - | flow from the stack effect | at least 0 |
| `q_wind` | `float` | - | flow from the wind | at least 0; same unit |
| `n` | `float` | - | flow exponent | greater than 0 and at most 1 |
| `b` | `float` | - | interaction factor | finite; your own choice |

- **Result:** `float`. The combined flow, in the unit of the inputs. With no wind it equals `q_stack`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, a flow is below 0, or `n` is not in the range 0 to 1 (0 excluded). Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the sum inside the power is negative or the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.superpose_flows(0.02, 0.03, 0.65, 0.1))
```

Output:

```text
0.04086981459542548
```

- **Method:** It adds the two flows and an interaction term, each raised to the power 1/n, and raises the sum to the power n.

### `sherman_grimsrud_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its effective leakage area, the indoor-outdoor temperature difference and the wind speed. Use it when you have no blower-door fit.
- **Call:** `sherman_grimsrud_flow(ela: float, dt: float, wind: float, c_stack: float, c_wind: float) -> float`
- **Float32 form:** `sherman_grimsrud_flow_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ela` | `float` | - | effective leakage area | at least 0 |
| `dt` | `float` | any temperature unit, one for all | indoor minus outdoor temperature | can be negative |
| `wind` | `float` | - | wind speed | at least 0 |
| `c_stack` | `float` | - | your coefficients for the stack and the wind effect | at least 0 |
| `c_wind` | `float` | - | your coefficients for the stack and the wind effect | at least 0 |

- **Result:** `float`. An air flow, in the flow unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `ela`, `wind`, `c_stack` or `c_wind` is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.sherman_grimsrud_flow(0.05, 20, 4, 0.0001, 0.0002))
```

Output:

```text
0.003605551275463989
```

- **Method:** It multiplies the leakage area by the square root of the stack term plus the wind term.

### `enhanced_flow`

- **In plain words:** Tells you the air flow that leaks into a building, when you know its flow coefficient and exponent. It counts both the temperature difference and the wind. Use it after a blower-door fit.
- **Call:** `enhanced_flow(c: float, n: float, dt: float, wind: float, c_stack: float, c_wind: float, shelter: float) -> float`
- **Float32 form:** `enhanced_flow_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `float` | - | flow coefficient | at least 0 |
| `n` | `float` | - | exponent | greater than 0 and at most 1 |
| `dt` | `float` | any temperature unit, one for all | indoor minus outdoor temperature | can be negative |
| `wind` | `float` | - | wind speed | at least 0 |
| `c_stack` | `float` | - | your coefficients | at least 0 |
| `c_wind` | `float` | - | your coefficients | at least 0 |
| `shelter` | `float` | - | how much nearby objects slow the wind | at least 0 |

- **Result:** `float`. An air flow, in the flow unit of `c`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `n` is not in the range 0 to 1 (0 excluded), or `c`, `wind`, `c_stack`, `c_wind` or `shelter` is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.enhanced_flow(0.05, 0.65, 20, 4, 0.0001, 0.0002, 0.8))
```

Output:

```text
5.732334071570183e-05
```

- **Method:** It combines the stack flow and the wind flow as the square root of the sum of their squares.

### `air_changes_per_hour`

- **In plain words:** Tells you how many times the air of a building is replaced in one hour, when you know the air flow and the volume. Use it to compare leaks of buildings of different size.
- **Call:** `air_changes_per_hour(flow: float, volume: float) -> float`
- **Float32 form:** `air_changes_per_hour_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `flow` | `float` | m^3/s | air flow per second | at least 0 |
| `volume` | `float` | m^3 | volume of the building | greater than 0; same volume unit |

- **Result:** `float`. Air changes per hour.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `flow` or `volume` is not finite, `flow` is below 0, or `volume` is not greater than 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.air_changes_per_hour(0.02, 250))
```

Output:

```text
0.288
```

- **Method:** It multiplies the flow by 3600 seconds and divides by the volume.

### `power_law_fit`

- **In plain words:** Finds the flow coefficient and the exponent of a building from blower-door measurements. Use it when you have pairs of pressure difference and air flow. The result also says how well the line fits.
- **Call:** `power_law_fit(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit`
- **Float32 form:** `power_law_fit_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `Sequence[float]` | - | measured pressure differences | at least 2; all finite and greater than 0; not all equal |
| `q` | `Sequence[float]` | - | measured flows in the same order | same length; all finite and greater than 0 |

- **Result:** `PowerLawFit`. A `PowerLawFit` with `c` (flow at a pressure difference of 1), `n` (exponent) and `r_squared` (a number from 0 to 1; 1 is a perfect fit).
  The `PowerLawFit` object is described in [Result classes](#result-classes).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: There are fewer than 2 points, the lists differ in length, a value is not finite or not greater than 0, or all pressures are equal. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when a result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.power_law_fit([10, 20, 30, 50], [0.02, 0.031, 0.04, 0.056]))
```

Output:

```text
PowerLawFit(c=0.00458404721697913, n=0.6385915549096924, r_squared=0.9998876895195851)
```

- **Method:** It fits a straight line through the logarithms of the points by least squares.

### `rc1_time_constant`

- **In plain words:** Tells you how fast a room or a wall reacts to a change in outside temperature. A large value means a slow reaction. Use it to judge how fast a simple building part warms or cools.
- **Call:** `rc1_time_constant(r: float, c: float) -> float`
- **Float32 form:** `rc1_time_constant_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | K/W | thermal resistance | greater than 0 |
| `c` | `float` | J/K | heat capacity | greater than 0 |

- **Result:** `float`. A time, in seconds when you use the units above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `r` or `c` is not finite or not greater than 0. It also fails when the product is too large to hold. Correct the input values and call again.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.rc1_time_constant(0.005, 1e7))
```

Output:

```text
50000.0
```

- **Method:** It multiplies the resistance by the heat capacity.

### `rc1_steady`

- **In plain words:** Tells you the temperature that a room reaches in the end, when the outside temperature and the heat input stay the same. Use it to see where a simple model settles.
- **Call:** `rc1_steady(r: float, t_out: float, q: float) -> float`
- **Float32 form:** `rc1_steady_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | K/W | thermal resistance | greater than 0 |
| `t_out` | `float` | any temperature unit, one for all | outside temperature | finite |
| `q` | `float` | W; negative means cooling | heat input | finite |

- **Result:** `float`. A temperature, in the unit of `t_out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `r` is not finite or not greater than 0, or `t_out` or `q` is not finite. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is too large to hold. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.rc1_steady(0.005, 5, 2000))
```

Output:

```text
15.0
```

- **Method:** It adds the resistance times the heat input to the outside temperature.

### `rc1_step`

- **In plain words:** Tells you the temperature of a room after some time, when the outside temperature and the heat input stay the same. Use it to step a simple model forward in time.
- **Call:** `rc1_step(r: float, c: float, dt: float, t0: float, t_out: float, q: float) -> float`
- **Float32 form:** `rc1_step_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | K/W | thermal resistance | greater than 0 |
| `c` | `float` | J/K | heat capacity | greater than 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `t0` | `float` | any temperature unit, one for all | start temperature | none |
| `t_out` | `float` | any temperature unit, one for all | outside temperature | none |
| `q` | `float` | W | heat input | none |

- **Result:** `float`. The temperature at the end of the step, in the unit of `t0`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, `r` or `c` is not greater than 0, or `dt` is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when the result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.rc1_step(0.005, 1e7, 3600, 18, 5, 2000))
```

Output:

```text
17.791592687433617
```

- **Method:** It moves the temperature from `t0` toward the steady temperature along an exponential curve.

### `rc1_heat_for_setpoint`

- **In plain words:** Tells you how much heat you must add during one step to bring a room to a wanted temperature at the end of the step. Use it to size a heater for a simple model.
- **Call:** `rc1_heat_for_setpoint(r: float, c: float, dt: float, t0: float, t_out: float, t_set: float) -> float`
- **Float32 form:** `rc1_heat_for_setpoint_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | K/W | thermal resistance | greater than 0 |
| `c` | `float` | J/K | heat capacity | greater than 0 |
| `dt` | `float` | s | length of the step | greater than 0 |
| `t0` | `float` | any temperature unit, one for all | start temperature | none |
| `t_out` | `float` | any temperature unit, one for all | outside temperature | none |
| `t_set` | `float` | any temperature unit, one for all | wanted temperature at the end | none |

- **Result:** `float`. A constant heat input, for example in W. A negative value means cooling.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, or `r`, `c` or `dt` is not greater than 0. It also fails when the heat is too large to hold, for example when `dt` is very small. Correct the input values and call again.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.rc1_heat_for_setpoint(0.005, 1e7, 3600, 18, 5, 20))
```

Output:

```text
8357.955348221147
```

- **Method:** It reverses the step formula to solve for the heat input.

### `two_node_steady`

- **In plain words:** Tells you the final temperatures of the air and of the mass in a room, when the outside temperature and the heat inputs stay the same. Use it to see where a two-node model settles.
- **Call:** `two_node_steady(net: TwoNode, t_out: float, q_air: float, q_mass: float) -> tuple[float, float]`
- **Float32 form:** `two_node_steady_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `TwoNode` | - | the `TwoNode` value | none |
| `t_out` | `float` | any temperature unit, one for all | outside temperature | none |
| `q_air` | `float` | W | heat input to the air | none |
| `q_mass` | `float` | W | heat input to the mass | none |

- **Result:** `tuple[float, float]`. A pair `[air, mass]` of temperatures, in the unit of `t_out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when a node has no path to the outside, or a result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
print(energy.two_node_steady(net, 5, 1000, 200))
```

Output:

```text
(15.0, 15.0)
```

- **Method:** It solves the two heat balance equations of the nodes for the steady state.

### `two_node_time_constants`

- **In plain words:** Tells you how fast a two-node model reacts. It gives one slow time and one fast time. Use it to see how long the air and the mass need to settle.
- **Call:** `two_node_time_constants(net: TwoNode) -> tuple[float, float]`
- **Float32 form:** `two_node_time_constants_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `TwoNode` | - | the `TwoNode` value | all fields finite |

- **Result:** `tuple[float, float]`. A pair `[long, short]` of times, in seconds when you use J/K and W/K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: A field is not finite, a capacity is not greater than 0, or a conductance is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when a node has no path to the outside, or a result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
print(energy.two_node_time_constants(net))
```

Output:

```text
(200325.1989600534, 1610.2849109143565)
```

- **Method:** It finds the two eigenvalues of the model and gives the inverse of each.

### `two_node_step`

- **In plain words:** Tells you the temperatures of the air and of the mass after some time, when the outside temperature and the heat inputs stay the same. Use it to step a two-node model forward in time.
- **Call:** `two_node_step(net: TwoNode, dt: float, state: Sequence[float], t_out: float, q_air: float, q_mass: float) -> tuple[float, float]`
- **Float32 form:** `two_node_step_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `TwoNode` | - | the `TwoNode` value | none |
| `dt` | `float` | s | length of the step | at least 0 |
| `state` | `Sequence[float]` | any temperature unit, one for all | the start temperatures `[air | mass]` |
| `t_out` | `float` | any temperature unit, one for all | outside temperature | none |
| `q_air` | `float` | W | heat inputs | none |
| `q_mass` | `float` | W | heat inputs | none |

- **Result:** `tuple[float, float]`. A pair `[air, mass]` of temperatures at the end of the step.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite, a capacity is not greater than 0, a conductance is below 0, or `dt` is below 0. Correct the input values and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: It also fails when a node has no path to the outside, or a result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
print(energy.two_node_step(net, 3600, (20, 19), 5, 1000, 200))
```

Output:

```text
(18.52556503634016, 18.986967529512924)
```

- **Method:** It uses the exact solution of the two linked equations over the step.

### `iso13790_5r1c_step_cn`

- **In plain words:** Steps the 5R1C building model once with the Crank-Nicolson scheme.
- **Call:** `iso13790_5r1c_step_cn(building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput) -> FiveRoneCState`
- **Float32 form:** `iso13790_5r1c_step_cn_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `building` | `FiveRoneC` | W/K, J/K | the building | conductances and capacitance greater than 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `mass` | `float` | any temperature unit | mass temperature at the start | finite |
| `inputs` | `FiveRoneCInput` | temperature, W | supply and outside temperatures and three heat flows | finite |

- **Result:** `FiveRoneCState`: mass temperature at the end and as a mean, surface and air temperatures.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

b = energy.FiveRoneC(60, 1500, 25, 1100, 90, 1.65e7)
i = energy.FiveRoneCInput(-5, -5, 200, 300, 250)
print(energy.iso13790_5r1c_step_cn(b, 3600, 20, i))
```

Output:

```text
FiveRoneCState(mass_end=19.257545534524358, mass_mean=19.62877276726218, surface=18.323021175404826, air=17.554187027632842)
```

- **Method:** Node balances, with the mass node stepped by Crank-Nicolson.

### `iso13790_5r1c_step_exact`

- **In plain words:** Steps the 5R1C building model once with the exact solution of the mass node.
- **Call:** `iso13790_5r1c_step_exact(building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput) -> FiveRoneCState`
- **Float32 form:** `iso13790_5r1c_step_exact_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `building` | `FiveRoneC` | W/K, J/K | the building | conductances and capacitance greater than 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `mass` | `float` | any temperature unit | mass temperature at the start | finite |
| `inputs` | `FiveRoneCInput` | temperature, W | supply and outside temperatures and three heat flows | finite |

- **Result:** `FiveRoneCState`: as for the Crank-Nicolson step.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

b = energy.FiveRoneC(60, 1500, 25, 1100, 90, 1.65e7)
i = energy.FiveRoneCInput(-5, -5, 200, 300, 250)
print(energy.iso13790_5r1c_step_exact(b, 3600, 20, i))
```

Output:

```text
FiveRoneCState(mass_end=19.257626109456158, mass_mean=19.626560194549025, surface=18.32096330289763, air=17.552208304068234)
```

- **Method:** Exact solution of the mass node equation.

### `iso13790_5r1c_demand_cn`

- **In plain words:** Tells you the heat flow to the air that holds the air at a set temperature over one step.
- **Call:** `iso13790_5r1c_demand_cn(building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput, set_air: float) -> float`
- **Float32 form:** `iso13790_5r1c_demand_cn_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `building` | `FiveRoneC` | W/K, J/K | the building | conductances and capacitance greater than 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `mass` | `float` | any temperature unit | mass temperature at the start | finite |
| `inputs` | `FiveRoneCInput` | temperature, W | supply and outside temperatures and three heat flows | finite |
| `set_air` | `float` | any temperature unit | wanted air temperature | finite |

- **Result:** `float`: the added heat flow in W; a negative value is cooling.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

b = energy.FiveRoneC(60, 1500, 25, 1100, 90, 1.65e7)
i = energy.FiveRoneCInput(-5, -5, 200, 300, 250)
print(energy.iso13790_5r1c_demand_cn(b, 3600, 20, i, 21))
```

Output:

```text
2284.3347288388436
```

- **Method:** The air temperature is linear in the heat flow.

### `iso13790_gain_split`

- **In plain words:** Splits internal and solar gains into the air, surface and mass shares.
- **Call:** `iso13790_gain_split(phi_int: float, phi_sol: float, air_fraction: float, a_m: float, a_t: float, h_w: float, h_surface: float) -> tuple[float, float, float]`
- **Float32 form:** `iso13790_gain_split_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi_int` | `float` | W | internal gains | finite |
| `phi_sol` | `float` | W | solar gains | finite |
| `air_fraction` | `float` | - | part of the internal gains to the air | 0 to 1 |
| `a_m` | `float` | m2 | effective mass area | at most `a_t` |
| `a_t` | `float` | m2 | total surface area | greater than 0 |
| `h_w` | `float` | W/K | window conductance | at least 0 |
| `h_surface` | `float` | W/(m2 K) | surface coefficient | greater than 0 |

- **Result:** `tuple[float, float, float]`: the air, surface and mass shares in W.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.iso13790_gain_split(400, 600, 0.5, 100, 400, 25, 9.1))
```

Output:

```text
(200.0, 594.5054945054945, 200.0)
```

- **Method:** A split in proportion to the areas; all coefficients are your inputs.

### `rc_network_steady`

- **In plain words:** Tells you the final temperature of each node of a network when nothing changes.
- **Call:** `rc_network_steady(net: RcNetwork, t_out: float, heat: Sequence[float]) -> tuple[float, ...]`
- **Float32 form:** `rc_network_steady_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `RcNetwork` | J/K, W/K | 1 to 8 nodes; `g` is symmetric with a zero diagonal | capacitances greater than 0, conductances at least 0 |
| `t_out` | `float` | any temperature unit | outside temperature | finite |
| `heat` | `Sequence[float]` | W | heat input of each node | finite |

- **Result:** `tuple[float, ...]`: one temperature for each node.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.RcNetwork([2e5, 4e6], [50, 12], [[0, 300], [300, 0]])
print(energy.rc_network_steady(net, -5, [500, 100]))
```

Output:

```text
(4.687499999999995, 4.635416666666661)
```

- **Method:** It solves the linear node balances.

### `rc_network_time_constants`

- **In plain words:** Tells you the time constants of a network.
- **Call:** `rc_network_time_constants(net: RcNetwork) -> tuple[float, ...]`
- **Float32 form:** `rc_network_time_constants_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `RcNetwork` | J/K, W/K | 1 to 8 nodes; `g` is symmetric with a zero diagonal | capacitances greater than 0, conductances at least 0 |

- **Result:** `tuple[float, ...]`: one time in s for each node, the longest first.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.RcNetwork([2e5, 4e6], [50, 12], [[0, 300], [300, 0]])
print(energy.rc_network_time_constants(net))
```

Output:

```text
(75615.63423683662, 551.0324298300802)
```

- **Method:** The inverses of the eigenvalues of the model.

### `rc_network_step_exact`

- **In plain words:** Tells you the node temperatures after some time, with constant inputs.
- **Call:** `rc_network_step_exact(net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]) -> tuple[float, ...]`
- **Float32 form:** `rc_network_step_exact_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `RcNetwork` | J/K, W/K | 1 to 8 nodes; `g` is symmetric with a zero diagonal | capacitances greater than 0, conductances at least 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `state` | `Sequence[float]` | any temperature unit | start temperature of each node | finite |
| `t_out` | `float` | any temperature unit | outside temperature | finite |
| `heat` | `Sequence[float]` | W | heat input of each node | finite |

- **Result:** `tuple[float, ...]`: one temperature for each node.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.RcNetwork([2e5, 4e6], [50, 12], [[0, 300], [300, 0]])
print(energy.rc_network_step_exact(net, 3600, [20, 15], -5, [500, 100]))
```

Output:

```text
(13.449877919094778, 14.770225893803321)
```

- **Method:** The matrix exponential.

### `rc_network_step_cn`

- **In plain words:** Steps a network once with the Crank-Nicolson scheme.
- **Call:** `rc_network_step_cn(net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]) -> tuple[float, ...]`
- **Float32 form:** `rc_network_step_cn_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `net` | `RcNetwork` | J/K, W/K | 1 to 8 nodes; `g` is symmetric with a zero diagonal | capacitances greater than 0, conductances at least 0 |
| `dt` | `float` | s | length of the step | at least 0 |
| `state` | `Sequence[float]` | any temperature unit | start temperature of each node | finite |
| `t_out` | `float` | any temperature unit | outside temperature | finite |
| `heat` | `Sequence[float]` | W | heat input of each node | finite |

- **Result:** `tuple[float, ...]`: one temperature for each node.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is out of its limits. Correct the value and call again. A sequence of the wrong length raises `ValueError`.
  - `NoValueError` (also an `ArithmeticError`). Cause: no finite result exists for these inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

net = energy.RcNetwork([2e5, 4e6], [50, 12], [[0, 300], [300, 0]])
print(energy.rc_network_step_cn(net, 3600, [20, 15], -5, [500, 100]))
```

Output:

```text
(10.18318926046665, 14.911198307754294)
```

- **Method:** The Crank-Nicolson scheme.

### `heating_energy_year`

- **In plain words:** Tells you the heating energy of a building for a whole year, when you know the mean outside temperature of each month. One call gives the base temperature, the degree days and the energy of each month and of the year, the heat, and the mean heat power. A caller with measured inputs uses `degree_day_energy_u`, `balance_point_u` and `hdd_monthly_erbs_u`.
- **Call:** `heating_energy_year(mean_temperatures: Sequence[float], daily_sigmas: Sequence[float], leap_year: bool, t_set: float, gains: float, ua: float, efficiency: float) -> HeatingYear`
- **Float32 form:** `heating_energy_year_f32` has the same arguments. It does its sums in 32-bit numbers. It returns a `HeatingYear` of Python `float` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mean_temperatures` | `Sequence[float]` | degC | mean outside temperature of each month, January first | 12 finite values |
| `daily_sigmas` | `Sequence[float]` | K | standard deviation of the daily means in each month | 12 finite values above 0 |
| `leap_year` | `bool` | none | true gives 29 days in February | none |
| `t_set` | `float` | degC | wanted indoor temperature | finite |
| `gains` | `float` | W | mean free heat from sun, people and devices | finite, at least 0 |
| `ua` | `float` | W/K | heat-loss coefficient of the building | finite, above 0 |
| `efficiency` | `float` | fraction | 0.9 for a boiler; the mean coefficient of performance for a heat pump | finite, above 0 |

- **Result:** `HeatingYear`, a frozen dataclass with `base_temperature` (degC), `degree_days` (12 values, K d), `degree_days_year` (K d), `energy_kwh_months` (12 values, kWh), `energy_kwh_year` (kWh), `heat_kwh_year` (kWh) and `mean_power_w` (W).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite or is out of range, or a list does not have 12 values; the error names the argument (`mean_temperatures_len` for the list length). Correct the input and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: A result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

y = energy.heating_energy_year([5.0] * 12, [2.0] * 12, True, 20.0, 0.0, 150.0, 3.0)
print(y.base_temperature, y.degree_days_year, y.heat_kwh_year, y.energy_kwh_year)
```

Output:

```text
20.0 5501.790616247724 19806.44621849181 6602.148739497269
```

- **Method:** It finds the base temperature with `balance_point`, the degree days of each month with `hdd_monthly_erbs`, and the energy with `degree_day_energy`. The Erbs formula estimates degree days from monthly means. Hot water is not included.

### `heating_energy_from_degree_days`

- **In plain words:** Tells you the heat and the energy of a year, when you know its degree days already. A caller with measured inputs uses `degree_day_energy_u`, `balance_point_u` and `hdd_monthly_erbs_u`.
- **Call:** `heating_energy_from_degree_days(degree_days_year: float, ua: float, efficiency: float) -> HeatingDegreeDays`
- **Float32 form:** `heating_energy_from_degree_days_f32` has the same arguments. It does its sums in 32-bit numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `degree_days_year` | `float` | K d | heating degree days of the year | finite, at least 0 |
| `ua` | `float` | W/K | heat-loss coefficient of the building | finite, at least 0 |
| `efficiency` | `float` | fraction | 0.9 for a boiler | finite, above 0 |

- **Result:** `HeatingDegreeDays`, a frozen dataclass with `heat_kwh` (the heat that the building needs) and `energy_kwh` (the energy that the heating system uses), both in kWh.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: An input is not finite or is out of range; the error names the argument. Correct the input and call again.
  - `NoValueError` (also an `ArithmeticError`). Cause: A result is not finite. Use smaller inputs.
- **Example:**

```python
import pyrmathenergybasic as energy

print(energy.heating_energy_from_degree_days(2000.0, 200.0, 0.8))
```

Output:

```text
HeatingDegreeDays(heat_kwh=9600.0, energy_kwh=12000.0)
```

- **Method:** The heat is `24 * ua * degree_days_year / 1000` kWh. The energy is the heat divided by `efficiency`.

## Errors

A function raises an error when an input is not valid or when a result is not finite.

- `InvalidInputError` is also a `ValueError`. An input is not valid. Correct the input.
- `NoValueError` is also an `ArithmeticError`. A result is not finite. Use smaller inputs.
- Both are subclasses of `EnergyBasicError`, which is an `Exception`.
- `LibraryNotFoundError` is also an `OSError`. It means that the compiled library did not load.

Each `EnergyBasicError` has these attributes:

- `code`: the full status code.
- `status`: the kind of the status, as a number.
- `status_name`: the name of the kind.
- `position`: the zero-based position of the argument that is wrong, or `None`.
- `name`: the name of the input that is wrong.
- `reason`: a short text for a person.

```python
import pyrmathenergybasic as energy

try:
    energy.rc1_time_constant(0.0, 1e7)
except energy.InvalidInputError as error:
    print(error.name, "|", error.reason, "|", error.position)
try:
    energy.hdd_mean(10, 5, 18)
except ValueError as error:
    print(type(error).__name__, error.code, error.status)
```

Output:

```text
r | must be finite and greater than 0 | 0
InvalidInputError 513 1
```

## Number types

The plain name chooses a number form from its real arguments. Python `float` inputs use the
same 64-bit calculation as before. All `int` or `fractions.Fraction` inputs use the ratio form.
An exact result is a `Fraction`; a rounded ratio result is a `float`. When a `float` is mixed
with exact inputs, the plain form runs. Each integer must fit a float exactly: `2**53 + 1`
is refused in a rounded or mixed call. Fractions in a mixed call are rounded to a float.
`bool` is refused as a real input. Ratio numerators and denominators must fit signed 64-bit
integers, and a denominator of zero is an error.

All `numpy.float32` scalar inputs select the 32-bit form. The package never imports numpy:
it recognizes this type only after your program imports it. The existing `_f32` names still
select the 32-bit form explicitly and return Python floats. Inputs or results outside its
range raise an error.

```python
from fractions import Fraction
import pyrmathenergybasic as energy

print(energy.balance_point(21.0, 600.0, 200.0))
print(repr(energy.balance_point(21, 600, 200)))
print(repr(energy.balance_point(Fraction(21), Fraction(1, 3), Fraction(2))))
print(energy.balance_point_f32(21.0, 600.0, 200.0))
```

Output:

```text
18.0
Fraction(18, 1)
Fraction(125, 6)
18.0
```

For example, after `import numpy as np`, `energy.balance_point(np.float32(21),
np.float32(600), np.float32(200))` returns `18.0` through the 32-bit backend.

The following bindings retain their plain and explicit `_f32` forms. They have no ratio or
integer form because the C ratio ABI has no representation for their list, structure, array,
or multi-value output. Their integer inputs continue to be converted for the plain form:
`two_node_steady`, `two_node_time_constants`, `two_node_step`, `power_law_fit`, `hdd_hourly`,
`cdd_hourly`, `degree_day_sum`, `iso13790_5r1c_step_cn`, `iso13790_5r1c_step_exact`,
`iso13790_5r1c_demand_cn`, `iso13790_gain_split`, `rc_network_steady`,
`rc_network_time_constants`, `rc_network_step_exact`, `rc_network_step_cn`,
`heating_energy_from_degree_days`, `heating_energy_year`.

## Accuracy

The library was compared with high-precision reference values. The comparison covers 32 functions, in 64-bit and in 32-bit numbers. The largest error is 3.389 units of `eps * scale`. Here `eps` is the smallest relative step of the number type, and `scale` is the size of the terms in the sum. The limit for a pass is 16 units. The [full report](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json) is in the repository. The Python results have the same bits as the Rust results for all rows that were compared.

## Release notes

Newest first. These notes list what a Python user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md) has all releases.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-11)

Package `pyrmathenergybasic` on PyPI.

- New: the library as a Python package. It needs only the Python standard library.
- The wheels hold the compiled library. The wheels exist for Linux, macOS and Windows.
- The results have the same bits as the Rust library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

The batch functions are in the Rust library only.

Not in this language: balance_point_batch, degree_day_energy_batch, ua_from_energy_batch, air_changes_per_hour_batch, batch_kernel balance_point_u, balance_point_propagate, degree_day_energy_u, degree_day_energy_propagate, ua_from_energy_u, ua_from_energy_propagate, hdd_single_triangle_u, hdd_single_triangle_propagate, cdd_single_triangle_u, cdd_single_triangle_propagate, hdd_double_triangle_u, hdd_double_triangle_propagate, cdd_double_triangle_u, cdd_double_triangle_propagate, hdd_mean_u, hdd_mean_propagate, cdd_mean_u, cdd_mean_propagate, hdd_met_office_u, hdd_met_office_propagate, cdd_met_office_u, cdd_met_office_propagate, sherman_grimsrud_flow_u, sherman_grimsrud_flow_propagate, enhanced_flow_u, enhanced_flow_propagate, air_changes_per_hour_u, air_changes_per_hour_propagate, ach_from_decay_u, ach_from_decay_propagate, ach_from_constant_injection_u, ach_from_constant_injection_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
