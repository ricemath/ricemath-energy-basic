This attempt addresses the reported generator lint and complexity findings.
I will preserve the neutral-level method, fixtures, and authorized task scope.
I will check focused Rust tests and the project gate after the correction.
Reproduced all seven pyright errors; oracle dependencies exist in the dedicated Python environment.
The graph index has no indexed files, so I inspected the named generator directly.
Reduced generator helpers from five to four; ruff, vulture, and refurb pass.
Pyright now reports zero errors; focused Rust tests pass for both fixture types and properties.
Regeneration with the dedicated oracle interpreter reproduced both fixture files byte-for-byte; the project gate is running.
Gate stopped in its lint self-test: a transient CodeGraph lock disappeared during the repository copy. I will retry unchanged.
Final: all reported lint tools pass, generator helper count is reduced by one, and both fixtures reproduce byte-for-byte.
Focused neutral-level tests pass; the unchanged gate retry completed with GATE GREEN, including no_std and microcontroller checks.
