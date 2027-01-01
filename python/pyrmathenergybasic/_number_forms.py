"""Select scalar number forms without importing an optional numeric package."""

import ctypes as ct
import sys
from collections.abc import Callable, Iterator, Sequence
from dataclasses import fields, is_dataclass
from fractions import Fraction
from functools import wraps
from inspect import Parameter, Signature
from inspect import signature as inspect_signature
from operator import attrgetter

from . import _native
from ._forms_generated import FORMS


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _float32(value: object) -> bool:
    """Recognize the already imported numpy scalar type without importing numpy."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: object) -> object:
    """Refuse an integer or fraction that binary64 cannot represent exactly."""
    if isinstance(value, int):
        rounded = float(value)
        if Fraction(rounded) != value:
            message = "the exact input cannot be represented by a float"
            raise ValueError(message)
        return rounded
    return float(value) if isinstance(value, Fraction) else value


def _ratio(value: int | Fraction) -> _Ratio:
    """Copy a checked fraction into the signed 64-bit C representation."""
    exact = Fraction(value)
    if not (-(2**63) <= exact.numerator < 2**63 and 0 < exact.denominator < 2**63):
        message = "ratio numerator or denominator exceeds the signed 64-bit range"
        raise OverflowError(message)
    return _Ratio(exact.numerator, exact.denominator)


def _exact_call(name: str, values: tuple, kind: str, namespace: dict) -> float | Fraction:
    """Call the generated C ratio form and translate its error into the active backend."""
    output = _Ratio() if kind == "exact" else ct.c_double()
    function = getattr(_native.LIB, "rm_energybasic_" + name + "_ratio")
    function.argtypes = [_Ratio] * len(values) + [
        ct.POINTER(type(output)),
        ct.POINTER(_native.ErrorDetail),
    ]
    function.restype = ct.c_int32
    detail = _native.ErrorDetail()
    code = function(*map(_ratio, values), ct.byref(output), ct.byref(detail))
    try:
        _native.check(code, detail)
    except _native.EnergyBasicError as error:
        cls = namespace[type(error).__name__]
        if cls is type(error):
            raise
        translated = cls(str(error))
        translated.__dict__.update(error.__dict__)
        raise translated from None
    return Fraction(output.num, output.den) if isinstance(output, _Ratio) else output.value


def _wrap(name: str, namespace: dict) -> Callable:
    """Build one wrapper, retaining its public name, signature and plain backend."""
    parameters, kind, _ = FORMS[name]
    plain, single = namespace[name], namespace[name + "_f32"]
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in parameters.split()
        ],
        return_annotation=float,
    )

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = tuple(bound.arguments[p] for p in parameters.split())
        if any(isinstance(v, bool) for v in values):
            message = "bool is not a real-number input"
            raise TypeError(message)
        if all(_float32(v) for v in values):
            return single(*values)
        if all(isinstance(v, (int, Fraction)) for v in values):
            if kind != "exact":
                for value in values:
                    _checked_float(value)
            return _exact_call(name, values, kind, namespace)
        return plain(*(_checked_float(v) for v in values))

    call.__dict__["__signature__"] = signature
    call.__annotations__ = dict.fromkeys(parameters.split(), float) | {"return": float}
    return call


def _record_values(value: object) -> Iterator[object]:
    """Visit the fields of a bound record, or the value itself for other inputs."""
    if is_dataclass(value) and not isinstance(value, type):
        for field in fields(value):
            yield getattr(value, field.name)
    elif type(value).__name__ in _RECORD_FIELDS:
        for name in _RECORD_FIELDS[type(value).__name__]:
            yield getattr(value, name)
    else:
        yield value


def _leaves(value: object) -> Iterator[object]:
    """Visit numeric fields and elements of the structures the binding already accepts."""
    if isinstance(value, getattr(sys.modules.get("numpy"), "ndarray", ())):
        yield from attrgetter("flat")(value)
    elif isinstance(value, memoryview):
        yield from value
    else:
        for item in _record_values(value):
            if isinstance(item, Sequence) and not isinstance(item, (str, bytes)):
                for element in item:
                    yield from _leaves(element)
            elif item is value:
                yield item
            else:
                yield from _leaves(item)


_RECORD_FIELDS = {
    "TwoNode": ["c_air", "c_mass", "g_air_out", "g_air_mass", "g_mass_out"],
    "FiveRoneC": ["h_ve", "h_is", "h_w", "h_ms", "h_em", "c_m"],
    "FiveRoneCInput": ["t_sup", "t_ext", "phi_air", "phi_surface", "phi_mass"],
    "RcNetwork": ["capacitance", "g_out", "g"],
}


def _guard(name: str, namespace: dict) -> Callable:
    """Validate other existing forms and select f32 for structured real inputs."""
    plain = namespace[name]
    signature = inspect_signature(plain)
    single = namespace.get(name + "_f32")

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = tuple(
            leaf
            for key, value in bound.arguments.items()
            if key not in ("kind", "method", "leap_year")
            for leaf in _leaves(value)
        )
        for value in values:
            if isinstance(value, bool):
                message = "bool is not a real-number input"
                raise TypeError(message)
            _checked_float(value)
        target = single if single is not None and values and all(map(_float32, values)) else plain
        return target(*args, **kwargs)

    call.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    call.__annotations__["return"] = signature.return_annotation
    return call


def _install(namespace: dict) -> None:
    """Install catalog-generated forms while retaining existing public exports."""
    for name in namespace["__all__"]:
        if callable(namespace[name]) and (name.endswith("_f32") or name + "_f32" in namespace):
            namespace[name] = _wrap(name, namespace) if name in FORMS else _guard(name, namespace)
