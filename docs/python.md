# Python

## Status

Parts 1 to 5 are done: the package, scalar and structured calls, fixture replay,
thread checks, and this checked example. The package `python/pyrmathenergybasic`
is built as platform wheels named `pyrmathenergybasic` with the C library inside
(`.github/workflows/wheels.yml`); the gate builds, installs and replays the wheel
of the host.

## Install

```sh
pip install pyrmathenergybasic
```

```python
import pyrmathenergybasic
```

The PyPI page of the package shows [python/README.md](../python/README.md). The wheel is built by maturin (`cp311-abi3-<platform>`) and has no runtime dependency. It
uses the compiled pyo3 module `pyrmathenergybasic._native_pyo3` and also holds the ctypes
layer and the C library. `import pyrmathenergybasic` takes the compiled module when it
imports, and the ctypes layer otherwise (a checkout without a wheel build);
`pyrmathenergybasic.BACKEND` is `"pyo3"` or `"ctypes"`. The package
loads the C library from `RICEMATH_ENERGY_BASIC_LIB` when it is set, else from
`_lib/` next to `_native.py` (the installed wheel), else from `target/release/`
of the checkout. To build a wheel from the checkout (needs Rust):

```sh
cargo build --release -p ricemath-energy-basic-capi
mkdir -p python/pyrmathenergybasic/_lib
cp target/release/libricemath_energy_basic_capi.so python/pyrmathenergybasic/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release -o ../target/wheels)
```

## ctypes vs pyo3 call overhead

A ctypes call converts each argument in Python and crosses the C ABI through libffi. The
pyo3 module reads the arguments in Rust and calls the Rust core directly, so a scalar
call costs less. Both release the GIL during the calculation. Measured numbers are in the
commit message of the row that added the module.

## Why ctypes

The package is pure Python over the stateless C library, using `ctypes` and the
Python standard library only. Users with a built shared library need no compiler
to run the Python package. Building that library from this checkout needs Rust.
The binding delegates calculations and input validation to the C library.

## Setup

From the repository root, build the shared library:

