Inspect the gate and workflow setup within the assigned checkout.
Add a failing prerequisite check for the missing gate dependency.
Update fixed setup versions and verify all gate prerequisites.
Run focused checks and the project gate; record any limits.
Confirmed missing maturin and the separate pyo3 lockfile fetch; found floating JS versions and missing venv setup. Add setup regression checks before the fix.
New regression tests failed on missing maturin and pyo3 fetch as expected. Setup now pins wheel tools, JS packages, Node, and a signed Ubuntu archive date; add full install coverage next.
Added install coverage and removal tests for all system, Python, JS, Go and target prerequisites. Bash syntax and Node syntax pass; focused tests and the full gate are running offline.
