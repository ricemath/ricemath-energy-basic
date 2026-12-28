I will inspect the named lint sites and the repository lint configuration.
I will preserve public signatures and arithmetic order while fixing private implementation findings.
I will run the focused lint and binding tests from the project gate; the full gate is reserved for the factory.
I will compare changes against the pinned base and record validation here.
Inspected the baseline: all five files already have zero entries. Refactored the private yearly helper into a private input record and made the Swift example executable path literal; public signatures and import blocks retain their existing gate configuration.
The Python gate lint and format checks pass, as do the Swift checker lint, lint-standard checker/self-test, and fixture manifest check. Building the C library and running workspace clippy before the focused binding tests.
Workspace clippy passed. The first binding-test invocation raced the release build and failed collection because the C library was not yet present; I will rerun after the build completes.
Public Python signatures match AST signatures from the pinned base; core/C/JS API files, both lint baselines, and all fixtures are unchanged. Focused Python tests and the Swift example build are running.
Focused binding tests passed: 19 passed, 1 wheel-only test skipped. Swift example built successfully and swift/check_example.py passed. A direct pinned-base comparison initially hit shared ctypes class registration in the comparison harness; after sharing identical ctypes types, all 18 f64/f32 result/error comparisons matched bit for bit. Running the full Python binding test directory with generated Rust reference output next.
The Swift output check and repeated lint checks pass. The only code changes are the private input grouping and fixed relative Swift executable after chdir(ROOT); no arithmetic expression or C argument order changed. Reference-output generation is still running before the full Python binding suite.
