Plan: port src/uncertain.rs and src/propagate.rs to go/uncertain.go (stdlib only): Measured, Warning, Result, typed errors, Cholesky variance, ranges, seams.
Tests in go/uncertain_test.go (Go tests; this project has no pytest), one test per scenario of the task.
Plain functions and go/cgo stay unchanged.
- 1: read Rust sources; wrote go/uncertain.go and go/uncertain_test.go.
- 2: go test ./... in go/ passes. golangci-lint was refused (permission), so it was not run. Committing.
