#!/usr/bin/env bash
# Builds the COBOL test and the example with cobc (GnuCOBOL 3 or later) and runs them.
# Run from the repository root, after: cargo build --release -p ricemath-energy-basic-capi
set -euo pipefail
out=${1:-target/cobol}
mkdir -p "$out"
lib=target/release/libricemath_energy_basic_capi.a
cobc -x -static -I cobol/copy -I cobol/test cobol/test/check.cob "$lib" -ldl -lpthread -lm -o "$out/check"
cobc -x -static -I cobol/copy cobol/example/example.cob "$lib" -ldl -lpthread -lm -o "$out/example"
"$out/check" tests/fixtures/values.tsv
"$out/example" | tee "$out/example.out"
diff -u cobol/example/expected.txt "$out/example.out"