```sh
cargo build --release -p ricemath-energy-basic-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to import from the checkout. By default the package looks
in `target/release` for `libricemath_energy_basic_capi.so` on Linux,
`libricemath_energy_basic_capi.dylib` on macOS, or
`ricemath_energy_basic_capi.dll` on Windows. To use a shared library elsewhere,
set `RICEMATH_ENERGY_BASIC_LIB=<path>` as well as making the Python package
importable. An explicitly configured path takes precedence over the default.
A missing library raises `LibraryNotFoundError` and reports both locations.

## API

Every calculation has an f64 function and an `_f32` twin with the same Python
arguments. Python floats carry both result types; `_f32` rounds inputs to f32
and returns the native f32 result exactly represented as a Python float.
The table gives the corresponding C symbols (the C arguments additionally
include caller-owned output and error-detail pointers).

| Python f64 | Python f32 | C f64 | C f32 |
|---|---|---|---|
| `hdd_mean` | `hdd_mean_f32` | `rm_energybasic_hdd_mean` | `rm_energybasic_hdd_mean_f32` |
| `cdd_mean` | `cdd_mean_f32` | `rm_energybasic_cdd_mean` | `rm_energybasic_cdd_mean_f32` |
| `hdd_met_office` | `hdd_met_office_f32` | `rm_energybasic_hdd_met_office` | `rm_energybasic_hdd_met_office_f32` |
| `cdd_met_office` | `cdd_met_office_f32` | `rm_energybasic_cdd_met_office` | `rm_energybasic_cdd_met_office_f32` |
| `hdd_single_sine` | `hdd_single_sine_f32` | `rm_energybasic_hdd_single_sine` | `rm_energybasic_hdd_single_sine_f32` |
| `cdd_single_sine` | `cdd_single_sine_f32` | `rm_energybasic_cdd_single_sine` | `rm_energybasic_cdd_single_sine_f32` |
| `hdd_double_sine` | `hdd_double_sine_f32` | `rm_energybasic_hdd_double_sine` | `rm_energybasic_hdd_double_sine_f32` |
| `cdd_double_sine` | `cdd_double_sine_f32` | `rm_energybasic_cdd_double_sine` | `rm_energybasic_cdd_double_sine_f32` |
| `cdd_single_sine_horizontal` | `cdd_single_sine_horizontal_f32` | `rm_energybasic_cdd_single_sine_horizontal` | `rm_energybasic_cdd_single_sine_horizontal_f32` |
| `cdd_single_sine_vertical` | `cdd_single_sine_vertical_f32` | `rm_energybasic_cdd_single_sine_vertical` | `rm_energybasic_cdd_single_sine_vertical_f32` |
| `cdd_double_sine_horizontal` | `cdd_double_sine_horizontal_f32` | `rm_energybasic_cdd_double_sine_horizontal` | `rm_energybasic_cdd_double_sine_horizontal_f32` |
| `cdd_double_sine_vertical` | `cdd_double_sine_vertical_f32` | `rm_energybasic_cdd_double_sine_vertical` | `rm_energybasic_cdd_double_sine_vertical_f32` |
| `hdd_monthly_erbs` | `hdd_monthly_erbs_f32` | `rm_energybasic_hdd_monthly_erbs` | `rm_energybasic_hdd_monthly_erbs_f32` |
| `cdd_monthly_erbs` | `cdd_monthly_erbs_f32` | `rm_energybasic_cdd_monthly_erbs` | `rm_energybasic_cdd_monthly_erbs_f32` |
| `balance_point` | `balance_point_f32` | `rm_energybasic_balance_point` | `rm_energybasic_balance_point_f32` |
| `degree_day_energy` | `degree_day_energy_f32` | `rm_energybasic_degree_day_energy` | `rm_energybasic_degree_day_energy_f32` |
| `ua_from_energy` | `ua_from_energy_f32` | `rm_energybasic_ua_from_energy` | `rm_energybasic_ua_from_energy_f32` |
| `rc1_time_constant` | `rc1_time_constant_f32` | `rm_energybasic_rc1_time_constant` | `rm_energybasic_rc1_time_constant_f32` |
| `rc1_steady` | `rc1_steady_f32` | `rm_energybasic_rc1_steady` | `rm_energybasic_rc1_steady_f32` |
| `rc1_step` | `rc1_step_f32` | `rm_energybasic_rc1_step` | `rm_energybasic_rc1_step_f32` |
| `rc1_heat_for_setpoint` | `rc1_heat_for_setpoint_f32` | `rm_energybasic_rc1_heat_for_setpoint` | `rm_energybasic_rc1_heat_for_setpoint_f32` |
| `sherman_grimsrud_flow` | `sherman_grimsrud_flow_f32` | `rm_energybasic_sherman_grimsrud_flow` | `rm_energybasic_sherman_grimsrud_flow_f32` |
| `enhanced_flow` | `enhanced_flow_f32` | `rm_energybasic_enhanced_flow` | `rm_energybasic_enhanced_flow_f32` |
| `air_changes_per_hour` | `air_changes_per_hour_f32` | `rm_energybasic_air_changes_per_hour` | `rm_energybasic_air_changes_per_hour_f32` |
| `stack_pressure` | `stack_pressure_f32` | `rm_energybasic_stack_pressure` | `rm_energybasic_stack_pressure_f32` |
| `wind_pressure` | `wind_pressure_f32` | `rm_energybasic_wind_pressure` | `rm_energybasic_wind_pressure_f32` |
| `power_law_flow` | `power_law_flow_f32` | `rm_energybasic_power_law_flow` | `rm_energybasic_power_law_flow_f32` |
| `leakage_area` | `leakage_area_f32` | `rm_energybasic_leakage_area` | `rm_energybasic_leakage_area_f32` |
| `superpose_flows` | `superpose_flows_f32` | `rm_energybasic_superpose_flows` | `rm_energybasic_superpose_flows_f32` |
| `two_node_steady` | `two_node_steady_f32` | `rm_energybasic_two_node_steady` | `rm_energybasic_two_node_steady_f32` |
| `two_node_time_constants` | `two_node_time_constants_f32` | `rm_energybasic_two_node_time_constants` | `rm_energybasic_two_node_time_constants_f32` |
| `two_node_step` | `two_node_step_f32` | `rm_energybasic_two_node_step` | `rm_energybasic_two_node_step_f32` |
| `power_law_fit` | `power_law_fit_f32` | `rm_energybasic_power_law_fit` | `rm_energybasic_power_law_fit_f32` |
| `hdd_hourly` | `hdd_hourly_f32` | `rm_energybasic_hdd_hourly` | `rm_energybasic_hdd_hourly_f32` |
| `cdd_hourly` | `cdd_hourly_f32` | `rm_energybasic_cdd_hourly` | `rm_energybasic_cdd_hourly_f32` |
| `degree_day_sum` | `degree_day_sum_f32` | `rm_energybasic_degree_day_sum` | `rm_energybasic_degree_day_sum_f32` |
| `iso13790_5r1c_step_cn` | `iso13790_5r1c_step_cn_f32` | `rm_energybasic_iso13790_5r1c_step_cn` | `rm_energybasic_iso13790_5r1c_step_cn_f32` |
| `iso13790_5r1c_step_exact` | `iso13790_5r1c_step_exact_f32` | `rm_energybasic_iso13790_5r1c_step_exact` | `rm_energybasic_iso13790_5r1c_step_exact_f32` |
| `iso13790_5r1c_demand_cn` | `iso13790_5r1c_demand_cn_f32` | `rm_energybasic_iso13790_5r1c_demand_cn` | `rm_energybasic_iso13790_5r1c_demand_cn_f32` |
| `iso13790_gain_split` | `iso13790_gain_split_f32` | `rm_energybasic_iso13790_gain_split` | `rm_energybasic_iso13790_gain_split_f32` |
| `rc_network_steady` | `rc_network_steady_f32` | `rm_energybasic_rc_network_steady` | `rm_energybasic_rc_network_steady_f32` |
| `rc_network_time_constants` | `rc_network_time_constants_f32` | `rm_energybasic_rc_network_time_constants` | `rm_energybasic_rc_network_time_constants_f32` |
| `rc_network_step_exact` | `rc_network_step_exact_f32` | `rm_energybasic_rc_network_step_exact` | `rm_energybasic_rc_network_step_exact_f32` |
| `rc_network_step_cn` | `rc_network_step_cn_f32` | `rm_energybasic_rc_network_step_cn` | `rm_energybasic_rc_network_step_cn_f32` |
| `heating_energy_year` | `heating_energy_year_f32` | `rm_energybasic_heating_energy_year` | `rm_energybasic_heating_energy_year_f32` |
| `heating_energy_from_degree_days` | `heating_energy_from_degree_days_f32` | `rm_energybasic_heating_energy_from_degree_days` | `rm_energybasic_heating_energy_from_degree_days_f32` |

Scalar calls take arguments in the order listed in [the C API](c-api.md#calls-and-data).
`hdd_hourly` and `cdd_hourly` take `(temps, base)`; `degree_day_sum` takes
`(days, base, kind, method)`, where each day is a `(minimum, maximum)` pair.
`power_law_fit` takes `(dp, q)` sequences and returns `PowerLawFit`.
`two_node_steady` takes `(net, t_out, q_air, q_mass)`;
`two_node_time_constants` takes `(net)`; `two_node_step` takes
`(net, dt, state, t_out, q_air, q_mass)`, where `state` is `(air, mass)`.
Two-node results are tuples in air/mass order, except time constants, which
are in long/short order. Inputs use one consistent set of caller-chosen units;
stack temperatures must be absolute. The binding does no unit conversion.

| Public type | Fields or members |
|---|---|
| `TwoNode` | Frozen dataclass: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` |
| `PowerLawFit` | Frozen dataclass: `c`, `n`, `r_squared` (in log space) |
| `DegreeDayKind` | Integer enum: `HEATING = 0`, `COOLING = 1` |
| `DailyMethod` | Integer enum: `MEAN = 0`, `MET_OFFICE = 1`, `SINGLE_SINE = 2` |
| `EnergyBasicError` | Base native exception: `code`, `status`, `status_name`, `position`, `name`, `reason` |
| `InvalidInputError` | Native invalid input; also a `ValueError`; inherits all native error fields |
| `NoValueError` | Native no finite result; also an `ArithmeticError`; inherits all native error fields |
| `FiveRoneC` | 5R1C building |
| `FiveRoneCInput` | 5R1C step inputs |
| `FiveRoneCState` | 5R1C step result |
| `HeatingYear` | Heating of one building for one year (`heating_energy_year`) |
| `HeatingDegreeDays` | Heat and energy of a year from its degree days |
| `RcNetwork` | Network of 1 to 8 nodes |
| `LibraryNotFoundError` | Library loading failure; an `OSError`, without native error fields |
| `NearLimitWarning` | A `UserWarning`: an input is within two deviations of a limit or seam |

