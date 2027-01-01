"""Check that the import of the package does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import agree

PROBE = Path(__file__).with_name("gil_probe.py")
BUILD = "free" if sysconfig.get_config_var("Py_GIL_DISABLED") else "locked"


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is right."""
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    before, after = json.loads(done.stdout)
    assert agree((before, after), BUILD)


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then it is not accepted."""
    assert not agree((False, True), "locked")
    assert not agree((True, False), "locked")
    assert not agree((True, True), "free")
    assert not agree((False, True), "free")
    assert agree((True, True), "locked")
    assert agree((False, False), "free")
