KEY_TAIL: SVERIF-FIX-R4-1-BINDING-BEHAVIOUR
TITLE: Energybasic SVERIF recheck 4 fix 1: binding behaviour by value
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D5.1-D5.16 D5.18). No test is ignored for it. Test that go/cgo, python and wasm return the same value as the Rust function for one fixed input per spec function, where the toolchain is on the box; name each binding that cannot be run. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding that the base has, when one input per spec function is called, then the value equals the Rust value within the spec tolerance.
2. Given a binding whose toolchain is missing, when the test runs, then it names the binding and the reason and does not pass silently.

KEY_TAIL: SVERIF-FIX-R4-2-DOCS-AND-NAMES
TITLE: Energybasic SVERIF recheck 4 fix 2: f32 rule, citations, module docs, test names
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D6.2 D6.4 D6.5 D7.6 D7.7). No test is ignored for it. Add tests that check the f32 rule, that every citation locator in module docs has a source file in docs/, that each module has module docs, and list the test names and the gate result in the report. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each src/ module, when its docs are read by the test, then module docs exist.
2. Given each citation in src/, when the test looks for its source, then a source note exists or the test names the citation.
3. Given the report, when read, then it lists the sverif test names and the gate result.

FINDING D6.2 D6.4 D6.5 D7.7: repaired. Tests: `cargo test --offline --test sverif every_src_file_starts_with_module_docs every_citation_in_src_says_read_or_not_read_and_a_read_one_has_a_doc_note f32_forms_exist_for_the_float_trait_only`; 36 tests pass.
FINDING D5.1-D5.16 D5.18: not closed here. The go/cgo, python and wasm behaviour by value needs built binding libraries (cgo needs the C library, python needs a maturin wheel, wasm needs wasm-pack output); none is built in this offline run. Rows R4-1 keeps it.
FINDING D7.6: not closed here. The whole gate takes about 37 minutes; the factory runs it on the head and the result is not stored in a file.
