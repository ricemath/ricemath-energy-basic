# Energybasic expansion after release 0.1

This is a scoped proposal, not a change to PLAN.md or an authorization to implement.
Evidence: PLAN.md (scope, later list, C1-C10), all 20 spec headers and citations,
src/lib.rs public exports, PROVENANCE.md and docs/sverif/dod.md (D1.3, D5-D7).
SKIPPED: pinned upstream documentation and adjacent-module docstrings for mpmath 1.4.1,
numpy 2.5.5 and scipy 1.18.1; this session forbids network access, so no download was attempted.
No upstream source code, paper text, handbook table or reference value was read or copied.
The shortlist comes from repository mathematics and use cases inferred from the existing API;
it does not claim an upstream module survey or measured user demand.

## Baseline and exclusions

PLAN.md's 32-function scope is older than the specs. Cutoff sines, triangle methods,
bins, variable-base regression, wind profiles, tracer gas, neutral level, Hitchin and
fixed-step one/two-node slice simulation already have implemented specs. They are
excluded as new work even where root re-exports are absent. A re-export audit belongs
to SVERIF-2, not to this expansion. The remaining PLAN.md numerical deferrals are
AIM-2 coefficients, 5R1C, larger networks and multi-zone stack effects. PLAN.md gives
no individual deferral reason beyond release scope; the table says whether that still holds.
Unit types, language/platform work and calculator pages are product work, not new functions.

## Source, licence and sizing conventions

M = mpmath 1.4.1 documentation; N = numpy 2.5.5 documentation; S = scipy 1.18.1
documentation. PROVENANCE.md records BSD-3-Clause for all three; this is a repository
licence check, not a fresh review of upstream files. They supply validation values only.
Math = a new derivation from the named repository spec; no third-party implementation
or dataset. New project material uses MIT OR Apache-2.0. Paper/standard rights below
are unverified: a later authorized source review must check terms before reading new
sources, update PROVENANCE.md first where required, and record actual read locators.
No candidate needs distributed reference data. Any later measured weather/building data
needs an owner check of its separate terms. Coefficient and shelter tables remain caller inputs.

Each signature below has `<T: Float>` and returns the shown `Result<..., Error>`;
existing `TwoNode`, `DailyMethod` and `DegreeDayKind` types are reused. C9 unit neutrality,
ordered validation, no allocation, libm-only transcendental math and both float types apply.
Sizes are counts of medium rows, not promises to fit a complex model into one row.
A core function with spec, independent oracle, generated fixtures and edge tests costs
1-2 m rows; estimates above that split research, numerical method and implementation.
For **each** candidate, add separate binding work: C 1 m, wasm/JS 1 m, Go pure 1 m,
Go cgo 1 m, ctypes 1 m, and pyo3 1 m if that surface is authorized (6 m total).
SVERIF D5.17 says pyo3 absence is not a defect; creating that surface needs its own
prerequisite rows. Other existing bindings (Perl, MATLAB, Excel, XLL) need explicit
owner coverage decisions and separately sized rows; the six-row allowance excludes them.
No core dependency, lint checker or new ricemath dependency is proposed.

## Candidate table

