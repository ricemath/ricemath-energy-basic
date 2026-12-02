Reduce the existing Go power-law row to the 400-line post-check budget.
Preserve the eleven public functions, fixture replay, and error semantics.
Use table-driven tests and shared helpers; run focused Go checks and the project gate.
Confirmed 582 Go lines; CodeGraph index contains no symbols. Consolidating ordered validation and replay checks, with redundant property ports eligible for removal under the row note.
Focused race tests passed after validation reuse. Retaining every fixture row and core flow/neutral properties; trimming overlapping supplemental error, overflow, cross-precision, and wind identity ports to meet 400 lines.
All fixture replays pass, including the actual 17 neutral rows per type. Final size reduction keeps arithmetic order and core property checks; running the full project gate next.
Go files now total 400 lines. Full gate reached Go staticcheck, then failed writing its read-only default cache; rerunning with temporary writable caches, without changing project configuration.
Writable caches resolved the environment failure. Gosec rejected the shortened variable-path reader; restored fs.ReadFile with os.DirFS, keeping the Go total at 400 lines, and rerunning the gate.
Finished: 582 to 400 Go lines, all fixture replays retained; full gate exited 0 with GATE GREEN, including race tests, lint and cross-builds. Supplemental zero-wind superposition, wind identity/square-scaling, and f32/f64 agreement property ports were omitted for the budget; supplemental input/overflow tests rely on retained fixture coverage.
