"""Replay native fixture rows through the public Python functions with equal bits."""

import os
import struct
from collections import Counter
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from test_general import flatten

# isort: split

import pyrmathenergybasic as energy


def scalar_args(values: list[float]) -> tuple:
    """Keep scalar arguments in their native order."""
    return tuple(values)


def network_args(values: list[float]) -> tuple:
    """Build the network before the remaining scalar arguments."""
    return (energy.TwoNode(*values[:5]), *values[5:])


def step_args(values: list[float]) -> tuple:
    """Build the network and the ordered air/mass state pair."""
    return (energy.TwoNode(*values[:5]), values[5], tuple(values[6:8]), *values[8:])


def fit_args(values: list[float]) -> tuple:
    """Separate the two lists using their independent lengths."""
    dp_len, q_len = map(int, values[:2])
    assert len(values) == 2 + dp_len + q_len
    return (values[2 : 2 + dp_len], values[2 + dp_len :])


def hourly_args(values: list[float]) -> tuple:
    """Move the temperature list before the base."""
    return (values[1:], values[0])


def sum_args(values: list[float]) -> tuple:
    """Build day pairs and preserve the two integer selector codes."""
    assert len(values[3:]) % 2 == 0
    days = list(zip(values[3::2], values[4::2], strict=True))
    return (days, values[0], int(values[1]), int(values[2]))


# Each entry identifies the public f64 function and its argument decoder; the f32 twin
# is selected by the same function's name, rather than calling an internal dispatcher.
FUNCTIONS: dict[str, tuple[Callable[..., Any], Callable[[list[float]], tuple]]] = {
    "hdd_mean": (energy.hdd_mean, scalar_args),
    "cdd_mean": (energy.cdd_mean, scalar_args),
    "hdd_met_office": (energy.hdd_met_office, scalar_args),
    "cdd_met_office": (energy.cdd_met_office, scalar_args),
    "hdd_single_sine": (energy.hdd_single_sine, scalar_args),
    "cdd_single_sine": (energy.cdd_single_sine, scalar_args),
    "hdd_double_sine": (energy.hdd_double_sine, scalar_args),
    "cdd_double_sine": (energy.cdd_double_sine, scalar_args),
    "cdd_single_sine_horizontal": (energy.cdd_single_sine_horizontal, scalar_args),
    "cdd_single_sine_vertical": (energy.cdd_single_sine_vertical, scalar_args),
    "cdd_double_sine_horizontal": (energy.cdd_double_sine_horizontal, scalar_args),
    "cdd_double_sine_vertical": (energy.cdd_double_sine_vertical, scalar_args),
    "hdd_monthly_erbs": (energy.hdd_monthly_erbs, scalar_args),
    "cdd_monthly_erbs": (energy.cdd_monthly_erbs, scalar_args),
    "balance_point": (energy.balance_point, scalar_args),
    "degree_day_energy": (energy.degree_day_energy, scalar_args),
    "ua_from_energy": (energy.ua_from_energy, scalar_args),
    "rc1_time_constant": (energy.rc1_time_constant, scalar_args),
    "rc1_steady": (energy.rc1_steady, scalar_args),
    "rc1_step": (energy.rc1_step, scalar_args),
    "rc1_heat_for_setpoint": (energy.rc1_heat_for_setpoint, scalar_args),
    "sherman_grimsrud_flow": (energy.sherman_grimsrud_flow, scalar_args),
    "enhanced_flow": (energy.enhanced_flow, scalar_args),
    "air_changes_per_hour": (energy.air_changes_per_hour, scalar_args),
    "stack_pressure": (energy.stack_pressure, scalar_args),
    "wind_pressure": (energy.wind_pressure, scalar_args),
    "power_law_flow": (energy.power_law_flow, scalar_args),
    "leakage_area": (energy.leakage_area, scalar_args),
    "superpose_flows": (energy.superpose_flows, scalar_args),
    "two_node_steady": (energy.two_node_steady, network_args),
    "two_node_time_constants": (energy.two_node_time_constants, network_args),
    "two_node_step": (energy.two_node_step, step_args),
    "power_law_fit": (energy.power_law_fit, fit_args),
    "hdd_hourly": (energy.hdd_hourly, hourly_args),
    "cdd_hourly": (energy.cdd_hourly, hourly_args),
    "degree_day_sum": (energy.degree_day_sum, sum_args),
}


