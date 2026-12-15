Read the repository plan and existing SIMD implementation before changing code.
Add ARM64 kernels with scalar operation order and bit-identical batch results.
Extend required tool checks and run focused tests, then the project gate.
Keep fixture files unchanged and record validation limits here.
The merged work already has NEON kernels and QEMU gate steps; checking missing CI prerequisite lists and target installation before validation.
