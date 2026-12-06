SVERIF definitions of done, written from the inputs only, 2026-12-06, base f9a7ca7

Input limits. Read: PLAN.md (scope, design points C1-C10, routes O/S/X/P), every `spec/*.yaml` header
(name, module, status, functions, range_note), PROVENANCE.md, the `pub use` lines of src/lib.rs, the
`#define` lines of capi/include/ricemath_energybasic.h. NOT read: function bodies, tests/, oracle code,
binding tests. SKIPPED: upstream sources (mpmath, numpy, scipy are named in PROVENANCE.md; no copy was
opened, and no download was tried). Route X is only for values by SVERIF-2. No fixture value is typed here.
Note: the specs list 20 files and 60+ functions; PLAN.md scope lists 32 functions in 10 modules, and the
"later, not in 0.1" list names items (cutoff sines, triangles, bins, PRISM, wind profile, tracer gas,
neutral level, Hitchin) that specs now mark `implemented`. SVERIF-2 reports this as a doc finding (D1.3).
Checks: "grep" = line-filtered signature read; "oracle" = fresh point from tools/oracle at its precision (route O),
route X where PLAN.md says it exists; "read" = read the named text.

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of the 32 PLAN.md scope functions exists in src/ with the spec signature for f32 and f64 | PLAN.md l.17-33 | grep `pub fn` per module; compare with spec `signatures` |
| D1.2 | Every function in each spec `functions` field (20 files) exists and is public in its module | spec/*.yaml functions | grep `pub fn` in module named by spec `module` |
| D1.3 | Each spec function not in the PLAN.md 32-list is either re-exported or listed in PLAN.md "later"; list those in neither | PLAN.md l.17, "Later" list | read; set difference of spec functions and PLAN names |
| D1.4 | Types `Error`, `Float`, `DegreeDayKind`, `DailyMethod`, `TwoNode<T>`, `PowerLawFit<T>` are public with the C5 fields and variants | PLAN.md C1,C3,C5; lib.rs l.50-52 | grep `pub use`, `pub struct`, `pub enum` |
| D1.5 | `Float` is sealed and implemented for f32 and f64 only | PLAN.md C1 | read the trait; try an external impl in a doc-fail snippet |
| D1.6 | `Float` has the constants ZERO, ONE, TWO, HALF, NAN, EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS, PI | PLAN.md C1 | grep `const` in src/float.rs |
| D1.7 | No `todo!`, `unimplemented!`, stub error text or `status: planned` remains | task D1 | `grep -rn 'todo!\|unimplemented!' src`; `grep -L 'status: implemented' spec/*.yaml` |
| D1.8 | Every function in lib.rs `pub use` is the spec name, and every Rust function used in a binding exists in the root or a public module | PLAN.md C6 | grep; compare |
| D1.9 | Error has `InvalidInput { name, reason }` and `NoValue { reason }`, is `#[non_exhaustive]`, has `Display` and `core::error::Error` | PLAN.md C3 | grep enum; compile a `dyn Error` use |
| D1.10 | Crate is `no_std` with default feature `std`, no allocation, no unsafe, only dependency `libm`, `publish = false`, licence `MIT OR Apache-2.0` | PLAN.md l.35-38 | read Cargo.toml; `grep -rn unsafe src` |
| D2.1 | `hdd_mean`, `cdd_mean`: max(base - mean, 0) / max(mean - base, 0) with mean = 0.5 t_min + 0.5 t_max | spec/daily.yaml, PLAN.md C7 | oracle point, 10 new points per function, f64 and f32 |
| D2.2 | `hdd_met_office`, `cdd_met_office` agree with the four cases of the spec formula; cases join without jump | spec/daily.yaml formula; PLAN.md adj. 3 | oracle at new points in each case, both sides of each switch |
| D2.3 | `hdd_single_sine`, `cdd_single_sine` equal the integral of the daily sine above/below base (route S quad) | spec/sine.yaml | oracle (O and S) and route X scipy quad at new points |
| D2.4 | `hdd_double_sine`, `cdd_double_sine` equal the mean-of-two-halves form of the spec with t_min_next | spec/sine.yaml | oracle at new points; X quad |
| D2.5 | The four cutoff sine functions agree with the spec formula | spec/sine_cutoff.yaml | oracle at new points |
| D2.6 | The four triangle functions agree with the spec formula | spec/triangle.yaml | oracle at new points |
| D2.7 | `hdd_hourly`, `cdd_hourly` equal the sum over hours of the spec rule; `degree_day_sum` equals the sum of the daily method chosen | spec/series.yaml | oracle on 3 new random slices per function |
| D2.8 | `temperature_bins`, `degree_days_from_bins`, `bin_energy` agree with the spec formula | spec/bins.yaml | oracle on new slices |
| D2.9 | `hdd_monthly_erbs`, `cdd_monthly_erbs` agree with the Erbs form (a = 1.698) | spec/monthly.yaml; PLAN.md adj. 3 | oracle; route S cosh form; route X coarse |
| D2.10 | `hdd_monthly_hitchin`, `cdd_monthly_hitchin`, `degree_days_hitchin_months` agree with the spec formula | spec/hitchin.yaml | oracle at new points |
| D2.11 | `balance_point`, `degree_day_energy`, `ua_from_energy` agree with the spec formulas | spec/balance.yaml | oracle at new points; X coarse |
| D2.12 | `sherman_grimsrud_flow`, `enhanced_flow`, `air_changes_per_hour` agree with the spec formula | spec/infiltration.yaml | oracle at new points |
| D2.13 | `ach_from_decay`, `ach_from_decay_series`, `ach_from_constant_injection` agree with the spec formula | spec/tracer_gas.yaml | oracle at new points; fit part with numpy polyfit |
| D2.14 | `stack_pressure`, `wind_pressure`, `power_law_flow`, `leakage_area`, `superpose_flows` agree with the spec formula, superposition `(Qs^(1/n)+Qw^(1/n)+B(QsQw)^(1/(2n)))^n` | spec/power_law.yaml; PLAN.md adj. 3 | oracle at new points |
| D2.15 | `neutral_level`, `stack_flows` agree with the spec formula | spec/neutral_level.yaml | oracle at new points |
| D2.16 | `wind_speed_power_law`, `wind_speed_log_law`, `wind_speed_site`, `wind_pressure_at_height` agree with the spec formula | spec/wind_profile.yaml | oracle at new points |
| D2.17 | `power_law_fit` returns c, n, r_squared equal to the log-log least squares (route S normal equations, route X polyfit and corrcoef) | spec/fit.yaml | oracle and X at new point sets |
| D2.18 | `degree_day_regression`, `variable_base_fit` agree with the spec formula | spec/variable_base.yaml | oracle at new points |
| D2.19 | `rc1_time_constant`, `rc1_steady`, `rc1_step`, `rc1_heat_for_setpoint` agree with the closed form; step against `solve_ivp` (route X) | spec/rc1.yaml | oracle (O,S expm), X at new points |
| D2.20 | `rc1_simulate`, `rc1_heat_for_setpoints` equal repeated single steps / heats for each slice element | spec/rc1_series.yaml | oracle at new slices |
| D2.21 | `two_node_steady`, `two_node_time_constants`, `two_node_step` agree with solve / eig / expm (routes S, X) | spec/rc2.yaml | oracle and X at new networks incl. 2R2C (`g_mass_out = 0`) and 3R2C |
| D2.22 | `two_node_simulate` equals repeated `two_node_step` | spec/rc2_series.yaml | oracle at new slices |
| D2.23 | Each function's error is within the tolerance the spec states (`k eps scale`, scale per C8; degree-day scale per adj. 4) | PLAN.md C8, adj. 4 | measure ratio error / (eps scale) at all new points; report max |
| D2.24 | f32 results equal f64 results rounded within the f32 spec tolerance at the same points | PLAN.md C8, P | compare per point |
| D3.1 | Each range_note end of each of the 20 specs is reached: value exactly at the end is accepted or rejected as the note says | spec/*.yaml range_note | one call per end, per function |
| D3.2 | Every float input, for every function: NaN gives `InvalidInput` with the argument name | PLAN.md C3 | table call per argument; check name |
| D3.3 | Every float input: +inf and -inf give `InvalidInput` (or the spec-stated result) | PLAN.md C3; range_note | per argument call |
| D3.4 | Every float input: 0, negative, subnormal, largest finite are handled as the range_note says (error or finite result) | range_note | per argument call |
| D3.5 | Check order: with two bad arguments, the first in signature order is named; slice elements are checked in order | PLAN.md C3 | per function with two bad inputs |
| D3.6 | Empty slice gives `InvalidInput` with the slice name for every slice function | PLAN.md C4 | per slice function |
| D3.7 | `t_max < t_min` gives `InvalidInput` in daily, sine, sine_cutoff, triangle and series | spec daily, sine, series range_note | per function |
| D3.8 | f32 overflow of degree days and of the time constant gives `NoValue` where f64 gives a finite value | PLAN.md "Hard cases" | f32 call with large inputs vs f64 |
| D3.9 | Met Office: base equal to t_min, t_max, mean, one ulp beside t_max and t_min, no jump at each case switch | PLAN.md "Hard cases" | calls at the points; compare to oracle |
| D3.10 | Sine: base at 1e-7 of the amplitude below t_max matches oracle (stable `cos(asin s)` form) | PLAN.md C7, hard cases | oracle point |
| D3.11 | Erbs at \|h\| up to about 20 matches oracle; branch on the sign of h gives the same value at h = 0 from both sides | PLAN.md C7 | oracle at h = -20, -1e-9, 0, 1e-9, 20 |
| D3.12 | RC step with dt = 1e-6 and 1e-3 s against tau = 1e4 s matches oracle (stable `exp_m1` form); dt = 0 gives t0 | PLAN.md hard cases; spec/rc1.yaml | oracle point |
| D3.13 | Two-node: equal eigenvalues, nearly equal (`g_air_mass = 1e-6`), stiff network (`c_air = 1e3`, `c_mass = 1e9`) match oracle | PLAN.md hard cases | oracle points |
| D3.14 | Two-node with a node that has no path to the outside gives `NoValue` | spec/rc2.yaml range_note | call |
| D3.15 | Superposition with a negative sum gives `NoValue`; fit with all dp equal gives `NoValue` | spec/power_law.yaml, spec/fit.yaml | call |
| D3.16 | Fit through six points within 0.005 Pa of 50 Pa matches oracle (centred sums) | PLAN.md hard cases | oracle point |
| D3.17 | `n` in (0, 1] in infiltration/power law: n = 0, n = 1, n just above 1 behave as range_note says | spec/infiltration.yaml, power_law.yaml | per function |
| D3.18 | `neutral_level` with equal temperatures or heights, or all-zero coefficients gives `NoValue`; too-short output slice gives `InvalidInput` | spec/neutral_level.yaml | call |
| D3.19 | Wind profile: z0 not below z or z_ref gives `InvalidInput`; non-finite result gives `NoValue` | spec/wind_profile.yaml | call |
| D3.20 | Series functions: output shorter than input, unequal slice lengths, zero length give `InvalidInput` naming the slice | spec/rc1_series, rc2_series | call |
| D3.21 | Every `Error` variant (`InvalidInput`, `NoValue`) is reachable from a public call and `reason` text is non-empty | PLAN.md C3 | one call each; read Display |
| D3.22 | Results that overflow to infinity are `NoValue`, never returned as inf or NaN | PLAN.md C3 | call with max-finite inputs per function; assert finite or Err |
| D4.1 | `hdd - cdd = base - mean` for mean method (and sine, triangle, Met Office where the spec says it) | PLAN.md P | property over 1000 random points |
| D4.2 | HDD is non-increasing in a falling base and non-decreasing in base; CDD the opposite, for each daily method | field; specs | property sweep |
| D4.3 | HDD and CDD are >= 0 for every method and every valid input | field | property sweep |
| D4.4 | A constant day (t_min = t_max) gives max(base - t, 0) for all methods | specs | call |
| D4.5 | Two RC steps of dt equal one step of 2 dt; steady state is a fixed point; a long step reaches steady | spec/rc1.yaml, PLAN.md P | property |
| D4.6 | `rc1_heat_for_setpoint` makes the step end at t_set (round trip) | spec/rc1.yaml | step(heat) = t_set |
| D4.7 | Two-node: step with dt = 0 returns the state; steady is a fixed point; both time constants are positive; 2R2C case equals 3R2C with `g_mass_out = 0` | spec/rc2.yaml | property |
| D4.8 | `ua_from_energy` inverts `degree_day_energy` (round trip), `balance_point` inverts to t_set - gains/ua | spec/balance.yaml | round trip at 100 points |
| D4.9 | `power_law_flow` and `leakage_area` are inverse at the reference pressure | spec/power_law.yaml | round trip |
| D4.10 | Fit of exact power-law data (q = c dp^n) returns c, n and r_squared = 1 | spec/fit.yaml | oracle data |
| D4.11 | Superposition with B = 0 and n = 1 equals Qs + Qw; with Qw = 0 equals Qs | spec/power_law.yaml | call |
| D4.12 | Stack pressure is zero at equal temperatures, and flips sign with the temperature order; wind pressure grows with speed squared | spec/power_law.yaml | call |
| D4.13 | Infiltration flows and ACH are monotone non-decreasing in wind, ELA, and temperature difference | spec/infiltration.yaml | property sweep |
| D4.14 | Wind speed power law is the identity at z = z_ref; the log law is identity at z = z_ref | spec/wind_profile.yaml | call |
| D4.15 | Series: hdd_hourly of constant temperature t equals max(base - t, 0)/24-scaled value per the spec; degree_day_sum with one day equals that day's daily method | spec/series.yaml | call |
| D4.16 | f32 agrees with f64 within f32 tolerance for every function over 100 random points | PLAN.md P | property |
| D5.1 | C (capi/): header declares every Rust public function as `rm_energybasic_<name>` and `_f32` where the spec names both | capi header | `grep -o 'rm_energybasic_[a-z0-9_]*'`; set difference against D1.2 |
| D5.2 | C error codes: OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5, mapped from every Rust variant | capi header l.30-38 | call one case per code; NULL pointer gives 3 |
| D5.3 | C error detail flags (EXPECTED, FOUND, INDEX, EXPECTED_VALUE, FOUND_VALUE) are set for the error cases that carry them | capi header | call with bad input; read detail |
| D5.4 | C enums KIND_HEATING 0 / COOLING 1 and METHOD_MEAN 0 / MET_OFFICE 1 / SINGLE_SINE 2 match Rust DegreeDayKind and DailyMethod | capi header | compare against `degree_day_sum` results |
| D5.5 | C library replays the fixtures (values.tsv, values_f32.tsv) within route tolerances | tests/fixtures/MANIFEST | run the C replay program on the built library |
| D5.6 | wasm (wasm/): every public function is exposed in wasm/src/lib.rs and in wasm/js/energy-basic.d.ts, f32 and f64 where named | wasm/js, wasm/src | grep `pub fn`; compare with `.d.ts` |
| D5.7 | wasm errors map InvalidInput and NoValue to distinct JS errors with the name | wasm/js | node call with bad input |
| D5.8 | wasm replays the fixtures within tolerance | tests/fixtures | node replay script |
| D5.9 | Go pure (go/): every public function exists with f32 and f64 variants or generics; `grep -n '^func [A-Z]' go/*.go` agrees with D1.2 | go/*.go | grep; set difference |
| D5.10 | Go errors (go/errors.go): both variants are distinguishable with `errors.As`/`Is` and carry the name | go/errors.go | call bad input |
| D5.11 | Go pure replays the fixtures within tolerance | go/replay_test.go (name only) | `go test` replay target, exit 0 |
| D5.12 | Go cgo (go/cgo/): exposes every C function through a Go wrapper and maps every C error code 1-5 | go/cgo | grep; call per code |
| D5.13 | Go cgo and Go pure agree on 100 random points per function within tolerance | go, go/cgo | script |
| D5.14 | Python ctypes (python/ricemath_energy_basic/): `__all__` has every function and its `_f32` variant, `EnergyBasicError`, `DailyMethod`, `DegreeDayKind` | `__init__.py`, `__init__.pyi` | import and compare `__all__` with D1.2 |
| D5.15 | Python maps error codes 1-5 to `EnergyBasicError` with kind and name; the `.pyi` stub matches the functions | python/ricemath_energy_basic | call; compare stub names |
| D5.16 | Python replays the fixtures within tolerance | tests/fixtures | replay script |
| D5.17 | Binding surfaces absent from the base (pyo3, SIMD if absent) are not findings; a function an open row will add is not a finding | task text D5 | list the surfaces present |
| D5.18 | All bindings return the same value (bit equal for f64 at the same call) as Rust for 20 shared points per function | all | script |
| D6.1 | Every public item has a doc comment with units (or "unit-neutral"), valid range, citation and the f32 rule | task D6; PLAN.md C9 | `cargo doc` with `missing_docs`; read the first item per module |
| D6.2 | Each doc states which f32 rule applies: f64-compute-round-once for published f64 coefficients, caller's type otherwise | owner decision D45 | read each function doc |
| D6.3 | Each public function has one example that compiles and runs | task D6 | `cargo test --doc`, count examples vs functions |
| D6.4 | Each citation names a source and has no locator that was not read (`read: none`) | AGENTS.md citation rule; spec citations | read spec citations |
| D6.5 | Each module doc says which quantities must use one consistent unit set | PLAN.md C9 | read module docs |
| D6.6 | README or docs do not name a build machine, a development branch or an absolute path | task limits | `grep -rn '/home/\|/data/' .` outside target |
| D7.1 | Fixtures come from the oracle: values.tsv and values_f32.tsv are reproducible by `gen_fixtures.py` and match MANIFEST | tests/fixtures/MANIFEST | `tools/check_fixtures.py` |
| D7.2 | No fixture value in tests/ was produced by the crate | task D7 | check_fixtures; read generator headers |
| D7.3 | No test tolerance is wider than the spec's `k eps scale` | PLAN.md C8 | list tolerances in tests, compare |
| D7.4 | No test is `#[ignore]` without a reason | task D7 | `grep -rn '#\[ignore' tests src` |
| D7.5 | No `#[allow]` anywhere; each `#[expect]` has a reason; baseline is one expect in src/float.rs | PLAN.md C10; AGENTS.md | grep |
| D7.6 | Gate: `tools/gate.sh` exits 0 and its last line is `GATE GREEN` | task | run the gate |
| D7.7 | Each test file for a module has at least one test of an error variant and one test of a range end | spec range_note | read test names only |
