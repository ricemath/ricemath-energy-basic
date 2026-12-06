"""Check concurrent public calls and error codes without stored native state."""

import ctypes as ct
import struct
from concurrent.futures import Future, ThreadPoolExecutor
from threading import Barrier
from time import monotonic
from typing import Any

import pytest
from test_replay import EXTRA_FUNCTIONS, FUNCTIONS, fixture_lines

# isort: split

import ricemath_energy_basic as energy
from ricemath_energy_basic._native import LIB


def call_result(call: tuple) -> tuple:
    """Capture result bits or the exception class, code and input name."""
    function, arguments = call
    try:
        result = function(*arguments)
    except energy.EnergyBasicError as error:
        return (type(error), error.code, error.name)
    if isinstance(result, energy.PowerLawFit):
        result = (result.c, result.n, result.r_squared)
    elif not isinstance(result, tuple):
        result = (result,)
    return tuple(struct.pack("<d", value) for value in result)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits/errors agree."""
    started = monotonic()
    calls: list[tuple[Any, tuple]] = []
    covered = set()
    for line in fixture_lines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, _, arguments, *_ = line.split("\t")
        if name not in FUNCTIONS:
            assert name in EXTRA_FUNCTIONS
            continue
        function, decoder = FUNCTIONS[name]
        if precision == "f32":
            function = getattr(energy, name + "_f32")
        values = [
            struct.unpack("<d", bytes.fromhex(word)[::-1])[0]
            for word in arguments.split(",")
            if word
        ]
        calls.append((function, decoder(values)))
        covered.add((precision, name))
    assert covered == {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    serial = [call_result(call) for call in calls]
    assert any(result[0] is energy.InvalidInputError for result in serial)
    assert any(result[0] is energy.NoValueError for result in serial)
    # The C library has no stored state; each call owns its detail struct.
    # ctypes releases the Python lock during the C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        assert list(pool.map(call_result, calls * 4)) == serial * 4
    assert monotonic() - started < 20


def fail_without_detail(barrier: Barrier) -> int:
    """Return only a raw code from a failing C call with a null detail pointer."""
    out = ct.c_double()
    code = LIB.rm_energybasic_hdd_mean(10, 5, 18, ct.byref(out), None)
    barrier.wait(timeout=5)
    return code


def decode_after_failure(first: Future[int], barrier: Barrier) -> tuple[int, int]:
    """Decode another call's code after making a different kind of failing call."""
    barrier.wait(timeout=5)
    with pytest.raises(energy.NoValueError) as caught:
        energy.power_law_fit([1, 1], [1, 2])
    assert caught.value.status == 2
    code = first.result(timeout=5)
    return LIB.rm_energybasic_error_kind(code), (code >> 8) - 1


def test_error_code_crosses_threads_without_detail() -> None:
    """Given a null detail call, when decoded in another thread, then kind/position persist."""
    barrier = Barrier(2)
    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(fail_without_detail, barrier)
        second = pool.submit(decode_after_failure, first, barrier)
        assert second.result(timeout=10) == (1, 1)
