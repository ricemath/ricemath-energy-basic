"""Native ABI declarations, library loading, and caller-owned error details."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or checkout native library could not be found."""


class ErrorDetail(ct.Structure):
    """Caller-owned error detail, matching the nine C fields."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


def load() -> ct.CDLL:
    """Load an explicit environment path or the checkout release library."""
    filename = {
        "darwin": "libricemath_energy_basic_capi.dylib",
        "win32": "ricemath_energy_basic_capi.dll",
    }.get(sys.platform, "libricemath_energy_basic_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    configured = os.environ.get("RICEMATH_ENERGY_BASIC_LIB")
    selected = Path(configured) if configured is not None else default
    if not selected.is_file():
        message = (
            f"Native library missing: RICEMATH_ENERGY_BASIC_LIB={configured!r}; default={default}"
        )
        raise LibraryNotFoundError(message)
    return ct.CDLL(str(selected.resolve()))


LIB = load()
STRUCTS = {}
for _suffix, _real in [("", ct.c_double), ("_f32", ct.c_float)]:
    for _name, _fields in [
        ("two_node", "c_air c_mass g_air_out g_air_mass g_mass_out"),
        ("fit_result", "c n r_squared"),
    ]:
        STRUCTS[_name + _suffix] = type(
            _name + _suffix,
            (ct.Structure,),
            {"_fields_": [(field, _real) for field in _fields.split()]},
        )

# r: real, p: real pointer, z: size_t, i: int32, n/f: network/fit pointer.
PROTOTYPES = [
    ("two_node_steady", "nrrrp"),
    ("two_node_time_constants", "np"),
    ("two_node_step", "nrprrrp"),
    ("power_law_fit", "pzpzf"),
    ("hdd_hourly", "pzrp"),
    ("cdd_hourly", "pzrp"),
    ("degree_day_sum", "pzriip"),
    ("hdd_mean", "rrrp"),
    ("cdd_mean", "rrrp"),
    ("hdd_met_office", "rrrp"),
    ("cdd_met_office", "rrrp"),
    ("hdd_single_sine", "rrrp"),
    ("cdd_single_sine", "rrrp"),
    ("hdd_double_sine", "rrrrp"),
    ("cdd_double_sine", "rrrrp"),
    ("cdd_single_sine_horizontal", "rrrrp"),
    ("cdd_single_sine_vertical", "rrrrp"),
    ("cdd_double_sine_horizontal", "rrrrrp"),
    ("cdd_double_sine_vertical", "rrrrrp"),
    ("hdd_monthly_erbs", "rrrrp"),
    ("cdd_monthly_erbs", "rrrrp"),
    ("balance_point", "rrrp"),
    ("degree_day_energy", "rrrp"),
    ("ua_from_energy", "rrrp"),
    ("rc1_time_constant", "rrp"),
    ("rc1_steady", "rrrp"),
    ("rc1_step", "rrrrrrp"),
    ("rc1_heat_for_setpoint", "rrrrrrp"),
    ("sherman_grimsrud_flow", "rrrrrp"),
    ("enhanced_flow", "rrrrrrrp"),
    ("air_changes_per_hour", "rrp"),
    ("stack_pressure", "rrrrrp"),
    ("wind_pressure", "rrrp"),
    ("power_law_flow", "rrrp"),
    ("leakage_area", "rrrrrp"),
    ("superpose_flows", "rrrrp"),
]
for _suffix, _real in [("", ct.c_double), ("_f32", ct.c_float)]:
    _types = {
        "r": _real,
        "p": ct.POINTER(_real),
        "z": ct.c_size_t,
        "i": ct.c_int32,
        "n": ct.POINTER(STRUCTS["two_node" + _suffix]),
        "f": ct.POINTER(STRUCTS["fit_result" + _suffix]),
    }
    for _name, _parameters in PROTOTYPES:
        _function = getattr(LIB, "rm_energybasic_" + _name + _suffix)
        _function.argtypes = [_types[key] for key in _parameters] + [ct.POINTER(ErrorDetail)]
        _function.restype = ct.c_int32
for _name, _arguments, _result in [
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
]:
    _function = getattr(LIB, "rm_energybasic_" + _name)
    _function.argtypes, _function.restype = _arguments, _result


class EnergyBasicError(Exception):
    """Native failure with status, argument position, field, and reason."""

    def __init__(self, code: int, detail: ErrorDetail) -> None:
        """Copy the caller-owned detail into this exception."""
        self.code = code
        self.status = LIB.rm_energybasic_error_kind(code)
        self.status_name = LIB.rm_energybasic_error_kind_name(code).decode()
        self.position = (code >> 8) - 1 if code >= 256 else None
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        super().__init__(f"{self.status_name}: {self.name}: {self.reason}")


class InvalidInputError(EnergyBasicError, ValueError):
    """A native input check failed."""


class NoValueError(EnergyBasicError, ArithmeticError):
    """No result exists for these inputs."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise a typed exception for a nonzero native return code."""
    if code:
        error = {1: InvalidInputError, 2: NoValueError}.get(code & 255, EnergyBasicError)
        raise error(code, detail)
