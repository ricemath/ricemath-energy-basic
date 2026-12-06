# Perl

## Status

`Math::RiceMath::EnergyBasic` version 0.1.0 is in `perl/` and is not on CPAN.
It exposes 60 calculations in f64 and f32, with fixture replay through the public
Perl API. The example below and the distribution tarball are checked by tests.

## Why this route

FFI::Platypus calls the stateless C library; the binding contains no numerical
formulas. FFI::Platypus 2.00 or later is the only runtime dependency outside the
Perl core. The C library performs calculations and domain validation, preserving
the Rust result bits. Building the C library needs Rust; using an already built
shared library needs Perl and FFI::Platypus, without a Perl XS build for this dist.
See [the C API](c-api.md) for the native interface and input domains.

## Setup

Use Perl 5.20 or later. From the repository root, with FFI::Platypus installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-energy-basic-capi
PERL5LIB=perl/lib perl perl/examples/example.pl
```

The checkout fallback is `target/release/libricemath_energy_basic_capi.so`
(or `.dylib` on macOS). `RICEMATH_ENERGY_BASIC_LIB` overrides it with a path to
the shared library. An explicitly set path takes precedence, even if missing.
Use an absolute override when installing the Perl dist outside the checkout;
the dist does not bundle the native library. The current loader uses Unix shared
library names. Library lookup occurs lazily on the first calculation.

For a local installation, run `perl Makefile.PL`, `make`, `make test`, and
`make install` from `perl/`, with the absolute library override set. The tests
also expect the enclosing repository (docs, Cargo version and fixture data),
so run them from the checkout; the tarball check verifies packaging rather than
standalone numerical tests. Tests require Test2::V0. No CPAN upload is performed.

## API

Import selected functions with `use Math::RiceMath::EnergyBasic qw(balance_point);`.
Nothing is exported by default. Each row names the f64 function and its f32 twin;
arguments have the same order in both. Perl numbers carry the results; `_f32`
rounds numeric inputs to single precision and returns the native f32 value.
All results below are scalars unless a reference is specified.

| f64 function | f32 function | Arguments | Result |
|---|---|---|---|
| `balance_point` | `balance_point_f32` | `t_set, gains, ua` | Balance temperature: setpoint minus gains / ua |
| `degree_day_energy` | `degree_day_energy_f32` | `ua, degree_days, efficiency` | Input energy: 24 ua degree_days / efficiency |
| `ua_from_energy` | `ua_from_energy_f32` | `energy, degree_days, efficiency` | Heat loss coefficient, inverse of energy |
| `hdd_single_triangle` | `hdd_single_triangle_f32` | `t_min, t_max, base` | Single-triangle heating degree days |
| `hdd_double_triangle` | `hdd_double_triangle_f32` | `t_min, t_max, t_min_next, base` | Double-triangle heating degree days |
| `hdd_mean` | `hdd_mean_f32` | `t_min, t_max, base` | Heating degree days, mean method |
| `hdd_met_office` | `hdd_met_office_f32` | `t_min, t_max, base` | Heating degree days, four-case method |
| `cdd_single_triangle` | `cdd_single_triangle_f32` | `t_min, t_max, base` | Single-triangle cooling degree days |
| `cdd_double_triangle` | `cdd_double_triangle_f32` | `t_min, t_max, t_min_next, base` | Double-triangle cooling degree days |
| `cdd_mean` | `cdd_mean_f32` | `t_min, t_max, base` | Cooling degree days, mean method |
| `cdd_met_office` | `cdd_met_office_f32` | `t_min, t_max, base` | Cooling degree days, four-case method |
| `power_law_fit` | `power_law_fit_f32` | `dp, q` | Hash reference: `c`, `n`, `r_squared` (log space) |
| `degree_day_regression` | `degree_day_regression_f32` | `t_mean, energy, base, kind` | Hash reference: `intercept`, `slope`, `r_squared` |
| `variable_base_fit` | `variable_base_fit_f32` | `t_mean, energy, kind, base_lo, base_hi, steps` | Hash reference: `base`, `intercept`, `slope`, `r_squared` |
| `sherman_grimsrud_flow` | `sherman_grimsrud_flow_f32` | `ela, dt, wind, c_stack, c_wind` | Basic infiltration flow |
| `enhanced_flow` | `enhanced_flow_f32` | `c, n, dt, wind, c_stack, c_wind, shelter` | Enhanced infiltration flow |
| `air_changes_per_hour` | `air_changes_per_hour_f32` | `flow, volume` | 3600 flow / volume |
| `ach_from_decay` | `ach_from_decay_f32` | `c0, c1, c_out, dt` | Decay rate per unit of dt |
| `ach_from_decay_series` | `ach_from_decay_series_f32` | `times, conc, c_out` | Decay rate per unit of times |
| `ach_from_constant_injection` | `ach_from_constant_injection_f32` | `rate, conc, c_out, volume` | Constant-injection air change rate |
| `hdd_monthly_erbs` | `hdd_monthly_erbs_f32` | `t_mean, sigma, base, days` | Monthly heating degree days, Erbs |
| `hdd_monthly_hitchin` | `hdd_monthly_hitchin_f32` | `t_mean, base, k, days` | Hitchin heating degree days |
| `cdd_monthly_erbs` | `cdd_monthly_erbs_f32` | `t_mean, sigma, base, days` | Monthly cooling degree days, Erbs |
| `cdd_monthly_hitchin` | `cdd_monthly_hitchin_f32` | `t_mean, base, k, days` | Hitchin cooling degree days |
| `degree_days_hitchin_months` | `degree_days_hitchin_months_f32` | `months, base, k, kind` | Sum over n adjacent [mean temperature, days] pairs |
| `stack_pressure` | `stack_pressure_f32` | `rho_out, g, height, t_in, t_out` | Signed stack pressure difference |
| `wind_pressure` | `wind_pressure_f32` | `rho, cp, speed` | Signed wind pressure difference |
| `wind_speed_power_law` | `wind_speed_power_law_f32` | `speed_ref, z_ref, z, alpha` | Power-law wind profile |
| `wind_speed_log_law` | `wind_speed_log_law_f32` | `speed_ref, z_ref, z, z0` | Logarithmic wind profile |
| `wind_speed_site` | `wind_speed_site_f32` | `speed_met, z_met, alpha_met, delta_met, z, alpha, delta` | Site wind profile |
| `wind_pressure_at_height` | `wind_pressure_at_height_f32` | `rho, cp, speed_ref, z_ref, z, alpha` | Wind pressure at height |
| `power_law_flow` | `power_law_flow_f32` | `c, n, dp` | Signed flow: sign(dp) c abs(dp)^n |
| `leakage_area` | `leakage_area_f32` | `c, n, dp_ref, rho, cd` | Leakage area at reference pressure |
| `superpose_flows` | `superpose_flows_f32` | `q_stack, q_wind, n, b` | Combined stack and wind flow |
| `neutral_level` | `neutral_level_f32` | `leaks, rho_out, g, t_in, t_out` | Neutral level from leakage triples [z, c, n] |
| `stack_flows` | `stack_flows_f32` | `leaks, rho_out, g, t_in, t_out, out` | Scalar total inflow; fills caller `out` with signed opening flows |
| `rc1_time_constant` | `rc1_time_constant_f32` | `r, c` | Time constant r c |
| `rc1_steady` | `rc1_steady_f32` | `r, t_out, q` | Steady temperature |
| `rc1_step` | `rc1_step_f32` | `r, c, dt, t0, t_out, q` | Temperature after exact constant-input step |
| `rc1_heat_for_setpoint` | `rc1_heat_for_setpoint_f32` | `r, c, dt, t0, t_out, t_set` | Constant heat input to reach setpoint |
| `rc1_simulate` | `rc1_simulate_f32` | `r, c, dt, t0, t_out, q, out` | Caller `out` array reference: temperatures after each step |
| `rc1_heat_for_setpoints` | `rc1_heat_for_setpoints_f32` | `r, c, dt, t0, t_out, t_set, out` | Caller `out` array reference: heat inputs for each setpoint |
| `two_node_steady` | `two_node_steady_f32` | `net, t_out, q_air, q_mass` | Array reference: [air, mass] steady temperatures |
| `two_node_time_constants` | `two_node_time_constants_f32` | `net` | Array reference: [long, short] time constants |
| `two_node_step` | `two_node_step_f32` | `net, dt, state, t_out, q_air, q_mass` | Array reference: [air, mass] temperatures after step |
| `two_node_simulate` | `two_node_simulate_f32` | `net, dt, state, t_out, q_air, q_mass, out` | Caller `out` array reference of [air, mass] temperature pairs |
| `hdd_single_sine` | `hdd_single_sine_f32` | `t_min, t_max, base` | Heating degree days, daily sine |
| `cdd_single_sine` | `cdd_single_sine_f32` | `t_min, t_max, base` | Cooling degree days, daily sine |
| `hdd_double_sine` | `hdd_double_sine_f32` | `t_min, t_max, t_min_next, base` | Mean of two heating single sines |
| `cdd_double_sine` | `cdd_double_sine_f32` | `t_min, t_max, t_min_next, base` | Mean of two cooling single sines |
| `cdd_single_sine_horizontal` | `cdd_single_sine_horizontal_f32` | `t_min, t_max, base, upper` | Cooling degree days, temperature capped at `upper` |
| `cdd_single_sine_vertical` | `cdd_single_sine_vertical_f32` | `t_min, t_max, base, upper` | Cooling degree days, no contribution above `upper` |
| `cdd_double_sine_horizontal` | `cdd_double_sine_horizontal_f32` | `t_min, t_max, t_min_next, base, upper` | Mean of two horizontal cutoffs |
| `cdd_double_sine_vertical` | `cdd_double_sine_vertical_f32` | `t_min, t_max, t_min_next, base, upper` | Mean of two vertical cutoffs |
| `hdd_hourly` | `hdd_hourly_f32` | `temps, base` | Sum of hourly heating deficits divided by 24 |
| `cdd_hourly` | `cdd_hourly_f32` | `temps, base` | Sum of hourly cooling excesses divided by 24 |
| `degree_day_sum` | `degree_day_sum_f32` | `days, base, kind, method` | Sum of selected daily degree days |
| `temperature_bins` | `temperature_bins_f32` | `temps, lowest, width, hours` | Caller `hours` array reference, updated bin counts |
| `degree_days_from_bins` | `degree_days_from_bins_f32` | `bin_temps, hours, base, kind` | Degree days from temperature bins |
| `bin_energy` | `bin_energy_f32` | `bin_temps, hours, ua, balance, efficiency` | Heating energy from bins |

Slices are array references, without explicit lengths. `days` is an array of
`[minimum, maximum]` pairs for `degree_day_sum`; the monthly `days` argument is a
scalar duration. `months` is an array of `[mean, days]` pairs. `leaks` contains
`[height, coefficient, exponent]` triples. `state` is `[air, mass]`. `net` is a
hash reference with `c_air`, `c_mass`, `g_air_out`, `g_air_mass`, `g_mass_out`.
Simulation inputs `t_out`, `q`, `q_air`, `q_mass` and `t_set` are arrays, one entry
per step. Other calls take scalar values for those same names.

Size mutable output arrays before calling: one entry per step for scalar
simulations, one `[air, mass]` pair per step for `two_node_simulate`, and one
entry per leak for `stack_flows`. `temperature_bins` takes an initialized,
nonnegative `hours` array, one entry per bin. Mutable arrays are copied back only
on success; inputs are preserved. `kind` is `0` (heating) or `1` (cooling).
`method` is `0` (mean), `1` (Met Office), or `2` (single sine).

Use one consistent set of units. The binding does no conversion: degree days
follow the temperature scale, RC models need consistent energy and time units,
and infiltration coefficients determine compatible flow units. Stack temperatures
must be absolute. Handbook coefficients and shelter factors are caller inputs.

## Errors

Native failures throw an object derived from
`Math::RiceMath::EnergyBasic::Error`. Subclasses are `InvalidInput`, `NoValue`,
`NullPointer`, `Panic`, and `UnknownError` in that namespace. Catch with `eval`,
save `$@` immediately, and check `ref` and `->isa` before using accessors, as the
example does. Objects stringify to a message.

`status` holds the full C code; `kind` and `kind_name` identify the error kind.
`field` names the original core input and `reason` explains the failure.
`position` is the zero-based C argument position, including expanded slice
pointers and lengths, or `undef` when no position applies.
`expected`, `found`, `index`, `expected_value`, and `found_value` return only
numeric fields marked present by C; absent fields are `undef`. Each call owns
its detail storage. `LibraryNotFound` reports the override and repository
fallback locations and has no native detail fields. Wrong argument counts,
reference types, or array shapes can fail before FFI with an ordinary Perl
exception; handle these separately from native error subclasses.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. The Perl steps are:

- `perl -Iperl/lib -c` on each `.pm`, `.t`, `.pl` and `Makefile.PL`;
  `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` (severity 3), including checks that
  each exception uses `## no critic (Policy::Name) -- reason`.
