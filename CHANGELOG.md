# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the
  selectors `DegreeDayKind` and `DailyMethod`, the network `TwoNode` and the fit result
  `PowerLawFit`.
- `hdd_mean`, `cdd_mean`, `hdd_met_office`, `cdd_met_office`, `rc1_time_constant`, `rc1_steady`,
  `rc1_step` and `rc1_heat_for_setpoint`, with unit tests and the replay of every fixture row (f64
  and f32).
- Stub modules and specs for the other 24 functions; fixtures for all 32 functions with an mpmath
  oracle, a second mpmath route and scipy or numpy values; fixture, spec and lint checks in the
  gate.
