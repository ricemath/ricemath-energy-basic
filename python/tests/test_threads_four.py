"""Check four threads against one thread, and that the import keeps the GIL state."""

import importlib
import multiprocessing
import struct
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

from test_replay import FUNCTIONS, fixture_lines
from test_threads import call_result

# isort: split

import pyrmathenergybasic as energy


def replay_calls() -> list[tuple]:
    """Return the (function, arguments) pair of each replay row that has a public function."""
    calls = []
    for line in fixture_lines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, _, arguments, *_ = line.split("\t")
        if name not in FUNCTIONS:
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
    return calls


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    calls = replay_calls()
    assert calls
    serial = [call_result(call) for call in calls]
    barrier = Barrier(4)

    def run_all(_: int) -> list[tuple]:
        barrier.wait(timeout=10)
        return [call_result(call) for call in calls]

    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(run_all, range(4)))
    assert results == [serial] * 4


def import_in_new_process() -> None:
    """Import the package in a new process and check the GIL state before and after."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    importlib.import_module("pyrmathenergybasic")
    if check is not None and before is False:
        assert check() is False


def test_import_keeps_the_gil_state_off() -> None:
    """Given the GIL is off before the import, when the package is imported, then it stays off."""
    process = multiprocessing.get_context("spawn").Process(target=import_in_new_process)
    process.start()
    process.join(timeout=60)
    assert process.exitcode == 0
