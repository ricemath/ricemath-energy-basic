Fix of red gate step "crate package: unpack it ...".
Cause: the cached test binary in target/package-test baked the CARGO_MANIFEST_DIR of an earlier unpack (env! at compile time); cargo reused it because the unpacked files have old mtimes.
Fix: gate runs `cargo clean -p ricemath-energy-basic` in target/package-test before the test; the four packaged tests that read data (common, tracer_gas, wind_profile, release) read CARGO_MANIFEST_DIR at run time.
Checked by hand: unpacked package, cargo test --offline: all pass (162 in the lib/doc totals, no failures).
