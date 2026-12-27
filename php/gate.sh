#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, tests and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'PHP: extension_loaded("ffi") is false; the FFI extension is needed'; exit 1; }

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-energy-basic-capi
LIB="$PWD/target/release/libricemath_energy_basic_capi.so"
[ -f "$LIB" ] || { echo "PHP: $LIB was not built"; exit 1; }

echo "PHP: replay data (the data of the Java replay step)"
mkdir -p target/php
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/php/reference.tsv

echo "PHP: syntax"
find php -name '*.php' | sort | while read -r file; do php -l "$file" >/dev/null || exit 1; done

echo "PHP: tests"
export RICEMATH_ENERGY_BASIC_LIB="$LIB"
for test in coverage errors loader page; do
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
php -d ffi.enable=1 -d error_reporting=-1 php/tests/replay.php target/php/reference.tsv tests/data/uncertain_reference.tsv
echo "PHP: ok"
