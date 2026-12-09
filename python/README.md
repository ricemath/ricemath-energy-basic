# pyrmathenergybasic

Building energy basics for Python: degree days (mean, Met Office, sine methods,
monthly Erbs), balance point and degree-day energy, one- and two-node RC thermal
models, and air leakage (power-law fit, stack and wind pressure, infiltration).
Every function exists in f64 and f32 and gives the same bits as the Rust crate
`ricemath-energy-basic`.

```sh
pip install pyrmathenergybasic
```

Read the [install guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/python-notes.md).

```python
import pyrmathenergybasic
```

The wheel holds the C library of the crate and loads it with `ctypes`; it has no
runtime dependency. Licence: MIT OR Apache-2.0.
