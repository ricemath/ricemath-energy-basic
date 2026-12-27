# Worker notes: ENERGY-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER
- Plan: add capi/build.rs (SONAME / install_name), Linux test in capi/tests/ using readelf, workflow steps in c-release.yml, doc+changelog line.
- Focused tests only; no full gate (too slow for 40 min).
- wrote capi/build.rs (turn 5). next: capi/tests/soname.rs, workflow steps, doc, changelog
- workflow steps added (turn ~7)
- soname tests pass (3/3, turn 12). next: doc line, changelog, commit
- doc+changelog done (turn 14). next: commit
- focused tests green: soname 3/3, c_release_workflow 6/6, release_ci_capi_jobs ok. committing (turn ~20). gate not run (time).
