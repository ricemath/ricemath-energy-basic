# Install pyrmathenergybasic

Install the package from PyPI with pip.

```sh
pip install pyrmathenergybasic
```

## Python versions

The package needs Python 3.10 or newer (`requires-python = ">=3.10"`).
It has no runtime dependency.
The wheel tag is `py3-none-<platform>`. One wheel works for each Python 3 version on that platform.
The package uses `ctypes`, so the wheel does not depend on a Python ABI.

## Virtual environment

Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathenergybasic
```

Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathenergybasic
```

## Check the install

Run this command. It prints a number.

```sh
python -c "import pyrmathenergybasic as e; print(e.hdd_met_office(5, 20, 15.5))"
```

## When no wheel matches your platform

Pip then builds the package from source. You need Rust and `cargo`.
The file `rust-toolchain.toml` selects the `stable` channel.
The build compiles the C library with `cargo build --release --locked -p ricemath-energy-basic-capi`.
It copies the library into `pyrmathenergybasic/_lib/`.

The gate builds the wheel from the repository root with this command:

```sh
python3 -m pip wheel --no-deps --no-build-isolation --no-index -w target/wheels ./python
```

This command needs `setuptools` (version 77 or newer) and `wheel` in the current environment.
Remove `--no-index` if pip must download them.

### Use a C library that you built

Set `RICEMATH_ENERGY_BASIC_LIB` to the path of the library file.
The package loads this file before the library in the wheel.

```sh
export RICEMATH_ENERGY_BASIC_LIB=/opt/energy/libricemath_energy_basic_capi.so
```

The file name is `libricemath_energy_basic_capi.so` on Linux, `libricemath_energy_basic_capi.dylib` on macOS and `ricemath_energy_basic_capi.dll` on Windows.

### Error when no library is found

The import raises `LibraryNotFoundError` (a subclass of `OSError`). The message looks like this:

```text
Native library missing: RICEMATH_ENERGY_BASIC_LIB=None; wheel=<path>/_lib/<file>; default=<path>/target/release/<file>
```

## Uninstall

```sh
pip uninstall pyrmathenergybasic
```
