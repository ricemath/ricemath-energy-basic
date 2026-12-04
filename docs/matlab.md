# MATLAB and Octave

## Status

The `ricemath.energybasic` functions are not published. This checkout builds a
platform-specific Octave package; there is no File Exchange upload. The functions
call the stateless C library through one MEX gateway. No MATLAB licence is needed
for the Octave build or gate. MATLAB compilation and `checkcode` are owner steps
(owner decision D54), and are not run by the gate.

## Build with Octave

Run these commands from the checkout root with Rust, Python 3, Octave 8 or later
and the Octave development tools (`mkoctfile`) installed. These are the gate's
static-library and gateway commands, with builds limited to two jobs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_energybasic_mex.mex
```

In Octave, make the checkout functions available with:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.energybasic.version()
```

To build and install an archive, still from the checkout root:

```octave
addpath(fullfile(pwd, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_energybasic_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-energybasic');
```

`build_pkg` creates `ricemath-energybasic-0.1.0.tar.gz` and temporary staging under
`out_dir`, removes staging on exit, and rejects output directories inside the
checkout (including paths through symlinks). It copies `matlab/src`, the generated
`+ricemath` tree, the supplied MEX, `DESCRIPTION`, both licence files, an MIT
`COPYING` file, and an `INDEX` made from the generator's `--list`. Python is needed
only while building this archive. Installation needs no compiler. The MEX is
specific to the host OS, architecture and Octave ABI; rebuild it for another host.
Use an output directory outside this checkout. `pkg install -local` normally
updates your user package list; the package test redirects both list and prefixes
to temporary storage in a separate Octave process and removes them afterwards.

## Build with MATLAB

Build the C static library as above. On Linux, from the checkout root in MATLAB,
compile the gateway with a configured C compiler:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_energy_basic_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_energybasic_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust native library names and system link flags for other operating systems.
This MATLAB command has not been run by the gate. The Octave archive builder is
an Octave utility; MATLAB users use the checkout paths directly. The owner runs
MATLAB `checkcode` with a licensed installation (D54).

## API

All calls below use full real numeric inputs. If any input is `single`, every
numeric input is converted to single and the `_f32` C export is used; otherwise
inputs and results use `double`. There are no separate MATLAB `_f32` names.
Scalar functions broadcast singleton dimensions, including empty dimensions.
Slice functions take row or column vectors and scalar parameters without
broadcasting; fixed-size and buffer results are columns. No unit conversions are
performed: use consistent units, and absolute temperatures for stack equations.
The [C API](c-api.md) and generated function help give core input constraints.

In the table each listed calculation export also has an `_f32` twin; C-only
output pointers, detail pointers and slice lengths are supplied by the gateway.
“Scalar” results have the broadcast shape. Names in brackets describe numeric
column positions, not MATLAB struct fields.

