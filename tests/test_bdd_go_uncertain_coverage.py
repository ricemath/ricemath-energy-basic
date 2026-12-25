"""Steps for tests/features/go_uncertain_coverage.feature. Reads the header and go/ only."""

import pathlib
import re
import tempfile

from pytest_bdd import given, parsers, scenarios, then, when  # pyright: ignore[reportMissingImports]

scenarios("features/go_uncertain_coverage.feature")

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_energybasic_uncertain.h"

# Step functions are registered by decorators; listing them marks them as used.
__all__ = [
    "_gate_runs",
    "_names_entry",
    "_names_removed",
    "_none_missing",
    "_page_shows",
    "_read_gate",
    "_read_page",
    "_run_copy",
    "_run_reasons",
    "_run_repo",
]

# Functions that cannot have a Go form, each with its reason. Empty: none lacks one.
REASONED: dict[str, str] = {}


def header_functions(text: str) -> set[str]:
    """Return base names with a _u or _propagate form; _f32 counts with its f64 form."""
    pattern = r"rm_energybasic_(\w+?)(?:_f32_u|_u|_propagate)\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def camel(name: str) -> str:
    """snake_case to the Go exported name."""
    return "".join(w.capitalize() for w in name.split("_"))


def go_source(directory: pathlib.Path) -> str:
    """All non-test Go source text of a directory."""
    parts = [
        p.read_text()
        for p in sorted(directory.glob("*.go"))
        if not p.name.endswith("_test.go")
    ]
    return "\n".join(parts)


def missing(header: str, source: str, reasoned: dict[str, str]) -> list[str]:
    """Names of functions without both a U and a Propagate form in the source."""
    out = []
    for base in sorted(header_functions(header)):
        if base in reasoned:
            continue
        out.extend(
            f"{base} ({camel(base)}{suffix})"
            for suffix in ("U", "Propagate")
            if not re.search(rf"^func {camel(base)}{suffix}\b", source, re.MULTILINE)
        )
    return out


def bad_reasons(reasoned: dict[str, str]) -> list[str]:
    """Entries whose reason is empty or says the work is not written."""
    bad = []
    for name, why in reasoned.items():
        low = why.strip().lower()
        if len(low) < 15 or "not written" in low or "todo" in low:
            bad.append(name)
    return bad


# One step per Given line: each only records the context.
given(parsers.re(r"(?P<text>.+)"), target_fixture="given_text")(lambda text: text)


@when("the coverage check runs on the repository", target_fixture="outcome")
def _run_repo() -> list[str]:
    """Check the real header and the real go/ directory."""
    header = HEADER.read_text()
    assert len(header_functions(header)) >= 40
    return missing(header, go_source(ROOT / "go"), REASONED)


@when("the coverage check runs on the copy", target_fixture="outcome")
def _run_copy() -> list[str]:
    """Remove BalancePointU from a temporary copy and check the copy."""
    src = go_source(ROOT / "go")
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "balance.go"
        copy.write_text(
            re.sub(r"^func BalancePointU\b", "func Removed", src, flags=re.MULTILINE)
        )
        return missing(HEADER.read_text(), go_source(pathlib.Path(tmp)), REASONED)


@when("the reasoned list is checked", target_fixture="outcome")
def _run_reasons() -> list[str]:
    """Check two bad entries and the real list."""
    assert not bad_reasons(REASONED)
    return bad_reasons({"empty_one": "", "lazy_one": "Not written yet"})


@when("the gate text is read", target_fixture="outcome")
def _read_gate() -> str:
    """Return the text of the gate."""
    return (ROOT / "tools/gate.sh").read_text()


@when("the page is read", target_fixture="outcome")
def _read_page() -> str:
    """Return the text of the user page."""
    return (ROOT / "docs/go.md").read_text()


@then("no function is missing")
def _none_missing(outcome: list[str]) -> None:
    """Assert the missing list is empty."""
    assert not outcome, "no Go uncertainty form for: " + ", ".join(outcome)


@then("the check fails and names the removed function")
def _names_removed(outcome: list[str]) -> None:
    """Assert the removed function is reported."""
    assert any(o.startswith("balance_point (BalancePointU)") for o in outcome), outcome


@then("the check fails and names the entry")
def _names_entry(outcome: list[str]) -> None:
    """Assert both bad entries are reported."""
    assert outcome == ["empty_one", "lazy_one"], outcome


@then("it runs the coverage test under set -e")
def _gate_runs(outcome: str) -> None:
    """Assert the gate calls the test and has set -e."""
    assert "set -euo pipefail" in outcome
    assert re.search(
        r"^python3 .*pytest .*tests/test_bdd_go_uncertain_coverage\.py",
        outcome,
        re.MULTILINE,
    )


@then(
    "it names each function with an uncertainty form and shows a plain and an uncertain call"
)
def _page_shows(outcome: str) -> None:
    """Assert each function and its two forms are on the page, with both example calls."""
    for base in sorted(header_functions(HEADER.read_text())):
        assert f"`{camel(base)}U`" in outcome, base
        assert f"`{camel(base)}Propagate`" in outcome, base
    assert "energybasic.BalancePoint(" in outcome
    assert "energybasic.BalancePointU(" in outcome
