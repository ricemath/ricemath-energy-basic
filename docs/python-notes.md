# pyrmathenergybasic: notes for Python users

## Backend

The package uses `ctypes` over a C library. It has no pyo3 module.
To see the loaded library, read `pyrmathenergybasic._native.LIB._name`.
Set `RICEMATH_ENERGY_BASIC_LIB` to load a different library file.

## Number types

Each function takes a Python `int` or `float` and returns a `float`.
Each function has an f64 form and an f32 form with the suffix `_f32`, for example `hdd_mean_f32`.
The f32 form converts the inputs to single precision. It still returns a Python `float`.
A `str` raises `ctypes.ArgumentError`.

```python
import pyrmathenergybasic as energy

print(energy.hdd_mean(5, 20, 15.5))
print(energy.hdd_mean_f32(5.0, 20.0, 15.5))
```

## Sequences in, tuples out

Sequence inputs accept a `list`, a `tuple`, an `array.array` or a `memoryview` of numbers.
The tests do not use NumPy arrays. An iterator has no `len()` and raises `TypeError`.
An empty sequence raises `InvalidInputError`.
A function with two outputs returns a `tuple`.
`power_law_fit` returns a `PowerLawFit` with the fields `c`, `n` and `r_squared`.
`degree_day_sum` takes a sequence of `(t_min, t_max)` pairs.

```python
import array
import pyrmathenergybasic as energy

print(energy.hdd_hourly(array.array("d", [1, 2, 30]), 15))
net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
print(energy.two_node_steady(net, 5, 0, 0))
```

## NaN and infinity

The C library rejects a NaN and an infinity. The call raises `InvalidInputError`.

```python
import pyrmathenergybasic as energy

try:
    energy.hdd_mean(float("nan"), 20, 15.5)
except energy.InvalidInputError as error:
    print(error)
```

## Exceptions

All native errors derive from `EnergyBasicError`.

| Class | Also derives from | C status |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | 1 (`invalid_input`) |
| `NoValueError` | `ArithmeticError` | 2 |

The exception has the attributes `code`, `status`, `status_name`, `position` (the argument index, or `None`), `name` (the input name) and `reason`.
A wrong number of arguments raises `TypeError`.
`LibraryNotFoundError` (an `OSError`) is raised at import when no library is found.

## Keyword arguments

Each scalar function takes its inputs by position or by name.
No input has a default value.

```python
import pyrmathenergybasic as energy

print(energy.hdd_mean(t_min=5, t_max=20, base=15.5))
```

## Threads and the GIL

`ctypes` releases the GIL during each C call.
The C library keeps no state, and each call owns its error detail.
`python/tests/test_threads.py` compares calls from eight threads with serial calls.

## Selectors

`degree_day_sum` takes the enums `DegreeDayKind` (`HEATING`, `COOLING`) and `DailyMethod` (`MEAN`, `MET_OFFICE`, `SINGLE_SINE`).
Both are `IntEnum` classes.

```python
import pyrmathenergybasic as energy

kind = energy.DegreeDayKind.HEATING
method = energy.DailyMethod.SINGLE_SINE
print(energy.degree_day_sum([(5, 15)], 15.5, kind, method))
```

## Differences from the Rust API

- The function names are the Rust names, with `_f32` for single precision.
- A failed call raises an exception. It does not return a `Result`.
- A two-node network is a `TwoNode` dataclass.
- The results have the same bits as the Rust crate (`python/tests/test_replay.py`).

## Source package and free-threaded Python

The source package holds the Rust sources and no built library. The pyo3 module file keeps the C exports, and the ctypes layer loads that file when no other library is found. The free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, because the abi3 wheels cannot run on that build. The release workflow names both extra artifacts `extra-...`, so the publish job does not take them.
