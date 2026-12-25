Start: read state, find coverage test status, finish gate hook/docs.
Found 12 missing: sine(8)+monthly erbs/hitchin(4). Porting monthly first, sine if time.
Wrote monthly measured Ada (4 fns). Next: compile, test vs tsv, then sine.
- 2026-12-25T10:38:01Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: ada/src/ricemath_energy_basic-generic_monthly.adb, ada/src/ricemath_energy_basic-generic_monthly.ads, ada/tests/run_tests.adb, ada/tests/uncertain_tests.adb, ada/tests/uncertain_tests.ads, docs/worker-notes/demand-a8dbd2e489a5417798b6f9cb5bd9dc63.md.
Monthly done+tests pass (18 ok). Next: sine 8 fns.
- 2026-12-25T10:39:32Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: ada/src/ricemath_energy_basic-generic_monthly.adb, ada/src/ricemath_energy_basic-generic_monthly.ads, ada/tests/run_tests.adb, ada/tests/uncertain_tests.adb, ada/tests/uncertain_tests.ads, docs/worker-notes/demand-a8dbd2e489a5417798b6f9cb5bd9dc63.md.
Wrote sine measured Ada; compiling.
- 2026-12-25T10:42:05Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: ada/src/ricemath_energy_basic-generic_monthly.adb, ada/src/ricemath_energy_basic-generic_monthly.ads, ada/src/ricemath_energy_basic-generic_sine.adb, ada/src/ricemath_energy_basic-generic_sine.ads, ada/tests/run_tests.adb, ada/tests/uncertain_tests.adb, ada/tests/uncertain_tests.ads, docs/worker-notes/demand-a8dbd2e489a5417798b6f9cb5bd9dc63.md.
Sine done, Ada tests 18 ok incl 28 sine rows. Next: coverage test, docs (ada.md, pages, scope, changelog).
docs/ada.md section added. Next: scope doc, changelog, gate checks.
docs, scope, changelog done; checking gnatformat/gnatcheck.
- 2026-12-25T10:44:37Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_energy_basic-generic_daily.adb, ada/src/ricemath_energy_basic-generic_infiltration.adb, ada/src/ricemath_energy_basic-generic_iso13790.adb, ada/src/ricemath_energy_basic-generic_monthly.adb, ada/src/ricemath_energy_basic-generic_monthly.ads, ada/src/ricemath_energy_basic-generic_power_law.adb, ada/src/ricemath_energy_basic-generic_power_law.ads, ada/src/ricemath_energy_basic-generic_rc1.adb, ada/src/ricemath_energy_basic-generic_sine.adb, ada/src/ricemath_energy_basic-generic_sine.ads, ada/tests/run_tests.adb.
