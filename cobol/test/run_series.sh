#!/usr/bin/env bash
# Builds the COBOL series test with cobc (GnuCOBOL 3 or later) and replays the series reference files.
# Run from the repository root, after: cargo build --release -p ricemath-energy-basic-capi
set -euo pipefail
out=${1:-target/cobol}
mkdir -p "$out"
lib=target/release/libricemath_energy_basic_capi.a
cobc -x -static -I cobol/copy cobol/test/series.cob "$lib" -ldl -lpthread -lm -o "$out/series"
cobc -x -static -I cobol/copy cobol/test/neutral.cob "$lib" -ldl -lpthread -lm -o "$out/neutral"
"$out/neutral" tests/data/neutral_level.tsv
for file in bins tracer_gas variable_base; do
  "$out/series" "tests/data/$file.tsv"
done
