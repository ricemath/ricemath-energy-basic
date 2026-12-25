"""Native ABI declarations, library loading, and caller-owned error details."""

import ctypes as ct
import importlib.util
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
    """Load the environment path, the wheel library, the checkout library or the pyo3 module file."""
    filename = {
        "darwin": "libricemath_energy_basic_capi.dylib",
        "win32": "ricemath_energy_basic_capi.dll",
    }.get(sys.platform, "libricemath_energy_basic_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    configured = os.environ.get("RICEMATH_ENERGY_BASIC_LIB")
    if configured is not None:
        selected = Path(configured)
    elif bundled.is_file():
        selected = bundled
    else:
        selected = default
    if not selected.is_file():
        # Last place: the pyo3 module file holds the C exports. It is found, not imported.
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
        module_file = Path(spec.origin) if spec is not None and spec.origin else None
        if module_file is not None and module_file.is_file():
            return ct.CDLL(str(module_file.resolve()))
        message = (
            f"Native library missing: RICEMATH_ENERGY_BASIC_LIB={configured!r}; "
            f"wheel={bundled}; default={default}; pyo3 module file={module_file}"
        )
        raise LibraryNotFoundError(message)
    return ct.CDLL(str(selected.resolve()))


LIB = load()
STRUCTS = {}
for _suffix, _real in (("", ct.c_double), ("_f32", ct.c_float)):
    for _name, _fields in (
        ("two_node", "c_air c_mass g_air_out g_air_mass g_mass_out"),
        ("fit_result", "c n r_squared"),
    ):
        STRUCTS[_name + _suffix] = type(
            _name + _suffix,
            (ct.Structure,),
            {"_fields_": [(field, _real) for field in _fields.split()]},
        )

# r: real, p: real pointer, z: size_t, i: int32, n/f: network/fit pointer.
PROTOTYPES = [
    (name, parameters)
    for line in """nrrrp two_node_steady
np two_node_time_constants
nrprrrp two_node_step
pzpzf power_law_fit
pzrp hdd_hourly cdd_hourly
pzriip degree_day_sum
rrrp hdd_mean cdd_mean hdd_met_office cdd_met_office hdd_single_sine cdd_single_sine
rrrp balance_point degree_day_energy ua_from_energy rc1_steady wind_pressure power_law_flow
rrrrp hdd_double_sine cdd_double_sine cdd_single_sine_horizontal cdd_single_sine_vertical
rrrrp hdd_monthly_erbs cdd_monthly_erbs superpose_flows
rrrrrp cdd_double_sine_horizontal cdd_double_sine_vertical
rrrrrp sherman_grimsrud_flow stack_pressure leakage_area
rrp rc1_time_constant air_changes_per_hour
rrrrrrp rc1_step rc1_heat_for_setpoint
rrrrrrrp enhanced_flow""".splitlines()
    for parameters, *names in (line.split(),)
    for name in names
]
for _suffix, _real in (("", ct.c_double), ("_f32", ct.c_float)):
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
for _name, _arguments, _result in (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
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
