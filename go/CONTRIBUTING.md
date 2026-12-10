# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from spec/ in the repository. A change starts there.

## Test

In go/, run `go test ./...`. In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml). Both formatter lists must be empty.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-energy-basic/issues.
