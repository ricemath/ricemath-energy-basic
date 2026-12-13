# ricemath.energybasic, for MATLAB and Octave

@LANGUAGES@

@PLAIN@

`ricemath.energybasic` is the MATLAB and Octave package of this library. It is a set of functions. All calls use real numbers. Each call works on one number or on whole arrays.

## Install

This package is in this repository only. It is in no package registry and it has no File Exchange upload. Build it from a checkout.

Supported:

- Octave 8 or later, with the Octave development tool `mkoctfile`. The gate builds and tests this way on Linux.
- MATLAB R2018a or later, with a configured C compiler. The gate does not run the MATLAB build.
- Rust and Python 3 for the build. A built package needs neither.
- The compiled gateway (a MEX file) is specific to one operating system, one processor type and one Octave version. Build it again for another host.

### Build with Octave

Run these commands from the checkout root. They build the C library and the gateway.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_energybasic_mex.mex
```

Then make the functions available in Octave. This is the import line:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.energybasic.version()
```

To build an Octave package archive and install it, run this from the checkout root:

```octave
addpath(fullfile(pwd, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_energybasic_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-energybasic');
```

`build_pkg` makes `ricemath-energybasic-0.1.1.tar.gz` in `out_dir`. Use an output folder outside the checkout. The install step needs no compiler. `pkg install -local` adds the package to your user package list.

### Build with MATLAB

Build the C library as above. On Linux, run this in MATLAB from the checkout root:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_energy_basic_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_energybasic_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Change the library names and link flags for other operating systems. MATLAB uses the checkout paths directly. The archive builder is for Octave only.

### Differences between MATLAB and Octave

- Octave: you can build a package archive with `build_pkg` and load it with `pkg load`. MATLAB has no archive. It uses `addpath`.
- Octave: the build tool is `mkoctfile --mex`. MATLAB: the build tool is `mex`.
- The gate runs the Octave build and the Octave tests. It does not run MATLAB.
- The functions, the results and the error identifiers are the same in both.

## Quick start

This program gets four results and a fit. The last call fails on purpose and shows the error struct. The file is `matlab/examples/example.m`. Set the paths above first. The tests check the program text and its output.

```matlab
@EXSRC@```

<!-- expected output of matlab/examples/example.m -->
```text
@EXOUT@```

The next program uses one output. A failed call then throws an error. The program catches it and prints its identifier:

```matlab
@CATCHSRC@```

```text
@CATCHOUT@```

## Functions

All calls use full real numeric inputs. The library does no unit conversion. Use consistent units. Use absolute temperatures (for example kelvin) for the stack equations. The [C API page](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) gives the limits of the core inputs.

- A scalar function takes arrays of any size. It broadcasts singleton dimensions, also empty ones. Its result has the broadcast shape.
- A slice function takes a list of values as a row or a column vector, with scalar parameters. It does not broadcast. Fixed-size and list results are columns.
- In the table, each calculation has a single-precision twin. MATLAB picks it for you (see Number types).

@SEL@

The table is the index of all calls. Each name in the first column links to its section.

| Section | C export (double) | MATLAB call (arguments in order) | Result |
|---|---|---|---|
