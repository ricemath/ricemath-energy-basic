#!/usr/bin/env bash
# Build, test and run the Swift package over the C library. Skipped only when swift is missing.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-energy-basic-capi
LIB="$PWD/target/release"
test -f "$LIB/libricemath_energy_basic_capi.so"

mkdir -p target/swift
cargo run --offline --locked --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/swift/reference.tsv
test -s target/swift/reference.tsv

LINK=(-Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")
WARN=(-Xswiftc -warnings-as-errors)

swift build -c release --package-path swift --scratch-path "$PWD/target/swift" "${WARN[@]}" "${LINK[@]}"
RICEMATH_REPLAY_DATA="$PWD/target/swift/reference.tsv" \
  swift test -c release --package-path swift --scratch-path "$PWD/target/swift" "${WARN[@]}" "${LINK[@]}" 2>&1 \
  | tee target/swift/test.log
count=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with 0 failures.*/\1/p' target/swift/test.log | tail -1)
if [ -z "$count" ] || [ "$count" -eq 0 ]; then
  echo "Swift: no XCTest test ran"
  exit 1
fi
if grep -q "skipped" target/swift/test.log; then
  echo "Swift: a test was skipped"
  exit 1
fi

# The example: its output must equal the output block of the page.
swift build -c release --package-path swift --scratch-path "$PWD/target/swift" "${WARN[@]}" "${LINK[@]}" --product RiceMathEnergyBasicExample
python3 -I swift/check_example.py
echo "Swift: $count tests, the example matches the page"
