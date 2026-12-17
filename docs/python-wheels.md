# pyrmathenergybasic wheels

The workflow `.github/workflows/wheels.yml` calls the shared wheel workflow.
It runs on a `py-v*` tag or by hand.
The shared workflow builds one wheel for each platform below.
Linux wheels use a manylinux tag. PyPI refuses `linux_*` tags.

| Operating system | CPU | Wheel platform tag |
| --- | --- | --- |
| Linux | x86_64 | `manylinux*_x86_64` |
| Linux | aarch64 | `manylinux*_aarch64` |
| macOS | x86_64 | `macosx_*_x86_64` |
| macOS | arm64 | `macosx_*_arm64` |
| Windows | AMD64 | `win_amd64` |

maturin selects the exact tag at build time. This repository sets no minimum version.
The workflow builds no musllinux wheel and no source distribution.

## Inside a wheel

- The Python package `pyrmathenergybasic`: a `ctypes` layer over the C library.
- The compiled module `pyrmathenergybasic._native_pyo3`.
- The C library of the crate, in `pyrmathenergybasic/_lib/`.
- The type stubs `__init__.pyi` and the marker file `py.typed`.

The wheel has no runtime dependency.

## Tests in the build

The shared workflow installs the wheel and runs `python/tests/test_replay.py`.
The test runs with `RICEMATH_ENERGY_BASIC_LIB` unset.
It compares the results with the native Rust results bit for bit.

## Release

The shared workflow stores one artifact for each platform.
Each artifact name starts with `wheels-`.
The `publish` job stays in `.github/workflows/wheels.yml`.
It uses the environment `pypi`.
It runs only on a `py-v*` tag, after every build succeeds.
It publishes with trusted publishing. It uses no token and no secret.
The file `.github/workflows/release.yml` runs on a `v*` tag.
It publishes the Rust crate, not the Python wheels.
