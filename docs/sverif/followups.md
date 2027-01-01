# Follow-ups after recheck 6

Open finding F2, grade B.

1. D5.1-D5.16 D5.18: add tests in tests/sverif.rs that call go/cgo, python and wasm with one fixed input per spec function and compare with the Rust value within the spec tolerance. A binding whose toolchain is missing must be named with its reason, not pass silently.
2. D7.6: the gate result is not stored in a file. The factory gate run on the head closes it.
