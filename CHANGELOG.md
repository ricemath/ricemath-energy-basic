# Changelog

## Unreleased

- C library `capi/` (stateless, error details, static and shared library, `no_std` static library, generated header `capi/include/ricemath_energybasic.h`, the functions listed in `docs/c-api.md` in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/energy-basic`, private, not published) over the C library; every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_energy_basic` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the native build.
- Python package renamed to `python/pyrmathenergybasic`; platform wheels `pyrmathenergybasic` (`py3-none-<platform>`) hold the C library under `_lib/`; `python/setup.py` builds it with cargo; the gate builds, installs and replays the wheel; `.github/workflows/wheels.yml` builds Linux, macOS and Windows wheels as an artifact (not published).

## 0.1.0 (not published)

- Degree days: daily mean and Met Office, single and double sine, hourly, series sum and monthly Erbs.
- Balance point, degree-day energy and inverse.
- Infiltration: Sherman-Grimsrud, enhanced flow and air changes per hour.
- Power law: stack and wind pressure, flow, leakage area, superposition and blower-door fit.
- RC models: 1R1C and two-node 2R2C / 3R2C.
- Validation report and tests cover all 32 functions for f32 and f64.

## Owner release checklist

Nothing has been published. Before the first publish:

1. Check the MIT OR Apache-2.0 licence files and notices.
2. Review the release, then remove `publish = false` in `Cargo.toml`.
3. Review `cargo package --list` output.
4. Run `cargo publish --dry-run`.
5. Create and push the 0.1.0 tag when ready.

Open points from `PLAN.md`: the method forms in adjustment 3 were written from memory and were not checked against sources. Adjustment 1 makes infiltration coefficients caller inputs; no handbook or standard tables are included. The gate pa <<cut 50 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 26 bytes)
