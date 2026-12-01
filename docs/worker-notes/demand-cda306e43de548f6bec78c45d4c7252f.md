Implement four sine upper-cutoff functions within the assigned file set.
Start with a failing Rust integration test, then generate independent oracle data.
Validate f32/f64, numerical integration and properties; finish with the project gate.
Initial integration test fails on all four missing symbols; CodeGraph has no indexed files.
Using the available local mpmath/numpy environment because the requested oracle interpreter is absent.
Implemented all four cutoff functions; generated both numeric types with independent mpmath and numpy integration routes.
Added implemented cutoff spec and route O/X/P replay tests; resolving compiler and lint feedback.
Focused cutoff suite passes: 240 rows per type, including 68 f64 and 72 f32 error rows.
Spec, formatting, Clippy and lint checks pass; full gate is running.
Full tests, doctests and documentation checks pass; checking the final microcontroller no_std build.
Complete: four APIs, generator, two generated datasets, Rust tests and implemented spec; tools/gate.sh ended GATE GREEN, including no_std microcontroller build.
