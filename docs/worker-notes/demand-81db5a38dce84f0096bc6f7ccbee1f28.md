Implement the JavaScript WebAssembly wrapper, handwritten types, package metadata, and documentation.
Read repository rules and ABI before editing; preserve the prescribed ABI and wrapper surface.
Validate the initial missing-wrapper failure, build wasm, run focused Node checks, and run tools/gate.sh.
The launcher owns commits; record validation outputs here for its commit record.
- 2026-12-02T14:14:56Z launcher: no commit for 62 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-81db5a38dce84f0096bc6f7ccbee1f28.md.
Read ABI and lint configuration; initial import failed with ERR_MODULE_NOT_FOUND as expected. Wrote wrapper, declarations, metadata, and member documentation; next build and strict-check.
- 2026-12-02T14:16:26Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-81db5a38dce84f0096bc6f7ccbee1f28.md, wasm/js/energy-basic.d.ts, wasm/js/energy-basic.js, wasm/js/package.json.
Wasm release build and strict tsc passed. Required outputs: 37 36; examples 4.125 18; invalid input 513 1 t_max. Broad Node check initially used invalid equal base/upper; corrected the test inputs and reran.
Focused Node checks passed for all 36 named members in f64/f32, all selector combinations, rejected names without dispatch, error copies, memory growth, offset views, ArrayBuffer and compiled Module. Gate is running; no implementation failures found.
Additional Node check passed with 200000 hourly temperatures forcing memory growth during argument allocation; f32 output is exactly representable in f32. Gate passed lint and workspace tests and is checking no_std next.
Complete: wrapper, declarations, private package metadata, and JavaScript documentation (part 3 done). Wasm build, strict tsc, required Node outputs and broader adapter/memory checks passed. tools/gate.sh exited 0; last line GATE GREEN. Launcher owns commits; no git writes performed.