For native errors, `code` is the complete C status code, `status` its kind, and
`status_name` its kind name. `position` is the zero-based C argument position,
or `None` when the code has no position. `name` is the original core input
field (for example `c_air`); `reason` explains the failure. These values are
copied from each call's own detail struct before the exception is raised.

## Threads

The C library has no stored state. Each call owns its output and error-detail
storage, and `ctypes.CDLL` releases the Python lock during the C call.
The thread test uses eight workers to run all fixture arguments four times,
checking results bit for bit against serial calls and comparing error class,
code and name. It also passes an error code from a null-detail call to another
thread, which decodes its kind and position after making a different failing
call. Concurrent calls need no shared error object.

## Equal bits

The part 4 replay calls every one of the 36 functions in f64 and f32 through
the public Python API. All 5,052 fixture rows match the native build's result
bits or error codes and names, including sine cutoff cases. f32 outputs are
compared as their exact f64 representations. This proves binding agreement for
these fixtures; [the core validation routes](../PLAN.md#sources-and-validation-routes)
check the mathematical results separately.

## Uncertain inputs

A call with numbers is unchanged: it returns a number and does not import `pyrmathuncertain`.
A call whose input has `nominal` and `std_dev` returns an uncertain value. The call goes through the C
`_propagate` function of the same name, so the nominal result equals the plain result bit for bit.
Linked inputs use the full covariance, a `NearLimitWarning` marks an input near a limit or seam, and a
sequence of uncertain values is rejected. See the
[Uncertain inputs part of the package page](../python/README.md#uncertain-inputs) for side by side examples.

## Example

[python/examples/example.py](../python/examples/example.py) calls daily and summed
degree days, a balance point, infiltration, a blower-door fit, and both RC models.
It also calls f32 and catches two input errors. Run it with the setup command
above. The pytest step of the gate compares its output with this block and
with the [C example output](c-api.md#example). f64 values use `%.17g`, and f32
values use `%.9g`.

<!-- expected output of python/examples/example.py -->
```text
hdd_met_office 4.125
hdd_single_sine 4.0809883631383626
degree_day_sum 8.6524889409269878
balance_point 18
enhanced_flow 0.046927669963889612
power_law_fit 0.09415418501195208 0.62872002987616427 0.99998771599245961
rc1_step 20
two_node_step 18.525565036340161 18.986967529512924
hdd_single_sine_f32 4.08098793
error code=513 kind=1 name=invalid_input position=1 field=t_max reason=must be at least t_min
error code=257 kind=1 name=invalid_input position=0 field=c_air reason=must be finite and greater than 0
```
