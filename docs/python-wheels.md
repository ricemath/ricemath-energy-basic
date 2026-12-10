# pyrmathenergybasic wheels

The workflow `.github/workflows/wheels.yml` builds one wheel for each platform below.
It runs on a `py-v*` tag or by hand. It uses maturin-action (`manylinux: auto`).
On Linux a `before-script-linux` step builds the C library inside the manylinux container (target folder `target/wheel-linux`), so the wheel carries a manylinux library. PyPI refuses `linux_*` tags.

| Operating system | CPU | Runner | Wheel platform tag |
| --- | --- | --- | --- |
| Linux | x86_64 | ubuntu-24.04 | `manylinux*_x86_64` |
| Linux | aarch64 | ubuntu-24.04-arm | `manylinux*_aarch64` |
| macOS | x86_64 | macos-15-intel | `macosx_*_x86_64` |
| macOS | arm64 | macos-15 | `macosx_*_arm64` |
| Windows | AMD64 | windows-2022 | `win_amd64` |

maturin selects the exact tag (the glibc or macOS version) at build time. The repository sets no minimum version.
The workflow builds no musllinux wheel and no source distribution.

## Inside a wheel

- The Python package `pyrmathenergybasic`: a `ctypes` layer over the C library.
- The C library of the crate, in `pyrmathenergybasic/_lib/`.
- The type stubs `__init__.pyi` and the marker file `py.typed`.

The wheel has no compiled Python extension module and no runtime dependency.

## Tests in the build

Each build installs the wheel and runs `python/tests/test_replay.py` against it.
The test runs with `RICEMATH_ENERGY_BASIC_LIB` unset.
It compares the results with the native Rust results bit for bit.

## Release

The wheels workflow keeps the wheels as one artifact for each platform.
It has no publish step and no secret.
The file `.github/workflows/release.yml` also runs on a `v*` tag.
It handles the Rust crate, not the Python wheels.
