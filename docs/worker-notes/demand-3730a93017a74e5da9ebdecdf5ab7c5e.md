Plan: run tools/gate.sh, fix the ruff baseline finding for tools/matlab/gen_mex.py and the one node test failure (excel replay), keep gate green.
Found: tools/gate.sh needs approval in this sandbox, so it was not run. `ruff check tools/matlab/gen_mex.py` -> [] (fixed in 11ac5543).
Found: excel tests without the wasm build fail only on the missing RICEMATH_ENERGY_BASIC_WASM / _RESULTS env vars; the others pass. The failing test of the last review is not known from here.
No code change made. The gate must be re-run by the launcher.
