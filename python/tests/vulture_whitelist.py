"""Names that vulture reports as unused but that a runtime reads.

Dataclass fields and enum members are public API. `argtypes` and `restype` are read by ctypes.
The `_f32` functions are exported through `globals()` in `pyrmathenergybasic/__init__.py`.
`has_ext_modules` is a setuptools Distribution override that bdist_wheel calls.
"""

from setuptools.dist import Distribution

from pyrmathenergybasic import _general, _native


def names_read_at_run_time(node: _general.TwoNode) -> tuple[object, ...]:
    """Return every name that vulture cannot see read; vulture reads this file, nothing calls it."""
    function = _native.LIB.rm_energybasic_version
    return (
        node.c_air,
        node.c_mass,
        node.g_air_out,
        node.g_air_mass,
        node.g_mass_out,
        _general.DegreeDayKind.COOLING,
        _general.DailyMethod.MEAN,
        _general.DailyMethod.MET_OFFICE,
        _general.two_node_steady_f32,
        _general.two_node_time_constants_f32,
        _general.power_law_fit_f32,
        _general.hdd_hourly_f32,
        _general.cdd_hourly_f32,
        _general.degree_day_sum_f32,
        function.argtypes,
        function.restype,
        Distribution.has_ext_modules,
        names_read_at_run_time,
    )
