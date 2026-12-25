#!/usr/bin/env bash
# Install the Python source package with no built C library and replay the fixtures on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
FOLDER="$1"
RESULTS="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
unset RICEMATH_ENERGY_BASIC_LIB PYTHONPATH
WORK="$(mktemp -d)"
ARCHIVE="$(find "$FOLDER" -maxdepth 1 -name '*.tar.gz' | head -n 1)"
[ -n "$ARCHIVE" ] || { echo "sdist_install_check: no .tar.gz in $FOLDER" >&2; exit 1; }
ARCHIVE="$(cd "$(dirname "$ARCHIVE")" && pwd)/$(basename "$ARCHIVE")"
python3 -m venv --system-site-packages "$WORK/venv"
PY="$WORK/venv/bin/python"
if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install -q --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is only a program here: unpack, build the wheel offline and install it.
  mkdir "$WORK/unpacked" "$WORK/wheels"
  tar -xzf "$ARCHIVE" -C "$WORK/unpacked"
  (cd "$WORK"/unpacked/* && maturin build --release --offline -o "$WORK/wheels")
  "$PY" -m pip install -q --no-deps --no-index "$WORK"/wheels/*.whl
fi
SITE="$("$PY" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$SITE/pyrmathenergybasic/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install" >&2
  exit 1
fi
mkdir "$WORK/run"
cd "$WORK/run"
"$PY" -I -c '
import pyrmathenergybasic._native as native
import pyrmathenergybasic._native_pyo3 as module
loaded = getattr(native.LIB, "_name", "")
assert loaded == module.__file__, (loaded, module.__file__)
print("sdist_install_check: ctypes layer loaded", loaded)
'
RICEMATH_ENERGY_BASIC_RESULTS="$RESULTS" PYTHONDONTWRITEBYTECODE=1 \
  "$PY" -m pytest -q -p no:cacheprovider "$ROOT/python/tests/test_replay.py"
echo "sdist_install_check: OK"