| C export (double) | MATLAB call (arguments in order) | Result |
|---|---|---|
| `rm_energybasic_degree_day_regression` | `ricemath.energybasic.degree_day_regression(t_mean, energy, base, kind)` | [intercept; slope; r_squared] |
| `rm_energybasic_variable_base_fit` | `ricemath.energybasic.variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)` | [base; intercept; slope; r_squared] |
| `rm_energybasic_ach_from_decay_series` | `ricemath.energybasic.ach_from_decay_series(times, conc, c_out)` | Scalar |
| `rm_energybasic_degree_days_hitchin_months` | `ricemath.energybasic.degree_days_hitchin_months(months, base, k, kind)` | Scalar |
| `rm_energybasic_two_node_steady` | `ricemath.energybasic.two_node_steady(net, t_out, q_air, q_mass)` | [air; mass] |
| `rm_energybasic_two_node_time_constants` | `ricemath.energybasic.two_node_time_constants(net)` | [long; short] |
| `rm_energybasic_two_node_step` | `ricemath.energybasic.two_node_step(net, dt, state, t_out, q_air, q_mass)` | [air; mass] |
| `rm_energybasic_power_law_fit` | `ricemath.energybasic.power_law_fit(dp, q)` | [c; n; r_squared] (log-space fit) |
| `rm_energybasic_hdd_hourly` | `ricemath.energybasic.hdd_hourly(temps, base)` | Scalar |
| `rm_energybasic_cdd_hourly` | `ricemath.energybasic.cdd_hourly(temps, base)` | Scalar |
| `rm_energybasic_degree_day_sum` | `ricemath.energybasic.degree_day_sum(days, base, kind, method)` | Scalar |
| `rm_energybasic_hdd_mean` | `ricemath.energybasic.hdd_mean(t_min, t_max, base)` | Scalar |
| `rm_energybasic_cdd_mean` | `ricemath.energybasic.cdd_mean(t_min, t_max, base)` | Scalar |
| `rm_energybasic_hdd_met_office` | `ricemath.energybasic.hdd_met_office(t_min, t_max, base)` | Scalar |
| `rm_energybasic_cdd_met_office` | `ricemath.energybasic.cdd_met_office(t_min, t_max, base)` | Scalar |
| `rm_energybasic_hdd_single_sine` | `ricemath.energybasic.hdd_single_sine(t_min, t_max, base)` | Scalar |
| `rm_energybasic_cdd_single_sine` | `ricemath.energybasic.cdd_single_sine(t_min, t_max, base)` | Scalar |
| `rm_energybasic_hdd_double_sine` | `ricemath.energybasic.hdd_double_sine(t_min, t_max, t_min_next, base)` | Scalar |
| `rm_energybasic_cdd_double_sine` | `ricemath.energybasic.cdd_double_sine(t_min, t_max, t_min_next, base)` | Scalar |
| `rm_energybasic_cdd_single_sine_horizontal` | `ricemath.energybasic.cdd_single_sine_horizontal(t_min, t_max, base, upper)` | Scalar |
| `rm_energybasic_cdd_single_sine_vertical` | `ricemath.energybasic.cdd_single_sine_vertical(t_min, t_max, base, upper)` | Scalar |
| `rm_energybasic_cdd_double_sine_horizontal` | `ricemath.energybasic.cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)` | Scalar |
| `rm_energybasic_cdd_double_sine_vertical` | `ricemath.energybasic.cdd_double_sine_vertical(t_min, t_max, t_min_next, base, upper)` | Scalar |
| `rm_energybasic_hdd_monthly_erbs` | `ricemath.energybasic.hdd_monthly_erbs(t_mean, sigma, base, days)` | Scalar |
| `rm_energybasic_cdd_monthly_erbs` | `ricemath.energybasic.cdd_monthly_erbs(t_mean, sigma, base, days)` | Scalar |
| `rm_energybasic_balance_point` | `ricemath.energybasic.balance_point(t_set, gains, ua)` | Scalar |
| `rm_energybasic_degree_day_energy` | `ricemath.energybasic.degree_day_energy(ua, degree_days, efficiency)` | Scalar |
| `rm_energybasic_ua_from_energy` | `ricemath.energybasic.ua_from_energy(energy, degree_days, efficiency)` | Scalar |
| `rm_energybasic_rc1_time_constant` | `ricemath.energybasic.rc1_time_constant(r, c)` | Scalar |
| `rm_energybasic_rc1_steady` | `ricemath.energybasic.rc1_steady(r, t_out, q)` | Scalar |
| `rm_energybasic_rc1_step` | `ricemath.energybasic.rc1_step(r, c, dt, t0, t_out, q)` | Scalar |
| `rm_energybasic_rc1_heat_for_setpoint` | `ricemath.energybasic.rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)` | Scalar |
| `rm_energybasic_sherman_grimsrud_flow` | `ricemath.energybasic.sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)` | Scalar |
| `rm_energybasic_enhanced_flow` | `ricemath.energybasic.enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)` | Scalar |
| `rm_energybasic_air_changes_per_hour` | `ricemath.energybasic.air_changes_per_hour(flow, volume)` | Scalar |
| `rm_energybasic_stack_pressure` | `ricemath.energybasic.stack_pressure(rho_out, g, height, t_in, t_out)` | Scalar |
| `rm_energybasic_wind_pressure` | `ricemath.energybasic.wind_pressure(rho, cp, speed)` | Scalar |
| `rm_energybasic_power_law_flow` | `ricemath.energybasic.power_law_flow(c, n, dp)` | Scalar |
| `rm_energybasic_leakage_area` | `ricemath.energybasic.leakage_area(c, n, dp_ref, rho, cd)` | Scalar |
| `rm_energybasic_superpose_flows` | `ricemath.energybasic.superpose_flows(q_stack, q_wind, n, b)` | Scalar |
| `rm_energybasic_hdd_single_triangle` | `ricemath.energybasic.hdd_single_triangle(t_min, t_max, base)` | Scalar |
| `rm_energybasic_hdd_double_triangle` | `ricemath.energybasic.hdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| `rm_energybasic_cdd_single_triangle` | `ricemath.energybasic.cdd_single_triangle(t_min, t_max, base)` | Scalar |
| `rm_energybasic_cdd_double_triangle` | `ricemath.energybasic.cdd_double_triangle(t_min, t_max, t_min_next, base)` | Scalar |
| `rm_energybasic_ach_from_decay` | `ricemath.energybasic.ach_from_decay(c0, c1, c_out, dt)` | Scalar |
| `rm_energybasic_ach_from_constant_injection` | `ricemath.energybasic.ach_from_constant_injection(rate, conc, c_out, volume)` | Scalar |
| `rm_energybasic_hdd_monthly_hitchin` | `ricemath.energybasic.hdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| `rm_energybasic_cdd_monthly_hitchin` | `ricemath.energybasic.cdd_monthly_hitchin(t_mean, base, k, days)` | Scalar |
| `rm_energybasic_wind_speed_power_law` | `ricemath.energybasic.wind_speed_power_law(speed_ref, z_ref, z, alpha)` | Scalar |
| `rm_energybasic_wind_speed_log_law` | `ricemath.energybasic.wind_speed_log_law(speed_ref, z_ref, z, z0)` | Scalar |
| `rm_energybasic_wind_speed_site` | `ricemath.energybasic.wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)` | Scalar |
| `rm_energybasic_wind_pressure_at_height` | `ricemath.energybasic.wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)` | Scalar |
| `rm_energybasic_neutral_level` | `ricemath.energybasic.neutral_level(leaks, rho_out, g, t_in, t_out)` | Scalar |
| `rm_energybasic_degree_days_from_bins` | `ricemath.energybasic.degree_days_from_bins(bin_temps, hours, base, kind)` | Scalar |
| `rm_energybasic_bin_energy` | `ricemath.energybasic.bin_energy(bin_temps, hours, ua, balance, efficiency)` | Scalar |
| `rm_energybasic_rc1_simulate` | `ricemath.energybasic.rc1_simulate(r, c, dt, t0, t_out, q)` | temperature per step |
| `rm_energybasic_rc1_heat_for_setpoints` | `ricemath.energybasic.rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set)` | heat per step |
| `rm_energybasic_temperature_bins` | `ricemath.energybasic.temperature_bins(temps, lowest, width, out)` | updated hours per bin (column copy) |
| `rm_energybasic_stack_flows` | `ricemath.energybasic.stack_flows(leaks, rho_out, g, t_in, t_out)` | [flow per opening; total inflow] |
| `rm_energybasic_two_node_simulate` | `ricemath.energybasic.two_node_simulate(net, dt, state, t_out, q_air, q_mass)` | adjacent [air; mass] per step |
| `rm_energybasic_version` | `ricemath.energybasic.version()` | Scalar |
| `rm_energybasic_version` | `ricemath.energybasic.version()` | Version text |