| ID / kind | Name and Rust signature sketch | User reason and its source | Source and licence | Oracle routes | Core size / needs |
|---|---|---|---|---|---|
| C1 Convenience | `flow_from_ach(ach: T, volume: T) -> Result<T, Error>` | Users who measure ACH need volume flow for leakage/energy calculations; inverse use of spec/infiltration.yaml `air_changes_per_hour`. | Math; M/N BSD-3-Clause. | O high-precision inverse; X numpy arithmetic (coarse); P ACH round trip. | 1 m; freeze per-second flow convention; no new tools/research. |
| C2 Convenience | `power_law_coefficient_from_area(area: T, n: T, dp_ref: T, rho: T, cd: T) -> Result<T, Error>` | Users have leakage area but need a flow coefficient; inverse use of spec/power_law.yaml `leakage_area`. | Math/orifice equation; M/N BSD-3-Clause; no handbook data. | O high-precision inverse; X numpy powers (coarse); P area round trip. | 1-2 m; decide overflow order and tolerances; no new tools. |
| C3 Convenience | `rc1_simulate_variable_dt(r: T, c: T, dt: &[T], t0: T, t_out: &[T], q: &[T], out: &mut [T]) -> Result<(), Error>` | Irregular controller samples need their actual elapsed intervals; inferred use of spec/rc1_series.yaml fixed-dt simulation. | Math/linear ODE; M/S BSD-3-Clause. | O independent high-precision recurrence; X solve_ivp per interval; P constant-dt equivalence. | 2 m; generator extension and mirror; no new checker/dependency. |
| C4 Convenience | `degree_day_sum_bases(days: &[[T; 2]], bases: &[T], kind: DegreeDayKind, method: DailyMethod, out: &mut [T]) -> Result<(), Error>` | Screening candidate balance temperatures needs many bases; use case from spec/variable_base.yaml and spec/series.yaml. | Math plus inherited daily-method citations, rights unverified; M/S BSD-3-Clause. | O independent daily forms; X quad for sine, numpy for mean; P one-base equivalence. | 2 m; choose output contract and method coverage; audit inherited methods first. |
| C5 Convenience | `two_node_heat_for_setpoint(net: &TwoNode<T>, dt: T, state: [T; 2], t_out: T, q_mass: T, t_air_set: T) -> Result<T, Error>` | A two-node controller needs the constant air heat that reaches its target; sibling inverse use of spec/rc1.yaml and spec/rc2.yaml. | Math/affine ODE response; M/S BSD-3-Clause. | O augmented exponential and solve; X expm plus scalar solve; P step round trip. | 2 m; stable small-dt response and singular-response policy need analysis. |
| C6 Sibling | `aim2_coefficients(height: T, leakage_split: [T; 3], n: T, wind_factor: T) -> Result<[T; 2], Error>` (provisional inputs) | Building geometry is easier to obtain than stack/wind coefficients; PLAN.md AIM-2 deferral. | Walker/Wilson paper named in spec/power_law.yaml; paper rights unverified; M/N BSD-3-Clause. | O independent published equations once read; X numpy arithmetic; P limiting/scaling cases. | 3-4 m; research first, exact model/input schema unresolved; no table copying. Deferral reason is scope only and still holds pending source review. |
| C7 Sibling | `five_r_one_c_step(conductances: [T; 5], c: T, dt: T, t_mass: T, boundaries: [T; 2], gains: [T; 3]) -> Result<[T; 3], Error>` (provisional schema) | A standardized reduced building model adds surface/air temperatures; PLAN.md ISO 13790/52016 deferral. | ISO standards named by PLAN.md; terms/edition unverified; M/S BSD-3-Clause. | O standard equations at high precision; X independent linear solve/integration; P energy balance and steady limit. | 4-6 m; choose standard/edition and discretization, read equations legally; scope deferral still holds. No prescribed tables. |
| C8 Sibling | `thermal_network_step(c: &[T], g: &[T], dt: T, state: &[T], loads: &[T], out: &mut [T], scratch: &mut [T]) -> Result<(), Error>` (dense flattened g) | Models with extra walls need more than two nodes; PLAN.md larger-network deferral. | Math/linear ODE, generalizing spec/rc2.yaml; M/S BSD-3-Clause. | O mpmath expm; X scipy expm; P reduction to two nodes. | 4-6 m; choose matrix storage, scratch bounds and stable exponential without dependencies; scope deferral still holds. |
| C9 Sibling | `multi_zone_stack(links: &[[T; 5]], temps: &[T], rho: T, g: T, pressures: &mut [T], flows: &mut [T], scratch: &mut [T]) -> Result<(), Error>` (link schema undecided) | Connected zones cannot share a single neutral level; PLAN.md multi-zone stack deferral and spec/neutral_level.yaml limitation. | Math/pressure-flow conservation; M/S BSD-3-Clause; no other building-library code. | O independent nonlinear balance solve; X scipy root; P each-zone conservation and one-zone reduction. | 5-8 m; research anchoring, disconnected graphs and convergence; scope deferral still holds; workspace design required. |
| C10 Adjacent; BUILD-6 | `ventilation_conductance(flow: T, rho: T, cp: T) -> Result<T, Error>` | Connect infiltration volume flow to RC heat conductance using sensible heat balance; inferred bridge between spec/infiltration.yaml and spec/rc1.yaml. | Math/energy balance; M/N BSD-3-Clause; density and heat capacity supplied by caller. | O high-precision product; X numpy arithmetic (coarse); P scaling and zero flow. | 1 m; decide sign convention; no material-property dependency or new tools. |
| C11 Adjacent; BUILD-6 | `heat_recovery_effective_flow(flow: T, effectiveness: T) -> Result<T, Error>` | A ventilation user needs the sensible-loss equivalent flow after recovery; energy-balance use case adjacent to spec/infiltration.yaml. | Math/definition of sensible effectiveness; M/N BSD-3-Clause; no equipment data. | O high-precision product; X numpy arithmetic; P zero/full effectiveness limits. | 1 m; owner must accept simplified balanced-flow model and exclude latent/frost behavior. |
| C12 Adjacent; solar/building-gains catalog crate, ID unavailable | `transmitted_solar_gain(irradiance: T, area: T, transmittance: T, shading: T) -> Result<T, Error>` | RC loads need window solar gains; PLAN.md explicitly defers solar gain models. | Math/product only; M/N BSD-3-Clause; no glazing/shading tables. | O high-precision product; X numpy arithmetic; P scaling and zero transmission. | 1-2 m plus catalog allocation; owner must identify the owning crate and distinguish incident irradiation from solar-position research. |

