Will inspect the plan and Perl public API before writing the named documentation and example.
Will add tests first for documentation parity and an isolated distribution build.
Will keep fixture and implementation files unchanged and verify the focused tests and project gate.
Added both tests first: documentation test fails on the missing document; dist test fails on absent MANIFEST entries as expected. The dist commands already run successfully in a temporary directory.
Wrote the full 120-name API table and five-call example. The C library builds offline. Corrected the local Perl tool include path and regenerated the new scripts after an initial formatter invocation failed.
