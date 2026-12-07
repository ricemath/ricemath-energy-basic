#!/usr/bin/env bash
# Build the WebAssembly module and copy it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_energy_basic_wasm.wasm" "$here/js/energy-basic.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$here/js/$file"
done
echo "build-npm: wasm/js/energy-basic.wasm and licence files are ready"
