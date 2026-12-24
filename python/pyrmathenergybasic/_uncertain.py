"""Uncertain scalar inputs: the C propagate call, result building and warnings.

Loaded only after the plain call has met a non-number. It does not import pyrmathuncertain:
an input is any object with numeric `nominal` and `std_dev` attributes. An optional
`correlation(other)` method gives the correlation with another input, or None.
"""

import ctypes as ct
import numbers
import warnings
from collections.abc import Callable, Mapping, Sequence
from itertools import chain

from ._native import LIB, ErrorDetail, check


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit or a formula seam."""


def _is_number(x: object) -> bool:
    return isinstance(x, numbers.Real)


def _is_measured(x: object) -> bool:
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def _prototype(name: str, *, single: bool) -> Callable[..., int]:
    base = name.removesuffix("_f32")
    function = getattr(LIB, f"rm_energybasic_{base}_propagate" + ("_f32" if single else ""))
    real = ct.c_float if single else ct.c_double
    pointer = ct.POINTER(real)
    signature = [
        pointer,
        pointer,
        pointer,
        pointer,
        pointer,
        ct.POINTER(ct.c_int32),
        pointer,
        ct.POINTER(ErrorDetail),
    ]
    for attribute, value in (("argtypes", signature), ("restype", ct.c_int32)):
        setattr(function, attribute, value)
    return function


def _read(names: Sequence[str], values: Sequence[object]) -> tuple[list, list, list]:
    """Return nominal values, deviations and the uncertain flags; raise TypeError by input."""
    nominal, deviation, uncertain = [], [], []
    for name, x in zip(names, values, strict=True):
        if _is_number(x):
            nominal.append(float(x))  # pyright: ignore[reportArgumentType]
            deviation.append(0.0)
            uncertain.append(False)
            continue
        n, s = x.nominal, x.std_dev  # pyright: ignore[reportAttributeAccessIssue]
        for part, item in (("nominal", n), ("std_dev", s)):
            if not _is_number(item):
                message = f"{name}: {part} must be a real number, not {type(item).__name__}"
                raise TypeError(message)
        nominal.append(float(n))
        deviation.append(float(s))
        uncertain.append(True)
    return nominal, deviation, uncertain


def _correlation(
    names: Sequence[str], values: Sequence[object], uncertain: Sequence[bool]
) -> list[float] | None:
    """Return the row-major matrix, or None when no pair has correlation information."""
    n = len(values)
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    found = False
    for i in range(n):
        for j in range(i + 1, n):
            if not (uncertain[i] and uncertain[j]):
                continue
            if values[i] is values[j]:
                r = 1.0
            else:
                ask = getattr(values[i], "correlation", None)
                r = ask(values[j]) if callable(ask) else None
            if r is None:
                continue
            if not _is_number(r):
                message = f"{names[i]}, {names[j]}: correlation must be a real number"
                raise TypeError(message)
            matrix[i][j] = matrix[j][i] = float(r)  # pyright: ignore[reportArgumentType]
            found = True
    return list(chain.from_iterable(matrix)) if found else None


def reject_batch(names: Sequence[str], values: Sequence[object]) -> None:
    """Raise TypeError for a sequence of uncertain elements given for a scalar input."""
    for name, x in zip(names, values, strict=True):
        if isinstance(x, Sequence) and not isinstance(x, str) and any(map(_is_measured, x)):
            message = f"{name}: uncertain batch elements are not accepted; call once per element"
            raise TypeError(message)


def propagate(
    name: str, names: Sequence[str], arguments: Mapping[str, object], *, single: bool
) -> object | None:
    """Return the uncertain result, or None when no argument is a number or a measurement."""
    values = list(arguments.values())
    reject_batch(names, values)
    if not all(_is_number(x) or _is_measured(x) for x in values):
        return None
    real = ct.c_float if single else ct.c_double
    nominal, deviation, uncertain = _read(names, values)
    if not any(uncertain):
        return None
    n = len(values)
    corr = _correlation(names, values, uncertain)
    out, out_sd, note, grad = real(), real(), ct.c_int32(), (real * n)()
    detail = ErrorDetail()
    code = _prototype(name, single=single)(
        (real * n)(*nominal),
        (real * n)(*deviation),
        None if corr is None else (real * (n * n))(*corr),
        ct.byref(out),
        ct.byref(out_sd),
        ct.byref(note),
        grad,
        ct.byref(detail),
    )
    check(code, detail)
    if note.value & 255 == 1:
        position = (note.value >> 8) - 1
        where = f"input {names[position]}" if 0 <= position < n else "a formula seam"
        text = f"{name}: {where} is near a limit; the result is valid"
        warnings.warn(NearLimitWarning(text), stacklevel=4)
    terms = [grad[i] * (x - x.nominal) for i, x in enumerate(values) if uncertain[i]]  # pyright: ignore[reportAttributeAccessIssue]
    total = terms[0]
    for term in terms[1:]:
        total = total + term
    return out.value + total
