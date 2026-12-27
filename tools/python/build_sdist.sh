#!/usr/bin/env bash
# Build the Python source package: tools/python/build_sdist.sh <output folder>
# The licence copies in python/ are put aside while it runs: the package already takes the three
# licence files from the repository root, and a second copy makes maturin stop.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
ASIDE="$(mktemp -d)"
restore() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -e "$ASIDE/$name" ]; then mv "$ASIDE/$name" "$ROOT/python/$name"; fi
  done
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$ROOT/python/$name" ]; then mv "$ROOT/python/$name" "$ASIDE/$name"; fi
done
cd "$ROOT/python"
if python3 -c 'import maturin' 2>/dev/null; then
  python3 -m maturin sdist --out "$OUT"
else
  maturin sdist --out "$OUT"
fi
