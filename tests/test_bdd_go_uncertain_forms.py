"""Steps for tests/features/go_uncertain_forms.feature. The steps run the Go tests."""

import os
import pathlib
import subprocess

import pytest

pytest.importorskip("pytest_bdd")
from pytest_bdd import given, parsers, scenarios, then, when  # pyright: ignore[reportMissingImports]

scenarios("features/go_uncertain_forms.feature")

GO_DIR = pathlib.Path(__file__).resolve().parent.parent / "go"


def record_given(text: str) -> str:
    """Record the Given line; the Go test holds the check."""
    return text


def run_go_tests(names: str) -> subprocess.CompletedProcess[str]:
    """Run the named Go tests with one -run pattern."""
    tests = [n for n in names.replace(" and ", " ").split() if n.startswith("Test")]
    pattern = "^(" + "|".join(tests) + ")$"
    env = {**os.environ, "GOFLAGS": f"-run={pattern}"}
    return subprocess.run(
        ["/usr/bin/env", "go", "test", "."],
        cwd=GO_DIR,
        env=env,
        capture_output=True,
        text=True,
        timeout=55,
        check=False,
    )


def check_exit(outcome: subprocess.CompletedProcess[str]) -> None:
    """Assert the Go run exited 0."""
    assert outcome.returncode == 0, outcome.stdout + outcome.stderr


# One step per Given line: each only records the context.
given(parsers.re(r"(?P<text>.+)"), target_fixture="given_text")(record_given)
# Runs the named Go tests, one -run pattern joined from every test name in the line.
STEP = parsers.re(r"the Go tests? named (?P<names>.+?) runs?")
when(STEP, target_fixture="outcome")(run_go_tests)
# The Then line holds when the Go run exited 0.
then(parsers.re(r".+"))(check_exit)