## Start conditions for the drafted candidates

Four draft specs below use the existing spec field set and `status: proposed`.
Their fixture paths and test names are future deliverables, not existing or generated evidence.
Before implementation, authorize generator/test/helper paths in separate rows, settle each
ranked decision, measure mirror-derived bounds for f32/f64 (no invented tolerance), and
approve root exports and binding rows. No change to spec/, tools/ or fixtures is made here.
The implementation rows must freeze their operation order and invalid-input names before
fixture generation; independent routes must never call the implementation under test.
Tests for every new scenario must complete in under one minute; no whole-board read or
Petri-net change is needed. No implementation row should exceed 40 minutes of writing;
research or shared-surface changes must be separate dependencies, not hidden in a core row.

## Ranked list and decisions before starting

1. **C1 flow_from_ach** — draft [flow_from_ach.yaml](proposed/flow_from_ach.yaml); approve the explicit ACH-to-per-second convention and multiplication order.
2. **C10 ventilation_conductance** — draft [ventilation_conductance.yaml](proposed/ventilation_conductance.yaml); approve nonnegative sensible conductance and caller-owned properties.
3. **C2 power_law_coefficient_from_area** — draft [power_law_coefficient_from_area.yaml](proposed/power_law_coefficient_from_area.yaml); approve the reference-pressure inverse and numerical range contract.
4. **C3 rc1_simulate_variable_dt** — draft [rc1_simulate_variable_dt.yaml](proposed/rc1_simulate_variable_dt.yaml); approve exact output length, prevalidation and the prefix-on-numerical-error contract.
5. **C11 heat_recovery_effective_flow** — accept balanced sensible-only recovery or defer to a fuller ventilation model.
6. **C4 degree_day_sum_bases** — select method coverage after the SVERIF source audit and fix batch failure semantics.
7. **C5 two_node_heat_for_setpoint** — select a stable input-response calculation and conditioning cutoff before drafting the method.
8. **C6 aim2_coefficients** — obtain/check the cited paper and select the model variant and physical input schema without tables.
9. **C12 transmitted_solar_gain** — identify the catalog owner; do not add a solar library dependency to BUILD-6 without approval.
10. **C7 five_r_one_c_step** — choose the ISO edition and equation-only scope, confirm source access terms, and split research from implementation.
11. **C8 thermal_network_step** — approve matrix/workspace representation and a feasible allocation-free solver, or place general networks in another crate.
12. **C9 multi_zone_stack** — approve zone/link schema, reference pressure and convergence policy; split source review, solver, fixtures and bindings.
