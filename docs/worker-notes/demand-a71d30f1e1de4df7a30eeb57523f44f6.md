I will inspect the Python API and documented function facts, then add the assistant catalogue and questions.
I will preserve the supplied checker and adapt only repository-specific needs.
I will add package-resource validation and focused gate steps, and run relevant checks without the full gate.
The API uses generated signatures and dataclass records; checker adaptations will preserve those types and serialize fields.
- 2026-12-31T19:24:29Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/energy-number-forms-tool.md, docs/worker-notes/demand-a71d30f1e1de4df7a30eeb57523f44f6.md, tests/assistant.rs, tools/check_assistant.py, tools/gate.d/12-number-forms.sh, tools/gen_number_forms.py.
- 2026-12-31T19:25:29Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/energy-number-forms-tool.md, docs/worker-notes/demand-a71d30f1e1de4df7a30eeb57523f44f6.md, tests/assistant.rs, tools/check_assistant.py, tools/gate.d/12-number-forms.sh, tools/gen_number_forms.py.
Initial Rust regression tests failed on missing catalogue data as expected. The final tests use Node so the Rust archive stays independent of Python; five search misses require better aliases.
All 46 search questions now rank their intended function in the top three; example generation and checker self-test pass. Next I will validate compiled-backend records and installed wheel data.
Reviewed every generated example result against its documented quantities and formulas, including Wh versus kWh, absolute stack temperatures, tuple order and record fields. Node regression tests and Ruff pass.
Focused tests through mw-test passed (4 tests in 1 second); sh tools/lint.sh passed. The native backend built successfully; I am checking the full package wheel next.
The primary package wheel built and installed offline, explicitly including assistant.json and the C library. The basics check first needed the generated bibliography page; regenerating it is a normal gate prerequisite.
The installed compiled wheel passed both checker modes and the byte-for-byte resource test. Packaging regression tests passed (3); mw-test did not support that Python selection, so I ran those existing tests directly. Adding verified spreadsheet names for every entry and a metadata coverage regression.