`kind` is 0 for heating, 1 for cooling. `method` is 0 for mean, 1 for Met Office,
2 for single sine. Selectors and `steps` are integer-valued numeric scalars.
`net` is `[c_air c_mass g_air_out g_air_mass g_mass_out]`; `state` is `[air mass]`.
`days` and `months` are flat adjacent `[minimum maximum]` and `[mean days]`
pairs; `leaks` is flat adjacent `[height coefficient exponent]` triples.
Simulation slices have matching lengths. `temperature_bins` receives initial
hours and returns updated hours without mutating the input.

One output, `value = ricemath.energybasic.hdd_mean(0, 10, 18)`, throws on failure
with identifier `ricemath:energybasic:<kind>`. Kinds are `invalid_input`,
`no_value`, `null_pointer`, `panic` and `unknown_error`.
Two outputs, `[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18)`, return an
empty value and an error struct for native failures. On success `err` is empty.
The struct has `status` (complete C code), `kind_name`, `field` (original core
input name), `reason` and `message`; `position` is present only when the C code
has a zero-based argument position. Shape failures may also have `expected`
and `found`, plus `index`, `expected_value` or `found_value` when set. Invalid numeric types and incompatible broadcast shapes are checked
by the MATLAB wrapper and throw `ricemath:energybasic:invalid_input` even with
two outputs. A failed broadcast returns no partial results.
The C metadata functions `rm_energybasic_error_kind` and
`rm_energybasic_error_kind_name` are used inside the gateway, not separate MATLAB
calls. See [C status codes](c-api.md#status-codes-and-storage-rules).

## Bits

The gateway uses the core's single and double operations without recomputing the
mathematics. The Octave replay compares every native fixture result's bits,
status code and core error field with the public wrappers, using the native Rust
`fixture_results` example. This tests binding agreement; the independent core
validation routes test mathematical accuracy. It is not a cross-host MATLAB
validation claim. Build the reference and run all tests as the gate does:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

## Lint and tests

`tools/gate.sh` checks the generated bindings with
`python3 -I tools/matlab/gen_mex.py --check`, runs miss_hit `mh_style`, `mh_lint`
and `mh_metric --ci` on `matlab/`, and lints the C gateway with the available
compiler and C analysis tools. Never edit `matlab/generated/` by hand.
Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. No exception is needed for these files.

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its Octave `%!test`
blocks. `test_docs.m` compares the example source and captured output with this
page, names a mismatching output line, and checks every generator-listed call.
`test_pkg.m` builds and installs into temporary directories, loads the installed
package with checkout bindings removed from the path, checks both precisions,
uninstalls it, and uses `onCleanup` to remove the temporary directories.
The tests finish in under one minute. Run the full project gate before handing
in a change; its final line must be `GATE GREEN`.

## Example

Run `matlab/examples/example.m` after setting the checkout paths above. Results
use `%.12g`; the error call uses the two-output form. The source and output below
are checked by `test_docs.m`.

```matlab
% EXAMPLE Compute degree days, energy, air changes and a thermal step.
% Copyright (c) 2026 Kevin J. Rice
hdd = ricemath.energybasic.hdd_met_office(5, 20, 15.5);
fprintf('hdd_met_office %.12g\n', hdd);
energy = ricemath.energybasic.degree_day_energy(100, hdd, 0.9);
fprintf('degree_day_energy %.12g\n', energy);
ach = ricemath.energybasic.air_changes_per_hour(0.05, 300);
fprintf('air_changes_per_hour %.12g\n', ach);
temperature = ricemath.energybasic.rc1_step(0.1, 1000, 60, 20, 0, 200);
fprintf('rc1_step %.12g\n', temperature);
fit = ricemath.energybasic.power_law_fit([4, 16, 64], [4, 8, 16]);
fprintf('power_law_fit %.12g %.12g %.12g\n', fit);
[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18);
fprintf('error status=%.12g kind=%s field=%s reason=%s empty=%.12g\n', ...
        err.status, err.kind_name, err.field, err.reason, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
hdd_met_office 4.125
degree_day_energy 11000
air_changes_per_hour 0.6
rc1_step 20
power_law_fit 2 0.5 1
error status=513 kind=invalid_input field=t_max reason=must be at least t_min empty=1
```
