from collections.abc import Sequence
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from typing import Any, Protocol, TypeAlias, overload

__version__: str

class Measurement(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

Uncertain: TypeAlias = Any

class NearLimitWarning(UserWarning): ...

__all__ = [
    "DailyMethod",
    "DegreeDayKind",
    "EnergyBasicError",
    "FiveRoneC",
    "FiveRoneCInput",
    "FiveRoneCState",
    "HeatingDegreeDays",
    "HeatingYear",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "PowerLawFit",
    "RcNetwork",
    "TwoNode",
    "air_changes_per_hour",
    "air_changes_per_hour_f32",
    "balance_point",
    "balance_point_f32",
    "cdd_double_sine",
    "cdd_double_sine_f32",
    "cdd_double_sine_horizontal",
    "cdd_double_sine_horizontal_f32",
    "cdd_double_sine_vertical",
    "cdd_double_sine_vertical_f32",
    "cdd_hourly",
    "cdd_hourly_f32",
    "cdd_mean",
    "cdd_mean_f32",
    "cdd_met_office",
    "cdd_met_office_f32",
    "cdd_monthly_erbs",
    "cdd_monthly_erbs_f32",
    "cdd_single_sine",
    "cdd_single_sine_f32",
    "cdd_single_sine_horizontal",
    "cdd_single_sine_horizontal_f32",
    "cdd_single_sine_vertical",
    "cdd_single_sine_vertical_f32",
    "degree_day_energy",
    "degree_day_energy_f32",
    "degree_day_sum",
    "degree_day_sum_f32",
    "enhanced_flow",
    "enhanced_flow_f32",
    "hdd_double_sine",
    "hdd_double_sine_f32",
    "hdd_hourly",
    "hdd_hourly_f32",
    "hdd_mean",
    "hdd_mean_f32",
    "hdd_met_office",
    "hdd_met_office_f32",
    "hdd_monthly_erbs",
    "hdd_monthly_erbs_f32",
    "hdd_single_sine",
    "hdd_single_sine_f32",
    "heating_energy_from_degree_days",
    "heating_energy_from_degree_days_f32",
    "heating_energy_year",
    "heating_energy_year_f32",
    "iso13790_5r1c_demand_cn",
    "iso13790_5r1c_demand_cn_f32",
    "iso13790_5r1c_step_cn",
    "iso13790_5r1c_step_cn_f32",
    "iso13790_5r1c_step_exact",
    "iso13790_5r1c_step_exact_f32",
    "iso13790_gain_split",
    "iso13790_gain_split_f32",
    "leakage_area",
    "leakage_area_f32",
    "power_law_fit",
    "power_law_fit_f32",
    "power_law_flow",
    "power_law_flow_f32",
    "rc1_heat_for_setpoint",
    "rc1_heat_for_setpoint_f32",
    "rc1_steady",
    "rc1_steady_f32",
    "rc1_step",
    "rc1_step_f32",
    "rc1_time_constant",
    "rc1_time_constant_f32",
    "rc_network_steady",
    "rc_network_steady_f32",
    "rc_network_step_cn",
    "rc_network_step_cn_f32",
    "rc_network_step_exact",
    "rc_network_step_exact_f32",
    "rc_network_time_constants",
    "rc_network_time_constants_f32",
    "sherman_grimsrud_flow",
    "sherman_grimsrud_flow_f32",
    "stack_pressure",
    "stack_pressure_f32",
    "superpose_flows",
    "superpose_flows_f32",
    "two_node_steady",
    "two_node_steady_f32",
    "two_node_step",
    "two_node_step_f32",
    "two_node_time_constants",
    "two_node_time_constants_f32",
    "ua_from_energy",
    "ua_from_energy_f32",
    "wind_pressure",
    "wind_pressure_f32",
]

class LibraryNotFoundError(OSError): ...

class EnergyBasicError(Exception):
    code: int
    status: int
    status_name: str
    position: int | None
    name: str
    reason: str
    def __init__(self, code: int, detail: object) -> None: ...

class InvalidInputError(EnergyBasicError, ValueError): ...
class NoValueError(EnergyBasicError, ArithmeticError): ...

@overload
def hdd_mean(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def hdd_mean(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def hdd_mean_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def hdd_mean_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def cdd_mean(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def cdd_mean(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_mean_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def cdd_mean_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def hdd_met_office(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def hdd_met_office(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def hdd_met_office_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def hdd_met_office_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def cdd_met_office(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def cdd_met_office(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_met_office_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def cdd_met_office_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def hdd_single_sine(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def hdd_single_sine(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def hdd_single_sine_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def hdd_single_sine_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def cdd_single_sine(
    t_min: float | int | Fraction, t_max: float | int | Fraction, base: float | int | Fraction
) -> float: ...
@overload
def cdd_single_sine(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_single_sine_f32(t_min: float, t_max: float, base: float) -> float: ...
@overload
def cdd_single_sine_f32(
    t_min: float | Measurement, t_max: float | Measurement, base: float | Measurement
) -> Uncertain: ...
@overload
def hdd_double_sine(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    t_min_next: float | int | Fraction,
    base: float | int | Fraction,
) -> float: ...
@overload
def hdd_double_sine(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    t_min_next: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def hdd_double_sine_f32(t_min: float, t_max: float, t_min_next: float, base: float) -> float: ...
@overload
def hdd_double_sine_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    t_min_next: float | Measurement,
    base: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    t_min_next: float | int | Fraction,
    base: float | int | Fraction,
) -> float: ...
@overload
def cdd_double_sine(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    t_min_next: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine_f32(t_min: float, t_max: float, t_min_next: float, base: float) -> float: ...
@overload
def cdd_double_sine_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    t_min_next: float | Measurement,
    base: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_single_sine_horizontal(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    base: float | int | Fraction,
    upper: float | int | Fraction,
) -> float: ...
@overload
def cdd_single_sine_horizontal(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    upper: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_single_sine_horizontal_f32(
    t_min: float, t_max: float, base: float, upper: float
) -> float: ...
@overload
def cdd_single_sine_horizontal_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    base: float | Measurement,
    upper: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_single_sine_vertical(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    base: float | int | Fraction,
    upper: float | int | Fraction,
) -> float: ...
@overload
def cdd_single_sine_vertical(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    upper: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_single_sine_vertical_f32(
    t_min: float, t_max: float, base: float, upper: float
) -> float: ...
@overload
def cdd_single_sine_vertical_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    base: float | Measurement,
    upper: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine_horizontal(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    t_min_next: float | int | Fraction,
    base: float | int | Fraction,
    upper: float | int | Fraction,
) -> float: ...
@overload
def cdd_double_sine_horizontal(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    t_min_next: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    upper: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine_horizontal_f32(
    t_min: float, t_max: float, t_min_next: float, base: float, upper: float
) -> float: ...
@overload
def cdd_double_sine_horizontal_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    t_min_next: float | Measurement,
    base: float | Measurement,
    upper: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine_vertical(
    t_min: float | int | Fraction,
    t_max: float | int | Fraction,
    t_min_next: float | int | Fraction,
    base: float | int | Fraction,
    upper: float | int | Fraction,
) -> float: ...
@overload
def cdd_double_sine_vertical(
    t_min: float | int | Fraction | Measurement,
    t_max: float | int | Fraction | Measurement,
    t_min_next: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    upper: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_double_sine_vertical_f32(
    t_min: float, t_max: float, t_min_next: float, base: float, upper: float
) -> float: ...
@overload
def cdd_double_sine_vertical_f32(
    t_min: float | Measurement,
    t_max: float | Measurement,
    t_min_next: float | Measurement,
    base: float | Measurement,
    upper: float | Measurement,
) -> Uncertain: ...
@overload
def hdd_monthly_erbs(
    t_mean: float | int | Fraction,
    sigma: float | int | Fraction,
    base: float | int | Fraction,
    days: float | int | Fraction,
) -> float: ...
@overload
def hdd_monthly_erbs(
    t_mean: float | int | Fraction | Measurement,
    sigma: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    days: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def hdd_monthly_erbs_f32(t_mean: float, sigma: float, base: float, days: float) -> float: ...
@overload
def hdd_monthly_erbs_f32(
    t_mean: float | Measurement,
    sigma: float | Measurement,
    base: float | Measurement,
    days: float | Measurement,
) -> Uncertain: ...
@overload
def cdd_monthly_erbs(
    t_mean: float | int | Fraction,
    sigma: float | int | Fraction,
    base: float | int | Fraction,
    days: float | int | Fraction,
) -> float: ...
@overload
def cdd_monthly_erbs(
    t_mean: float | int | Fraction | Measurement,
    sigma: float | int | Fraction | Measurement,
    base: float | int | Fraction | Measurement,
    days: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def cdd_monthly_erbs_f32(t_mean: float, sigma: float, base: float, days: float) -> float: ...
@overload
def cdd_monthly_erbs_f32(
    t_mean: float | Measurement,
    sigma: float | Measurement,
    base: float | Measurement,
    days: float | Measurement,
) -> Uncertain: ...
@overload
def balance_point(
    t_set: float | int | Fraction, gains: float | int | Fraction, ua: float | int | Fraction
) -> float | Fraction: ...
@overload
def balance_point(
    t_set: float | int | Fraction | Measurement,
    gains: float | int | Fraction | Measurement,
    ua: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def balance_point_f32(t_set: float, gains: float, ua: float) -> float: ...
@overload
def balance_point_f32(
    t_set: float | Measurement, gains: float | Measurement, ua: float | Measurement
) -> Uncertain: ...
@overload
def degree_day_energy(
    ua: float | int | Fraction,
    degree_days: float | int | Fraction,
    efficiency: float | int | Fraction,
) -> float | Fraction: ...
@overload
def degree_day_energy(
    ua: float | int | Fraction | Measurement,
    degree_days: float | int | Fraction | Measurement,
    efficiency: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def degree_day_energy_f32(ua: float, degree_days: float, efficiency: float) -> float: ...
@overload
def degree_day_energy_f32(
    ua: float | Measurement, degree_days: float | Measurement, efficiency: float | Measurement
) -> Uncertain: ...
@overload
def ua_from_energy(
    energy: float | int | Fraction,
    degree_days: float | int | Fraction,
    efficiency: float | int | Fraction,
) -> float | Fraction: ...
@overload
def ua_from_energy(
    energy: float | int | Fraction | Measurement,
    degree_days: float | int | Fraction | Measurement,
    efficiency: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def ua_from_energy_f32(energy: float, degree_days: float, efficiency: float) -> float: ...
@overload
def ua_from_energy_f32(
    energy: float | Measurement, degree_days: float | Measurement, efficiency: float | Measurement
) -> Uncertain: ...
@overload
def rc1_time_constant(r: float | int | Fraction, c: float | int | Fraction) -> float | Fraction: ...
@overload
def rc1_time_constant(
    r: float | int | Fraction | Measurement, c: float | int | Fraction | Measurement
) -> Uncertain: ...
@overload
def rc1_time_constant_f32(r: float, c: float) -> float: ...
@overload
def rc1_time_constant_f32(r: float | Measurement, c: float | Measurement) -> Uncertain: ...
@overload
def rc1_steady(
    r: float | int | Fraction, t_out: float | int | Fraction, q: float | int | Fraction
) -> float | Fraction: ...
@overload
def rc1_steady(
    r: float | int | Fraction | Measurement,
    t_out: float | int | Fraction | Measurement,
    q: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def rc1_steady_f32(r: float, t_out: float, q: float) -> float: ...
@overload
def rc1_steady_f32(
    r: float | Measurement, t_out: float | Measurement, q: float | Measurement
) -> Uncertain: ...
@overload
def rc1_step(
    r: float | int | Fraction,
    c: float | int | Fraction,
    dt: float | int | Fraction,
    t0: float | int | Fraction,
    t_out: float | int | Fraction,
    q: float | int | Fraction,
) -> float: ...
@overload
def rc1_step(
    r: float | int | Fraction | Measurement,
    c: float | int | Fraction | Measurement,
    dt: float | int | Fraction | Measurement,
    t0: float | int | Fraction | Measurement,
    t_out: float | int | Fraction | Measurement,
    q: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def rc1_step_f32(r: float, c: float, dt: float, t0: float, t_out: float, q: float) -> float: ...
@overload
def rc1_step_f32(
    r: float | Measurement,
    c: float | Measurement,
    dt: float | Measurement,
    t0: float | Measurement,
    t_out: float | Measurement,
    q: float | Measurement,
) -> Uncertain: ...
@overload
def rc1_heat_for_setpoint(
    r: float | int | Fraction,
    c: float | int | Fraction,
    dt: float | int | Fraction,
    t0: float | int | Fraction,
    t_out: float | int | Fraction,
    t_set: float | int | Fraction,
) -> float: ...
@overload
def rc1_heat_for_setpoint(
    r: float | int | Fraction | Measurement,
    c: float | int | Fraction | Measurement,
    dt: float | int | Fraction | Measurement,
    t0: float | int | Fraction | Measurement,
    t_out: float | int | Fraction | Measurement,
    t_set: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def rc1_heat_for_setpoint_f32(
    r: float, c: float, dt: float, t0: float, t_out: float, t_set: float
) -> float: ...
@overload
def rc1_heat_for_setpoint_f32(
    r: float | Measurement,
    c: float | Measurement,
    dt: float | Measurement,
    t0: float | Measurement,
    t_out: float | Measurement,
    t_set: float | Measurement,
) -> Uncertain: ...
@overload
def sherman_grimsrud_flow(
    ela: float | int | Fraction,
    dt: float | int | Fraction,
    wind: float | int | Fraction,
    c_stack: float | int | Fraction,
    c_wind: float | int | Fraction,
) -> float: ...
@overload
def sherman_grimsrud_flow(
    ela: float | int | Fraction | Measurement,
    dt: float | int | Fraction | Measurement,
    wind: float | int | Fraction | Measurement,
    c_stack: float | int | Fraction | Measurement,
    c_wind: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def sherman_grimsrud_flow_f32(
    ela: float, dt: float, wind: float, c_stack: float, c_wind: float
) -> float: ...
@overload
def sherman_grimsrud_flow_f32(
    ela: float | Measurement,
    dt: float | Measurement,
    wind: float | Measurement,
    c_stack: float | Measurement,
    c_wind: float | Measurement,
) -> Uncertain: ...
@overload
def enhanced_flow(
    c: float | int | Fraction,
    n: float | int | Fraction,
    dt: float | int | Fraction,
    wind: float | int | Fraction,
    c_stack: float | int | Fraction,
    c_wind: float | int | Fraction,
    shelter: float | int | Fraction,
) -> float: ...
@overload
def enhanced_flow(
    c: float | int | Fraction | Measurement,
    n: float | int | Fraction | Measurement,
    dt: float | int | Fraction | Measurement,
    wind: float | int | Fraction | Measurement,
    c_stack: float | int | Fraction | Measurement,
    c_wind: float | int | Fraction | Measurement,
    shelter: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def enhanced_flow_f32(
    c: float, n: float, dt: float, wind: float, c_stack: float, c_wind: float, shelter: float
) -> float: ...
@overload
def enhanced_flow_f32(
    c: float | Measurement,
    n: float | Measurement,
    dt: float | Measurement,
    wind: float | Measurement,
    c_stack: float | Measurement,
    c_wind: float | Measurement,
    shelter: float | Measurement,
) -> Uncertain: ...
@overload
def air_changes_per_hour(
    flow: float | int | Fraction, volume: float | int | Fraction
) -> float | Fraction: ...
@overload
def air_changes_per_hour(
    flow: float | int | Fraction | Measurement, volume: float | int | Fraction | Measurement
) -> Uncertain: ...
@overload
def air_changes_per_hour_f32(flow: float, volume: float) -> float: ...
@overload
def air_changes_per_hour_f32(
    flow: float | Measurement, volume: float | Measurement
) -> Uncertain: ...
@overload
def stack_pressure(
    rho_out: float | int | Fraction,
    g: float | int | Fraction,
    height: float | int | Fraction,
    t_in: float | int | Fraction,
    t_out: float | int | Fraction,
) -> float | Fraction: ...
@overload
def stack_pressure(
    rho_out: float | int | Fraction | Measurement,
    g: float | int | Fraction | Measurement,
    height: float | int | Fraction | Measurement,
    t_in: float | int | Fraction | Measurement,
    t_out: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def stack_pressure_f32(
    rho_out: float, g: float, height: float, t_in: float, t_out: float
) -> float: ...
@overload
def stack_pressure_f32(
    rho_out: float | Measurement,
    g: float | Measurement,
    height: float | Measurement,
    t_in: float | Measurement,
    t_out: float | Measurement,
) -> Uncertain: ...
@overload
def wind_pressure(
    rho: float | int | Fraction, cp: float | int | Fraction, speed: float | int | Fraction
) -> float | Fraction: ...
@overload
def wind_pressure(
    rho: float | int | Fraction | Measurement,
    cp: float | int | Fraction | Measurement,
    speed: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def wind_pressure_f32(rho: float, cp: float, speed: float) -> float: ...
@overload
def wind_pressure_f32(
    rho: float | Measurement, cp: float | Measurement, speed: float | Measurement
) -> Uncertain: ...
@overload
def power_law_flow(
    c: float | int | Fraction, n: float | int | Fraction, dp: float | int | Fraction
) -> float: ...
@overload
def power_law_flow(
    c: float | int | Fraction | Measurement,
    n: float | int | Fraction | Measurement,
    dp: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def power_law_flow_f32(c: float, n: float, dp: float) -> float: ...
@overload
def power_law_flow_f32(
    c: float | Measurement, n: float | Measurement, dp: float | Measurement
) -> Uncertain: ...
@overload
def leakage_area(
    c: float | int | Fraction,
    n: float | int | Fraction,
    dp_ref: float | int | Fraction,
    rho: float | int | Fraction,
    cd: float | int | Fraction,
) -> float: ...
@overload
def leakage_area(
    c: float | int | Fraction | Measurement,
    n: float | int | Fraction | Measurement,
    dp_ref: float | int | Fraction | Measurement,
    rho: float | int | Fraction | Measurement,
    cd: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def leakage_area_f32(c: float, n: float, dp_ref: float, rho: float, cd: float) -> float: ...
@overload
def leakage_area_f32(
    c: float | Measurement,
    n: float | Measurement,
    dp_ref: float | Measurement,
    rho: float | Measurement,
    cd: float | Measurement,
) -> Uncertain: ...
@overload
def superpose_flows(
    q_stack: float | int | Fraction,
    q_wind: float | int | Fraction,
    n: float | int | Fraction,
    b: float | int | Fraction,
) -> float: ...
@overload
def superpose_flows(
    q_stack: float | int | Fraction | Measurement,
    q_wind: float | int | Fraction | Measurement,
    n: float | int | Fraction | Measurement,
    b: float | int | Fraction | Measurement,
) -> Uncertain: ...
@overload
def superpose_flows_f32(q_stack: float, q_wind: float, n: float, b: float) -> float: ...
@overload
def superpose_flows_f32(
    q_stack: float | Measurement,
    q_wind: float | Measurement,
    n: float | Measurement,
    b: float | Measurement,
) -> Uncertain: ...

@dataclass(frozen=True)
class TwoNode:
    c_air: float
    c_mass: float
    g_air_out: float
    g_air_mass: float
    g_mass_out: float

@dataclass(frozen=True)
class PowerLawFit:
    c: float
    n: float
    r_squared: float

class DegreeDayKind(IntEnum):
    HEATING = 0
    COOLING = 1

class DailyMethod(IntEnum):
    MEAN = 0
    MET_OFFICE = 1
    SINGLE_SINE = 2

def two_node_steady(
    net: TwoNode, t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]: ...
def two_node_steady_f32(
    net: TwoNode, t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]: ...
def two_node_time_constants(net: TwoNode) -> tuple[float, float]: ...
def two_node_time_constants_f32(net: TwoNode) -> tuple[float, float]: ...
def two_node_step(
    net: TwoNode, dt: float, state: Sequence[float], t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]: ...
def two_node_step_f32(
    net: TwoNode, dt: float, state: Sequence[float], t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]: ...
def power_law_fit(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit: ...
def power_law_fit_f32(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit: ...
def hdd_hourly(temps: Sequence[float], base: float) -> float: ...
def hdd_hourly_f32(temps: Sequence[float], base: float) -> float: ...
def cdd_hourly(temps: Sequence[float], base: float) -> float: ...
def cdd_hourly_f32(temps: Sequence[float], base: float) -> float: ...
def degree_day_sum(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float: ...
def degree_day_sum_f32(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float: ...

@dataclass(frozen=True)
class FiveRoneC:
    h_ve: float
    h_is: float
    h_w: float
    h_ms: float
    h_em: float
    c_m: float

@dataclass(frozen=True)
class FiveRoneCInput:
    t_sup: float
    t_ext: float
    phi_air: float
    phi_surface: float
    phi_mass: float

@dataclass(frozen=True)
class FiveRoneCState:
    mass_end: float
    mass_mean: float
    surface: float
    air: float

@dataclass(frozen=True)
class RcNetwork:
    capacitance: Sequence[float]
    g_out: Sequence[float]
    g: Sequence[Sequence[float]]

def iso13790_5r1c_step_cn(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput
) -> FiveRoneCState: ...
def iso13790_5r1c_step_cn_f32(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput
) -> FiveRoneCState: ...
def iso13790_5r1c_step_exact(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput
) -> FiveRoneCState: ...
def iso13790_5r1c_step_exact_f32(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput
) -> FiveRoneCState: ...
def iso13790_5r1c_demand_cn(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput, set_air: float
) -> float: ...
def iso13790_5r1c_demand_cn_f32(
    building: FiveRoneC, dt: float, mass: float, inputs: FiveRoneCInput, set_air: float
) -> float: ...
def iso13790_gain_split(
    phi_int: float,
    phi_sol: float,
    air_fraction: float,
    a_m: float,
    a_t: float,
    h_w: float,
    h_surface: float,
) -> tuple[float, float, float]: ...
def iso13790_gain_split_f32(
    phi_int: float,
    phi_sol: float,
    air_fraction: float,
    a_m: float,
    a_t: float,
    h_w: float,
    h_surface: float,
) -> tuple[float, float, float]: ...
def rc_network_steady(net: RcNetwork, t_out: float, heat: Sequence[float]) -> tuple[float, ...]: ...
def rc_network_steady_f32(
    net: RcNetwork, t_out: float, heat: Sequence[float]
) -> tuple[float, ...]: ...
def rc_network_time_constants(net: RcNetwork) -> tuple[float, ...]: ...
def rc_network_time_constants_f32(net: RcNetwork) -> tuple[float, ...]: ...
def rc_network_step_exact(
    net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]
) -> tuple[float, ...]: ...
def rc_network_step_exact_f32(
    net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]
) -> tuple[float, ...]: ...
def rc_network_step_cn(
    net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]
) -> tuple[float, ...]: ...
def rc_network_step_cn_f32(
    net: RcNetwork, dt: float, state: Sequence[float], t_out: float, heat: Sequence[float]
) -> tuple[float, ...]: ...

@dataclass(frozen=True)
class HeatingYear:
    base_temperature: float
    degree_days: tuple[float, ...]
    degree_days_year: float
    energy_kwh_months: tuple[float, ...]
    energy_kwh_year: float
    heat_kwh_year: float
    mean_power_w: float

@dataclass(frozen=True)
class HeatingDegreeDays:
    heat_kwh: float
    energy_kwh: float

def heating_energy_year(
    mean_temperatures: Sequence[float],
    daily_sigmas: Sequence[float],
    leap_year: bool,
    t_set: float,
    gains: float,
    ua: float,
    efficiency: float,
) -> HeatingYear: ...
def heating_energy_year_f32(
    mean_temperatures: Sequence[float],
    daily_sigmas: Sequence[float],
    leap_year: bool,
    t_set: float,
    gains: float,
    ua: float,
    efficiency: float,
) -> HeatingYear: ...
def heating_energy_from_degree_days(
    degree_days_year: float, ua: float, efficiency: float
) -> HeatingDegreeDays: ...
def heating_energy_from_degree_days_f32(
    degree_days_year: float, ua: float, efficiency: float
) -> HeatingDegreeDays: ...
