# Assistant descriptions, executable examples, search questions and the installed resource.
ASSISTANT_ROOT="$PWD"
step "Assistant catalogue: examples, search and negative checks"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" \
    python3 tools/check_assistant.py pyrmathenergybasic --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" \
    python3 tools/check_assistant.py pyrmathenergybasic
RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" \
    node --test tests/assistant.mjs
if [ -x target/wheel-venv/bin/python ]; then
    step "Assistant catalogue: installed wheel resource"
    (cd target/wheel-run && env -u PYTHONPATH -u RICEMATH_ENERGY_BASIC_LIB \
        "$ASSISTANT_ROOT/target/wheel-venv/bin/python" -c '
from importlib.resources import files
from pathlib import Path
import sys
assert files("pyrmathenergybasic").joinpath("assistant.json").read_bytes() == Path(sys.argv[1]).read_bytes()
' "$ASSISTANT_ROOT/docs/assistant/functions.json")
    env -u PYTHONPATH -u RICEMATH_ENERGY_BASIC_LIB \
        "$ASSISTANT_ROOT/target/wheel-venv/bin/python" tools/check_assistant.py pyrmathenergybasic --self-test
    env -u PYTHONPATH -u RICEMATH_ENERGY_BASIC_LIB \
        "$ASSISTANT_ROOT/target/wheel-venv/bin/python" tools/check_assistant.py pyrmathenergybasic
fi