# These native catalog functions have not yet been added to the Python public API.
# Keep the original Python replay exhaustive while validating the expanded stream.
EXTRA_FUNCTIONS = {
    "iso13790_5r1c_step_cn",
    "iso13790_5r1c_step_exact",
    "iso13790_5r1c_demand_cn",
    "iso13790_gain_split",
    "rc_network_steady",
    "rc_network_time_constants",
    "rc_network_step_exact",
    "rc_network_step_cn",
    "wind_speed_power_law",
    "ach_from_constant_injection",
    "two_node_simulate",
    "stack_flows",
    "hdd_double_triangle",
    "hdd_monthly_hitchin",
    "neutral_level",
    "wind_speed_site",
    "rc1_simulate",
    "degree_day_regression",
    "ach_from_decay_series",
    "cdd_monthly_hitchin",
    "cdd_double_triangle",
    "wind_speed_log_law",
    "cdd_single_triangle",
    "temperature_bins",
    "wind_pressure_at_height",
    "variable_base_fit",
    "bin_energy",
    "ach_from_decay",
    "hdd_single_triangle",
    "degree_days_from_bins",
    "degree_days_hitchin_months",
    "rc1_heat_for_setpoints",
}


def fixture_lines() -> list[str]:
    """Require the native fixture output provided by the Python gate step."""
    path = os.environ.get("RICEMATH_ENERGY_BASIC_RESULTS")
    assert path, "RICEMATH_ENERGY_BASIC_RESULTS must name the native fixture results"
    return Path(path).read_text(encoding="utf-8").splitlines()


def replay_row(line: str) -> str | None:
    """Compare one R line; return a diagnostic on mismatch for replay and thread tests."""
    marker, precision, name, row_id, arguments, status, expected_bits, field = line.split("\t")
    assert marker == "R"
    assert precision in {"f64", "f32"}
    # Later catalog entries have no Python public binding yet; Perl and wasm replay them.
    if name not in FUNCTIONS:
        assert name in EXTRA_FUNCTIONS, f"unknown native fixture function {name}"
        return None
    function, decoder = FUNCTIONS[name]
    if precision == "f32":
        function = getattr(energy, name + "_f32")
    values = [
        struct.unpack("<d", int(word, 16).to_bytes(8, "little"))[0]
        for word in arguments.split(",")
        if word
    ]
    try:
        result = function(*decoder(values))
    except energy.EnergyBasicError as error:
        actual = (error.code, "-", error.name or "-")
    else:
        bits = ",".join(
            f"{int.from_bytes(struct.pack('<d', v), 'little'):016x}" for v in flatten(result)
        )
        actual = (0, bits, "-")
    expected = (int(status), expected_bits, field)
    if actual != expected:
        return f"{precision} {name} {row_id}: expected {expected}; got {actual}"
    return None


def test_fixture_rows_replay() -> None:
    """Given native rows, when Python replays both precisions, then bits and errors match."""
    differences = [
        difference
        for line in fixture_lines()
        if line.startswith("R\t")
        if (difference := replay_row(line)) is not None
    ]
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given native output, when counted, then all Python decoders and 13676 rows are covered."""
    lines = fixture_lines()
    assert lines, "native fixture output must not be empty"
    assert lines[-1].startswith("END "), "END must be last"
    assert sum(line.startswith("END ") for line in lines) == 1
    end = int(lines[-1].removeprefix("END "))
    rows = [line.split("\t") for line in lines[:-1]]
    assert all(len(row) == 8 and row[0] == "R" for row in rows)
    assert len(rows) == end == 13676
    assert len(FUNCTIONS) == 36
    assert {row[2] for row in rows} == set(FUNCTIONS) | EXTRA_FUNCTIONS
    assert Counter(row[1] for row in rows) == {"f64": 6842, "f32": 6834}
    for precision in ("f64", "f32"):
        assert {row[2] for row in rows if row[1] == precision} == set(FUNCTIONS) | EXTRA_FUNCTIONS


def test_missing_results_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when rows are requested, then fail and name it."""
    monkeypatch.delenv("RICEMATH_ENERGY_BASIC_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_ENERGY_BASIC_RESULTS"):
        fixture_lines()


@pytest.mark.parametrize("precision", ["f64", "f32"])
@pytest.mark.parametrize("column", ["bits", "code", "field"])
def test_replay_detects_differences(precision: str, column: str) -> None:
    """Given altered expected bits or errors, when replayed, then identify the row."""
    rows = [line.split("\t") for line in fixture_lines() if line.startswith("R\t")]
    row = next(row for row in rows if row[1] == precision and (row[5] == "0") == (column == "bits"))
    if column == "bits":
        words = row[6].split(",")
        words[0] = f"{int(words[0], 16) ^ 1:016x}"
        row[6] = ",".join(words)
    elif column == "code":
        row[5] = str(int(row[5]) + 256)
    else:
        row[7] += "_changed"
    difference = replay_row("\t".join(row))
    assert difference is not None
    assert difference.startswith(f"{precision} {row[2]} {row[3]}:")
