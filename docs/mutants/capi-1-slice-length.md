Previously not caught: 2; killed by this row: 2; equivalent: 0.

The former `slice_length` helper is now `buffer_len`; its comparison remains at
`capi/src/lib.rs:371:35`. Production code is unchanged.

| Location | Mutation | Checkable reason and regression test |
|---|---|---|
| `capi/src/lib.rs:371:35`, `buffer_len` | `>` to `==` | `slice_length_rejects_excess_bytes_and_multiplication_overflow` rejects byte counts strictly above `isize::MAX`, which the equality comparison accepts. |
| `capi/src/lib.rs:371:35`, `buffer_len` | `>` to `>=` | `slice_length_accepts_exact_byte_limit` accepts exactly `isize::MAX` bytes for `u8`, which the greater-or-equal comparison rejects. |

These tests are in the existing `#[cfg(test)]` module of `capi/src/lib.rs` and
call only the safe arithmetic helper, without allocation, slice construction,
or pointer access. The equality boundary cannot be demonstrated through the
current C exports: their element sizes are even, whereas `isize::MAX` is odd.
The generic helper supports `u8`, so the greater-or-equal mutation is observable
there and is not listed as equivalent.

`capi/tests/mutants_1_slice_length.rs` checks exported hourly calls with zero,
one and two elements in f32 and f64 against the core result, including unchanged
output bits on error, full detail contents, zero-filled text and validity bits,
and a null input at zero length. It also checks every status kind's exact name
and kind extraction with and without packed argument positions.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:93:13`, `copy_text` | `-=` to `/=` | There is no iteration limit: if truncation lands inside a UTF-8 character and index 1 is also inside a character, division by 1 leaves `end` unchanged forever. |

In the original loop, subtraction decreases `end` until a character boundary is
reached, with at most three decrements for valid UTF-8. The mutated loop can run
without a limit; production code was left unchanged as required.

Validation uses cargo-mutants 27.1.0, offline, with two workers to obey the
repository CPU limit. The initial full run found 58 mutants: 2 missed, 42 caught,
13 unviable and the listed timeout. The final full run found 44 caught, 13
unviable, the same timeout and zero missed mutants; both listed comparisons are
now caught. The retained-head recheck reproduced 44 caught, 13 unviable, one
timeout and zero missed mutants (58 total in two minutes; exit 3 for the
known timeout). All five new tests complete in under 0.01 seconds per test in the
focused runs. No original-code defect was found.

The gate recheck uses checkout-local `TMPDIR` and `XDG_CACHE_HOME` directories
under `target/`. Go lint completed with zero issues, resolving the retained
parallel golangci-lint failure. Workspace tests, no_std checks, C smoke tests,
WebAssembly replay, Go race tests and cross builds, Perl tests, MATLAB checks
and Excel tests passed.

The gate exited 1 at XLL clang-tidy 18.1.3: `misc-include-cleaner` reports no
direct header for `size_t` at `excel-xll/src/xll.c:20` and
`excel-xll/tests/harness.c:25`, although those files already directly include
`<stddef.h>` at lines 4 and 5 respectively. Adding the installed MinGW compiler
include directory to the diagnostic invocation did not resolve the finding
and caused additional compiler-header incompatibilities. No lint was disabled
and no file outside this row was changed to bypass the check. The final Wine
harness was not reached, and this run did not print `GATE GREEN`.
