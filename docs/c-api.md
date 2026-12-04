# C library

`capi/` is a thin, stateless layer over the Rust crate: it has no formula of its own.
Each successful result has the bits of the corresponding Rust result in the same real type.
The library is not published. Its header, `capi/include/ricemath_energybasic.h`, is generated
by `python3 -I tools/gen_capi.py`; do not edit the header by hand.

## Build and link

From the repository root, build the static and shared libraries with default `std` support:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

For a Linux program `prog.c` that includes `ricemath_energybasic.h`, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_energy_basic_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the `thumbv7em-none-eabihf` Rust target installed, the gate builds
only a static library without `std`:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-energy-basic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_energy_basic_capi.a`.
Link it with the firmware's target linker and startup code. On bare-metal targets this library
supplies the Rust panic handler, which spins forever. Link only one Rust static library into
the firmware so that the panic handler and Rust runtime support have one definition.

## Calls and data

Use `rm_energybasic_<function>` for f64 (`double`) and append `_f32` for f32 (`float`).
Arguments follow the Rust function order, with slices expanded to a pointer and a `size_t`
length, followed by `out`, then `detail`. Every calculation returns an `int32_t` status.
Degree-day regression and variable-base fit use separate output pointers in the order shown below.
The three metadata functions described below have no `out` or `detail` argument.

`rm_energybasic_two_node` is an input struct passed by pointer, with five `double` fields
in order: `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out` (capacities, then conductances).
`rm_energybasic_two_node_f32` uses the same order with `float` fields.
`rm_energybasic_fit_result` is an output struct passed by pointer, with three `double` fields
in order: `c`, `n`, `r_squared`; `rm_energybasic_fit_result_f32` uses `float` fields.

The caller must keep one consistent set of units; no unit is checked or converted.
Degree days use one temperature scale throughout. RC models need consistent energy,
temperature and time units. Infiltration coefficients must match the caller's units;
flow is volume per second and air changes are per hour. Stack temperatures are absolute.

The table lists the 60 calculation functions, without the prefix or `_f32` suffix.