- `perltidy --profile=perl/.perltidyrc -st` compared with every Perl file.
- A release C library build and generation of native fixture results, then
  `prove -I perl/lib -r perl/t` with `RICEMATH_ENERGY_BASIC_LIB` and
  `RICEMATH_ENERGY_BASIC_RESULTS` set to their absolute paths under `target/`.

`20-docs.t` compares the script, output (with line diagnostics), and every export
with this document. `21-dist.t` copies the manifest files to a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`,
and checks the tarball contents. It skips with a reason if `make` is unavailable.
It does not run distribution targets in the checkout or leave generated files
there. The full gate must end with `GATE GREEN`.

## Example

[perl/examples/example.pl](../perl/examples/example.pl) calls daily degree days,
a balance point, infiltration, a one-node RC model, and a blower-door fit.
It catches one native input error. Values use fixed three-decimal formatting.
Run the script with the setup command above. The following block is the script:

```perl
package main;
use strict;
use warnings;
use Carp                        qw(croak);
use Math::RiceMath::EnergyBasic qw(
    hdd_met_office balance_point air_changes_per_hour rc1_step power_law_fit
);

printf "hdd_met_office %.3f\n",       hdd_met_office( 5, 20, 15.5 );
printf "balance_point %.3f\n",        balance_point( 20, 200, 100 );
printf "air_changes_per_hour %.3f\n", air_changes_per_hour( 0.05, 300 );
printf "rc1_step %.3f\n",             rc1_step( 0.01, 1_000_000, 3600, 20, 5, 1500 );
my $fit = power_law_fit( [ 1, 4, 9 ], [ 2, 4, 6 ] );
printf "power_law_fit c=%.3f n=%.3f r_squared=%.3f\n", @{$fit}{qw(c n r_squared)};

my $ok = eval { hdd_met_office( 20, 5, 15.5 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::EnergyBasic::Error::InvalidInput');
    printf "error kind=%s field=%s position=%d\n",
        $error->kind_name, $error->field, $error->position;
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
hdd_met_office 4.125
balance_point 18.000
air_changes_per_hour 0.600
rc1_step 20.000
power_law_fit c=2.000 n=0.500 r_squared=1.000
error kind=invalid_input field=t_max position=1
```
