"""Names that vulture reports as unused but that a runtime reads.

Dataclass fields and enum members are public API. `argtypes` and `restype` are read by ctypes.
The `_f32` functions are exported through `globals()` in `pyrmenergybasic/__init__.py`.
`has_ext_modules` is a setuptools Distribution override that bdist_wheel calls.
"""

from typing import Any


def names_read_at_run_time(item: Any) -> tuple[object, ...]:  # noqa: ANN401 - vulture only reads the attribute names
    """Return every attribute that vulture cannot see read; never called at run time."""
    return (
        item.c_air,
        item.c_mass,
        item.g_air_out,
        item.g_air_mass,
        item.g_mass_out,
        item.COOLING,
        item.MEAN,
        item.MET_OFFICE,
        item.two_node_steady_f32,
        item.two_node_time_constants_f32,
        item.power_law_fit_f32,
        item.hdd_hourly_f32,
        item.cdd_hourly_f32,
        item.degree_day_sum_f32,
        item.argtypes,
        item.restype,
        item.has_ext_modules,
        names_read_at_run_time,
    )
