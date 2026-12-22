I will inspect the repository rules and retained provenance review finding.
I will preserve the existing platform workflow implementation and task criteria.
I will correct the out-of-scope change if the base comparison confirms it.
I will run the declared project gate and record the result.
The retained finding identifies the single provenance row added by the input-fetch commit; restored PROVENANCE.md exactly to the pre-task base without changing workflows.
The bounded git display truncates long lines even in subprocess output; used the system git read-only blob command to restore exact bytes and verified equality. The gate has passed workflow checks and is running compiled checks.
Verified the restored provenance has no diff against e7fc3ae1. The full gate passed core tests and doctests and is checking SIMD and bindings; no test code was changed.
The gate passed core and SIMD tests, including AArch64 emulation; it continues through the remaining platform and binding checks.
