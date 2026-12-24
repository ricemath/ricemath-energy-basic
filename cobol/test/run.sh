#!/usr/bin/env bash
# Builds the COBOL test and the example with cobc (GnuCOBOL 3 or later) and runs them.
# Run from the repository root, after: cargo build --release -p ricemath-energy-basic-capi
set -euo pipefail
out=${1:-target/cobol}
mkdir -p "$out"
lib=target/release/libricemath_energy_basic_capi.a
cobc -x -static -I cobol/copy -I cobol/test cobol/test/check.cob "$lib" -ldl -lpthread -lm -o "$out/check"
cobc -x -static -I cobol/copy cobol/example/example.cob "$lib" -ldl -lpthread -lm -o "$out/example"
cobc -x -static -I cobol/copy -I cobol/test cobol/test/uncertain.cob "$lib" -ldl -lpthread -lm -o "$out/uncertain"
cobc -x -static -I cobol/copy cobol/example/uncertain.cob "$lib" -ldl -lpthread -lm -o "$out/uncertain_example"
"$out/uncertain" tests/data/uncertain_reference.tsv
"$out/uncertain_example" | tee "$out/uncertain_example.out"
diff -u cobol/example/uncertain_expected.txt "$out/uncertain_example.out"
"$out/check" tests/fixtures/values.tsv
"$out/example" | tee "$out/example.out"
diff -u cobol/example/expected.txt "$out/example.out"
