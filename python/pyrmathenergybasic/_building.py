"""5R1C model and N-node network wrappers over the C library."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass, fields
from inspect import Parameter, Signature

from ._general import _array, _call
from ._native import LIB, ErrorDetail


@dataclass(frozen=True)
class FiveRoneC:
    """5R1C building: five conductances (W/K), then the mass capacitance (J/K)."""

    h_ve: float
    h_is: float
    h_w: float
    h_ms: float
    h_em: float
    c_m: float


@dataclass(frozen=True)
class FiveRoneCInput:
    """5R1C step inputs: supply and outside temperatures, then three heat flows."""

    t_sup: float
    t_ext: float
    phi_air: float
    phi_surface: float
    phi_mass: float


@dataclass(frozen=True)
class FiveRoneCState:
    """5R1C step result: mass at the end and as a mean, surface and air temperatures."""

    mass_end: float
    mass_mean: float
    surface: float
    air: float


@dataclass(frozen=True)
class RcNetwork:
    """N-node network, N from 1 to 8: capacitances, outside and node-to-node conductances."""

    capacitance: Sequence[float]
    g_out: Sequence[float]
    g: Sequence[Sequence[float]]


def _struct(cls: type, real: type) -> type[ct.Structure]:
    return type(cls.__name__, (ct.Structure,), {"_fields_": [(f.name, real) for f in fields(cls)]})


_STRUCTS = {
    (cls, single): _struct(cls, ct.c_float if single else ct.c_double)
    for cls in (FiveRoneC, FiveRoneCInput, FiveRoneCState)
    for single in (False, True)
}


def _per_node(name: str, values: Sequence[float], n: int) -> list[float]:
    values = list(values)
    if len(values) != n:
        message = f"{name} must have one value per node"
        raise ValueError(message)
    return values


def _five(name: str, a: dict, *, single: bool) -> object:
    real = ct.c_float if single else ct.c_double
    lead = [
        ct.byref(_STRUCTS[FiveRoneC, single](*_read(a["building"], FiveRoneC))),
        real(a["dt"]),
        real(a["mass"]),
        ct.byref(
            _STRUCTS[FiveRoneCInput, single](*_read(a["inputs"], FiveRoneCInput)),
        ),
    ]
    demand = "set_air" in a
    out = real() if demand else _STRUCTS[FiveRoneCState, single]()
    if demand:
        lead.append(real(a["set_air"]))
    _call(name, lambda _r, _suffix: lead, out, single=single)
    if demand:
        return out.value
    return FiveRoneCState(*(getattr(out, f.name) for f in fields(FiveRoneCState)))


def _read(obj: object, cls: type) -> list[float]:
    """Read the fields of any object that has the fields of `cls`."""
    return [getattr(obj, f.name) for f in fields(cls)]


def _split(name: str, a: dict, *, single: bool) -> tuple:
    real = ct.c_float if single else ct.c_double
    out = (real * 3)()
    _call(name, lambda r, _suffix: [r(v) for v in a.values()], out, single=single)
    return tuple(out)


def _network(name: str, a: dict, *, single: bool) -> tuple:
    real = ct.c_float if single else ct.c_double
    net = a["net"]
    capacitance = list(net.capacitance)
    n = len(capacitance)
    g_out = _per_node("g_out", net.g_out, n)
    rows = _per_node("g", net.g, n)
    g = [v for row in rows for v in _per_node("g", row, n)]
    lead = [ct.c_size_t(n), _array(real, capacitance), _array(real, g_out), _array(real, g)]
    for key, value in list(a.items())[1:]:
        if key in ("state", "heat"):
            lead.append(_array(real, _per_node(key, value, n)))
        else:
            lead.append(real(value))
    out = (real * max(n, 1))()
    _call(name, lambda _r, _suffix: lead, out, single=single)
    return tuple(out)


FUNCTIONS = [
    ("iso13790_5r1c_step_cn", "building dt mass inputs", _five, "Return the state after one step."),
    ("iso13790_5r1c_step_exact", "building dt mass inputs", _five, "Return the exact step state."),
    (
        "iso13790_5r1c_demand_cn",
        "building dt mass inputs set_air",
        _five,
        "Return the heat demand.",
    ),
    (
        "iso13790_gain_split",
        "phi_int phi_sol air_fraction a_m a_t h_w h_surface",
        _split,
        "Return the (air, surface, mass) gains.",
    ),
    ("rc_network_steady", "net t_out heat", _network, "Return the steady node temperatures."),
    ("rc_network_time_constants", "net", _network, "Return the time constants, longest first."),
    ("rc_network_step_exact", "net dt state t_out heat", _network, "Return the exact step."),
    ("rc_network_step_cn", "net dt state t_out heat", _network, "Return the Crank-Nicolson step."),
]
_TYPES = {
    "building": FiveRoneC,
    "inputs": FiveRoneCInput,
    "net": RcNetwork,
    "state": Sequence[float],
    "heat": Sequence[float],
}
_RESULTS = {_split: tuple[float, float, float], _network: tuple[float, ...]}


def _declare(name: str, parameters: str, run: Callable, *, single: bool) -> None:
    real = ct.c_float if single else ct.c_double
    pointer = ct.POINTER(real)
    if run is _network:
        types = [ct.c_size_t, pointer, pointer, pointer]
        types += [pointer if p in ("state", "heat") else real for p in parameters.split()[1:]]
        types.append(pointer)
    else:
        structs = {"building": FiveRoneC, "inputs": FiveRoneCInput}
        types = [
            ct.POINTER(_STRUCTS[structs[p], single]) if p in structs else real
            for p in parameters.split()
        ]
        if run is _split or name.startswith("iso13790_5r1c_demand"):
            types.append(pointer)
        else:
            types.append(ct.POINTER(_STRUCTS[FiveRoneCState, single]))
    native = getattr(LIB, "rm_energybasic_" + name)
    native.argtypes, native.restype = [*types, ct.POINTER(ErrorDetail)], ct.c_int32


def make(name: str, parameters: str, run: Callable, doc: str, *, single: bool) -> Callable:
    """Build one public function with positional and keyword argument checking."""
    _declare(name, parameters, run, single=single)
    result = _RESULTS.get(run, float if "demand" in name else FiveRoneCState)
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=_TYPES.get(p, float))
            for p in parameters.split()
        ],
        return_annotation=result,
    )
    base = name.removesuffix("_f32")

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        return run(base, {p: bound.arguments[p] for p in signature.parameters}, single=single)

    call.__name__ = call.__qualname__ = name
    call.__doc__ = doc
    call.__signature__ = signature
    return call


for _name, _parameters, _run, _doc in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = make(
            _name + _suffix, _parameters, _run, _doc, single=bool(_suffix)
        )
