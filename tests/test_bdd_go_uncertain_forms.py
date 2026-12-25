"""Steps for tests/features/go_uncertain_forms.feature. The steps run the Go tests."""
import pathlib
import subprocess

import pytest

pytest.importorskip("pytest_bdd")
from pytest_bdd import given, parsers, scenarios, then, when  # noqa: E402

scenarios("features/go_uncertain_forms.feature")

GO_DIR = pathlib.Path(__file__).resolve().parent.parent / "go"


@pytest.fixture
def ctx():
    return {}


# One step per Given line: each only records the context; the Go test holds the check.
@given(parsers.re(r"(?P<text>.+)"), target_fixture="given_text")
def _given(text):
    return text


# Runs the named Go tests, one -run pattern joined from every test name in the line.
@when(parsers.re(r"the Go tests? named (?P<names>.+?) runs?"), target_fixture="outcome")
def _when(names):
    tests = [n for n in names.replace(" and ", " ").split() if n.startswith("Test")]
    pattern = "^(" + "|".join(tests) + ")$"
    return subprocess.run(
        ["go", "test", "-run", pattern, "."], cwd=GO_DIR, capture_output=True, text=True, timeout=55
    )


# The Then line holds when the Go run exited 0.
@then(parsers.re(r".+"))
def _then(outcome):
    assert outcome.returncode == 0, outcome.stdout + outcome.stderr
