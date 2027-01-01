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
cobc -x -Wall -static -I cobol/copy cobol/test/funcs.cob "$lib" -ldl -lpthread -lm -o "$out/funcs"
"$out/funcs" net tests/data/rc_network.tsv
"$out/funcs" iso tests/data/iso13790.tsv
"$out/funcs" rc1 tests/data/rc1_series.tsv
"$out/funcs" rc2 tests/data/rc2_series.tsv
"$out/funcs" hitchin tests/data/hitchin.tsv
cobc -x -Wall -static -I cobol/copy cobol/test/whole.cob "$lib" -ldl -lpthread -lm -o "$out/whole"
"$out/whole" tests/data/whole_task.tsv
