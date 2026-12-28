#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: ERROR: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home="$(dirname "$(readlink -f "$(command -v kotlinc)")")"
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/../lib"

echo "== Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: native library and replay data"
cargo build --release --offline --locked -p ricemath-energy-basic-capi
lib="$PWD/target/release/libricemath_energy_basic_capi.so"
[ -f "$lib" ] || fail "the native library was not built"
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
cargo run --offline --locked --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/kotlin/reference.tsv

echo "== Kotlin: compile"
javac --release 22 -parameters -d target/kotlin/java java/src/main/java/com/ricemath/energybasic/*.java
kotlinc -Werror -jvm-target 22 -java-parameters -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/energybasic/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt
cp="target/kotlin/classes:target/kotlin/java:$stdlib"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib="$lib" -cp "$cp" "$@"; }

echo "== Kotlin: tests"
run TestMainKt coverage
run TestMainKt errors
run TestMainKt replay target/kotlin/reference.tsv
run TestMainKt page

echo "== Kotlin: example of the page"
awk '/^## Complete example/{on=1} on&&/^```kotlin/{in_code=1;next} in_code&&/^```/{exit} in_code{print}' \
  kotlin/README.md > target/kotlin/example/Example.kt
awk '/^## Complete example/{on=1} on&&/^```text/{in_out=1;next} in_out&&/^```/{exit} in_out{print}' \
  kotlin/README.md > target/kotlin/example/expected.txt
[ -s target/kotlin/example/Example.kt ] || fail "the page has no Kotlin example"
[ -s target/kotlin/example/expected.txt ] || fail "the page has no output of the example"
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/classes:target/kotlin/java" \
  -d target/kotlin/example/classes target/kotlin/example/Example.kt
actual="$(java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib="$lib" \
  -cp "target/kotlin/example/classes:$cp" ExampleKt)"
[ "$actual" = "$(cat target/kotlin/example/expected.txt)" ] || fail "the example output differs from the page"
echo "Kotlin gate: ok"
