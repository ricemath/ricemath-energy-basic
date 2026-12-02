"""Check daily wrappers against native bits, documented output, and error details."""

import math
from pathlib import Path

import pytest
import ricemath_energy_basic as energy

ROOT = Path(__file__).resolve().parents[2]


def test_documented_output() -> None:
    """Given example inputs, results and the invalid range match the C document."""
    document = (ROOT / "docs/c-api.md").read_text()
    for name, precision in [
        ("hdd_met_office", 17),
        ("hdd_single_sine", 17),
        ("hdd_single_sine_f32", 9),
    ]:
        value = getattr(energy, name)(5.0, 20.0, 15.5)
        assert f"{name} {value:.{precision}g}" in document.splitlines()
    with pytest.raises(energy.InvalidInputError) as caught:
        energy.hdd_mean(10.0, 5.0, 18.0)
    error = caught.value
    assert (error.code, error.status, error.status_name, error.position, error.name) == (
        513,
        1,
        "invalid_input",
        1,
        "t_max",
    )
    assert f"field=t_max reason={error.reason}" in document


@pytest.mark.parametrize(
    "name", [name for name in energy.__all__ if name.startswith(("hdd_", "cdd_"))]
)
@pytest.mark.parametrize("bad", [math.nan, math.inf, -math.inf])
def test_nonfinite(name: str, bad: float) -> None:
    """Given nonfinite inputs, report the first bad parameter with its C position."""
    import inspect

    function = getattr(energy, name)
    parameters = list(inspect.signature(function).parameters)
    values = dict.fromkeys(parameters, 15.0)
    values.update(t_min=5.0, t_max=25.0)
    for position, parameter in enumerate(parameters):
        arguments = values | {parameter: bad}
        with pytest.raises(energy.InvalidInputError) as caught:
            function(**arguments)
        assert caught.value.name == parameter
        assert caught.value.position == position
        assert caught.value.code == 1 + 256 * (position + 1)
        assert "finite" in caught.value.reason
