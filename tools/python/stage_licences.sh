#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$ROOT_DIR/$name" ]]; then
    printf 'stage_licences: missing repository root file: %s\n' "$name" >&2
    exit 1
  fi
done
cp "$ROOT_DIR/LICENSE-MIT" "$ROOT_DIR/LICENSE-APACHE" "$ROOT_DIR/NOTICE" "$ROOT_DIR/python/"
