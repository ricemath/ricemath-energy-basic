//! The pyo3 module `pyrmathenergybasic._native_pyo3`: exception classes that match the ctypes layer.
//!
//! The classes have the names, bases, fields and status numbers of the ctypes layer. Status 1
//! gives `InvalidInputError`, status 2 gives `NoValueError`, and any other status gives
//! `EnergyBasicError`. The public functions come in a later part.

mod keep;
mod whole_task;
mod x24;

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_energy_basic::{DailyMethod, DegreeDayKind, Error, TwoNode as CoreNet};

/// Status of an invalid input.
const INVALID_INPUT: i32 = 1;
/// Status of a valid input without a finite value.
const NO_VALUE: i32 = 2;
/// Status of every other failure.
const UNKNOWN_ERROR: i32 = 5;

/// The three exception classes, made at module import.
static CLASSES: PyOnceLock<[Py<PyType>; 3]> = PyOnceLock::new();

/// Makes a class with the Python `type` function, so that a class can have two bases.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    doc: &str,
    bases: &[Bound<'py, PyAny>],
) -> PyResult<Bound<'py, PyType>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", "pyrmathenergybasic._native_pyo3")?;
    let bases = PyTuple::new(py, bases)?;
    let class = py
        .import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))?;
    Ok(class.cast_into::<PyType>()?)
}

/// Returns the three classes (base, invalid input, no value), made on first use.
fn classes(py: Python<'_>) -> PyResult<&[Py<PyType>; 3]> {
    CLASSES.get_or_try_init(py, || {
        let builtins = py.import("builtins")?;
        let base = make_class(
            py,
            "EnergyBasicError",
            "Native failure with status, argument position, field, and reason.",
            &[builtins.getattr("Exception")?],
        )?;
        let invalid = make_class(
            py,
            "InvalidInputError",
            "A native input check failed.",
            &[base.clone().into_any(), builtins.getattr("ValueError")?],
        )?;
        let no_value = make_class(
            py,
            "NoValueError",
            "No result exists for these inputs.",
            &[
                base.clone().into_any(),
                builtins.getattr("ArithmeticError")?,
            ],
        )?;
        Ok([base.unbind(), invalid.unbind(), no_value.unbind()])
    })
}

/// Returns the status number and the field and reason of a core error.
#[must_use]
pub fn core_status(e: &Error) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// Returns the name of the kind of a status, as the C library does.
const fn status_name(status: i32) -> &'static str {
    match status {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// Makes the exception for a full status code, with the fields of the ctypes class.
///
/// # Errors
///
/// Returns the Python error if a class or an attribute cannot be made.
pub fn error_for_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let [base, invalid, no_value] = classes(py)?;
    let status = code & 255;
    let class = match status {
        INVALID_INPUT => invalid,
        NO_VALUE => no_value,
        _ => base,
    };
    let name = status_name(status);
    let value = class
        .bind(py)
        .call1((format!("{name}: {field}: {reason}"),))?;
    value.setattr("code", code)?;
    value.setattr("status", status)?;
    value.setattr("status_name", name)?;
    value.setattr("position", (code >= 256).then(|| (code >> 8) - 1))?;
    value.setattr("name", field)?;
    value.setattr("reason", reason)?;
    Ok(PyErr::from_value(value))
}

/// Makes the exception for a core error.
///
/// # Errors
///
/// Returns the Python error if a class or an attribute cannot be made.
pub fn error_for_core(py: Python<'_>, e: &Error) -> PyResult<PyErr> {
    let (code, field, reason) = core_status(e);
    error_for_status(py, code, field, reason)
}

/// Makes the exception for a core error, with the position of the argument that has its name.
///
/// # Errors
///
/// Returns the Python error if a class or an attribute cannot be made.
pub fn error_at(py: Python<'_>, e: &Error, parameters: &[&str]) -> PyResult<PyErr> {
    let (status, field, reason) = core_status(e);
    // A field of a grouped argument (a network or a day pair) points at that argument.
    let alias = match field {
        "c_air" | "c_mass" | "g_air_out" | "g_air_mass" | "g_mass_out" => "net",
        "t_min" | "t_max" => "days",
        _ => field,
    };
    let position = parameters
        .iter()
        .position(|p| *p == field)
        .or_else(|| parameters.iter().position(|p| *p == alias));
    let code = position.map_or(status, |i| {
        status | i32::try_from(i + 1).map_or(0, |n| n << 8)
    });
    error_for_status(py, code, field, reason)
}

/// Raises the exception that the ctypes layer raises for a status code.
#[pyfunction]
fn raise_for_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(error_for_status(py, code, field, reason)?)
}

/// Raises the exception for a core error of the given kind (`invalid_input` or `no_value`).
#[pyfunction]
fn raise_core_error(py: Python<'_>, kind: &str, field: &str, reason: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "",
            reason: "",
        },
        "no_value" => Error::NoValue { reason: "" },
        _ => return Err(error_for_status(py, UNKNOWN_ERROR, field, reason)?),
    };
    let (code, _, _) = core_status(&error);
    Err(error_for_status(py, code, field, reason)?)
}

// Scalar functions, one pair (f64, f32) for each name of the ctypes layer.
/// Makes the f64 and f32 Python functions of one scalar core function.
macro_rules! scalar {
    ($path:path, $doc:literal, $f64:ident, $f32:ident, ($($p:ident),+)) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($p),+))]
        fn $f64(py: Python<'_>, $($p: f64),+) -> PyResult<f64> {
            match py.detach(|| $path($($p),+)) {
                Ok(value) => Ok(value),
                Err(e) => Err(error_at(py, &e, &[$(stringify!($p)),+])?),
            }
        }
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($p),+))]
        fn $f32(py: Python<'_>, $($p: f32),+) -> PyResult<f32> {
            match py.detach(|| $path($($p),+)) {
                Ok(value) => Ok(value),
                Err(e) => Err(error_at(py, &e, &[$(stringify!($p)),+])?),
            }
        }
    };
}
scalar!(
    ricemath_energy_basic::daily::hdd_mean,
    "Return the result of `hdd_mean`.",
    hdd_mean,
    hdd_mean_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::daily::cdd_mean,
    "Return the result of `cdd_mean`.",
    cdd_mean,
    cdd_mean_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::daily::hdd_met_office,
    "Return the result of `hdd_met_office`.",
    hdd_met_office,
    hdd_met_office_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::daily::cdd_met_office,
    "Return the result of `cdd_met_office`.",
    cdd_met_office,
    cdd_met_office_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::sine::hdd_single_sine,
    "Return the result of `hdd_single_sine`.",
    hdd_single_sine,
    hdd_single_sine_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::sine::cdd_single_sine,
    "Return the result of `cdd_single_sine`.",
    cdd_single_sine,
    cdd_single_sine_f32,
    (t_min, t_max, base)
);
scalar!(
    ricemath_energy_basic::sine::hdd_double_sine,
    "Return the result of `hdd_double_sine`.",
    hdd_double_sine,
    hdd_double_sine_f32,
    (t_min, t_max, t_min_next, base)
);
scalar!(
    ricemath_energy_basic::sine::cdd_double_sine,
    "Return the result of `cdd_double_sine`.",
    cdd_double_sine,
    cdd_double_sine_f32,
    (t_min, t_max, t_min_next, base)
);
scalar!(
    ricemath_energy_basic::sine::cdd_single_sine_horizontal,
    "Return the result of `cdd_single_sine_horizontal`.",
    cdd_single_sine_horizontal,
    cdd_single_sine_horizontal_f32,
    (t_min, t_max, base, upper)
);
scalar!(
    ricemath_energy_basic::sine::cdd_single_sine_vertical,
    "Return the result of `cdd_single_sine_vertical`.",
    cdd_single_sine_vertical,
    cdd_single_sine_vertical_f32,
    (t_min, t_max, base, upper)
);
scalar!(
    ricemath_energy_basic::sine::cdd_double_sine_horizontal,
    "Return the result of `cdd_double_sine_horizontal`.",
    cdd_double_sine_horizontal,
    cdd_double_sine_horizontal_f32,
    (t_min, t_max, t_min_next, base, upper)
);
scalar!(
    ricemath_energy_basic::sine::cdd_double_sine_vertical,
    "Return the result of `cdd_double_sine_vertical`.",
    cdd_double_sine_vertical,
    cdd_double_sine_vertical_f32,
    (t_min, t_max, t_min_next, base, upper)
);
scalar!(
    ricemath_energy_basic::monthly::hdd_monthly_erbs,
    "Return the result of `hdd_monthly_erbs`.",
    hdd_monthly_erbs,
    hdd_monthly_erbs_f32,
    (t_mean, sigma, base, days)
);
scalar!(
    ricemath_energy_basic::monthly::cdd_monthly_erbs,
    "Return the result of `cdd_monthly_erbs`.",
    cdd_monthly_erbs,
    cdd_monthly_erbs_f32,
    (t_mean, sigma, base, days)
);
scalar!(
    ricemath_energy_basic::balance::balance_point,
    "Return the result of `balance_point`.",
    balance_point,
    balance_point_f32,
    (t_set, gains, ua)
);
scalar!(
    ricemath_energy_basic::balance::degree_day_energy,
    "Return the result of `degree_day_energy`.",
    degree_day_energy,
    degree_day_energy_f32,
    (ua, degree_days, efficiency)
);
scalar!(
    ricemath_energy_basic::balance::ua_from_energy,
    "Return the result of `ua_from_energy`.",
    ua_from_energy,
    ua_from_energy_f32,
    (energy, degree_days, efficiency)
);
scalar!(
    ricemath_energy_basic::rc1::rc1_time_constant,
    "Return the result of `rc1_time_constant`.",
    rc1_time_constant,
    rc1_time_constant_f32,
    (r, c)
);
scalar!(
    ricemath_energy_basic::rc1::rc1_steady,
    "Return the result of `rc1_steady`.",
    rc1_steady,
    rc1_steady_f32,
    (r, t_out, q)
);
scalar!(
    ricemath_energy_basic::rc1::rc1_step,
    "Return the result of `rc1_step`.",
    rc1_step,
    rc1_step_f32,
    (r, c, dt, t0, t_out, q)
);
scalar!(
    ricemath_energy_basic::rc1::rc1_heat_for_setpoint,
    "Return the result of `rc1_heat_for_setpoint`.",
    rc1_heat_for_setpoint,
    rc1_heat_for_setpoint_f32,
    (r, c, dt, t0, t_out, t_set)
);
scalar!(
    ricemath_energy_basic::infiltration::sherman_grimsrud_flow,
    "Return the result of `sherman_grimsrud_flow`.",
    sherman_grimsrud_flow,
    sherman_grimsrud_flow_f32,
    (ela, dt, wind, c_stack, c_wind)
);
scalar!(
    ricemath_energy_basic::infiltration::enhanced_flow,
    "Return the result of `enhanced_flow`.",
    enhanced_flow,
    enhanced_flow_f32,
    (c, n, dt, wind, c_stack, c_wind, shelter)
);
scalar!(
    ricemath_energy_basic::infiltration::air_changes_per_hour,
    "Return the result of `air_changes_per_hour`.",
    air_changes_per_hour,
    air_changes_per_hour_f32,
    (flow, volume)
);
scalar!(
    ricemath_energy_basic::power_law::stack_pressure,
    "Return the result of `stack_pressure`.",
    stack_pressure,
    stack_pressure_f32,
    (rho_out, g, height, t_in, t_out)
);
scalar!(
    ricemath_energy_basic::power_law::wind_pressure,
    "Return the result of `wind_pressure`.",
    wind_pressure,
    wind_pressure_f32,
    (rho, cp, speed)
);
scalar!(
    ricemath_energy_basic::power_law::power_law_flow,
    "Return the result of `power_law_flow`.",
    power_law_flow,
    power_law_flow_f32,
    (c, n, dp)
);
scalar!(
    ricemath_energy_basic::power_law::leakage_area,
    "Return the result of `leakage_area`.",
    leakage_area,
    leakage_area_f32,
    (c, n, dp_ref, rho, cd)
);
scalar!(
    ricemath_energy_basic::power_law::superpose_flows,
    "Return the result of `superpose_flows`.",
    superpose_flows,
    superpose_flows_f32,
    (q_stack, q_wind, n, b)
);

/// A two-node network: capacities, then conductances.
#[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
struct TwoNode {
    /// The heat capacity of the air node.
    c_air: f64,
    /// The heat capacity of the mass node.
    c_mass: f64,
    /// The conductance between the air node and the outside.
    g_air_out: f64,
    /// The conductance between the air node and the mass node.
    g_air_mass: f64,
    /// The conductance between the mass node and the outside.
    g_mass_out: f64,
}

#[pymethods]
impl TwoNode {
    #[new]
    #[pyo3(signature = (c_air, c_mass, g_air_out, g_air_mass, g_mass_out))]
    const fn new(
        c_air: f64,
        c_mass: f64,
        g_air_out: f64,
        g_air_mass: f64,
        g_mass_out: f64,
    ) -> Self {
        Self {
            c_air,
            c_mass,
            g_air_out,
            g_air_mass,
            g_mass_out,
        }
    }
}

/// The fitted coefficient, exponent and R squared of a power-law fit.
#[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
struct PowerLawFit {
    /// The flow coefficient.
    c: f64,
    /// The flow exponent.
    n: f64,
    /// The coefficient of determination in log space.
    r_squared: f64,
}

#[pymethods]
impl PowerLawFit {
    #[new]
    #[pyo3(signature = (c, n, r_squared))]
    const fn new(c: f64, n: f64, r_squared: f64) -> Self {
        Self { c, n, r_squared }
    }
}

/// Makes the helpers and the general functions of one float width.
macro_rules! general {
    ($t:ty, $reals:ident, $net_of:ident, $days_of:ident, $steady:ident, $tau:ident, $step:ident,
     $fit:ident, $hdd:ident, $cdd:ident, $sum:ident) => {
        /// Reads a slice input: a buffer of the right format, or else any iterable of numbers.
        fn $reals(obj: &Bound<'_, PyAny>) -> PyResult<Vec<$t>> {
            if let Ok(buffer) = PyBuffer::<$t>::get(obj) {
                if let Ok(values) = buffer.to_vec(obj.py()) {
                    return Ok(values);
                }
            }
            obj.try_iter()?.map(|item| item?.extract::<$t>()).collect()
        }
        /// Reads the five fields of a network object.
        fn $net_of(obj: &Bound<'_, PyAny>) -> PyResult<CoreNet<$t>> {
            Ok(CoreNet {
                c_air: obj.getattr("c_air")?.extract()?,
                c_mass: obj.getattr("c_mass")?.extract()?,
                g_air_out: obj.getattr("g_air_out")?.extract()?,
                g_air_mass: obj.getattr("g_air_mass")?.extract()?,
                g_mass_out: obj.getattr("g_mass_out")?.extract()?,
            })
        }
        /// Reads a sequence of `(t_min, t_max)` pairs.
        fn $days_of(obj: &Bound<'_, PyAny>) -> PyResult<Vec<[$t; 2]>> {
            obj.try_iter()?
                .map(|day| match $reals(&day?)?.as_slice() {
                    [a, b] => Ok([*a, *b]),
                    _ => Err(PyValueError::new_err("each day must have two values")),
                })
                .collect()
        }
        /// Return the steady (air, mass) temperatures.
        #[pyfunction]
        #[pyo3(signature = (net, t_out, q_air, q_mass))]
        fn $steady(
            py: Python<'_>,
            net: &Bound<'_, PyAny>,
            t_out: $t,
            q_air: $t,
            q_mass: $t,
        ) -> PyResult<($t, $t)> {
            let net = $net_of(net)?;
            match py.detach(|| ricemath_energy_basic::two_node_steady(&net, t_out, q_air, q_mass)) {
                Ok([a, b]) => Ok((a, b)),
                Err(e) => Err(error_at(py, &e, &["net", "t_out", "q_air", "q_mass"])?),
            }
        }
        /// Return the (long, short) time constants.
        #[pyfunction]
        #[pyo3(signature = (net))]
        fn $tau(py: Python<'_>, net: &Bound<'_, PyAny>) -> PyResult<($t, $t)> {
            let net = $net_of(net)?;
            match py.detach(|| ricemath_energy_basic::two_node_time_constants(&net)) {
                Ok([a, b]) => Ok((a, b)),
                Err(e) => Err(error_at(py, &e, &["net"])?),
            }
        }
        /// Return the (air, mass) temperatures after one exact step.
        #[pyfunction]
        #[pyo3(signature = (net, dt, state, t_out, q_air, q_mass))]
        fn $step(
            py: Python<'_>,
            net: &Bound<'_, PyAny>,
            dt: $t,
            state: &Bound<'_, PyAny>,
            t_out: $t,
            q_air: $t,
            q_mass: $t,
        ) -> PyResult<($t, $t)> {
            let net = $net_of(net)?;
            let names = ["net", "dt", "state", "t_out", "q_air", "q_mass"];
            let pair = match $reals(state)?.as_slice() {
                [a, b] => [*a, *b],
                _ => return Err(PyValueError::new_err("state must have two values")),
            };
            match py.detach(|| {
                ricemath_energy_basic::two_node_step(&net, dt, pair, t_out, q_air, q_mass)
            }) {
                Ok([a, b]) => Ok((a, b)),
                Err(e) => Err(error_at(py, &e, &names)?),
            }
        }
        /// Fit a power law to pressures and flows.
        #[pyfunction]
        #[pyo3(signature = (dp, q))]
        fn $fit(
            py: Python<'_>,
            dp: &Bound<'_, PyAny>,
            q: &Bound<'_, PyAny>,
        ) -> PyResult<PowerLawFit> {
            let (dp, q) = ($reals(dp)?, $reals(q)?);
            match py.detach(|| ricemath_energy_basic::power_law_fit(&dp, &q)) {
                Ok(f) => Ok(PowerLawFit {
                    c: f64::from(f.c),
                    n: f64::from(f.n),
                    r_squared: f64::from(f.r_squared),
                }),
                Err(e) => Err(error_at(py, &e, &["dp", "dp_len", "q", "q_len"])?),
            }
        }
        /// Return heating degree days from hourly temperatures.
        #[pyfunction]
        #[pyo3(signature = (temps, base))]
        fn $hdd(py: Python<'_>, temps: &Bound<'_, PyAny>, base: $t) -> PyResult<$t> {
            let temps = $reals(temps)?;
            match py.detach(|| ricemath_energy_basic::hdd_hourly(&temps, base)) {
                Ok(v) => Ok(v),
                Err(e) => Err(error_at(py, &e, &["temps", "n", "base"])?),
            }
        }
        /// Return cooling degree days from hourly temperatures.
        #[pyfunction]
        #[pyo3(signature = (temps, base))]
        fn $cdd(py: Python<'_>, temps: &Bound<'_, PyAny>, base: $t) -> PyResult<$t> {
            let temps = $reals(temps)?;
            match py.detach(|| ricemath_energy_basic::cdd_hourly(&temps, base)) {
                Ok(v) => Ok(v),
                Err(e) => Err(error_at(py, &e, &["temps", "n", "base"])?),
            }
        }
        /// Return the sum of daily degree days for `(t_min, t_max)` pairs.
        #[pyfunction]
        #[pyo3(signature = (days, base, kind, method))]
        fn $sum(
            py: Python<'_>,
            days: &Bound<'_, PyAny>,
            base: $t,
            kind: i32,
            method: i32,
        ) -> PyResult<$t> {
            let days = $days_of(days)?;
            let names = ["days", "n", "base", "kind", "method"];
            let selectors = kind_of(kind).and_then(|k| method_of(method).map(|m| (k, m)));
            let (kind, method) = match selectors {
                Ok(pair) => pair,
                Err(e) => return Err(error_at(py, &e, &names)?),
            };
            match py.detach(|| ricemath_energy_basic::degree_day_sum(&days, base, kind, method)) {
                Ok(v) => Ok(v),
                Err(e) => Err(error_at(py, &e, &names)?),
            }
        }
    };
}

/// Converts a degree-day kind code.
fn kind_of(code: i32) -> Result<DegreeDayKind, Error> {
    match code {
        0 => Ok(DegreeDayKind::Heating),
        1 => Ok(DegreeDayKind::Cooling),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "the code is not 0 or 1",
        }),
    }
}

/// Converts a daily method code.
fn method_of(code: i32) -> Result<DailyMethod, Error> {
    match code {
        0 => Ok(DailyMethod::Mean),
        1 => Ok(DailyMethod::MetOffice),
        2 => Ok(DailyMethod::SingleSine),
        _ => Err(Error::InvalidInput {
            name: "method",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

general!(
    f64,
    reals_f64,
    net_f64,
    days_f64,
    two_node_steady,
    two_node_time_constants,
    two_node_step,
    power_law_fit,
    hdd_hourly,
    cdd_hourly,
    degree_day_sum
);
general!(
    f32,
    reals_f32,
    net_f32,
    days_f32,
    two_node_steady_f32,
    two_node_time_constants_f32,
    two_node_step_f32,
    power_law_fit_f32,
    hdd_hourly_f32,
    cdd_hourly_f32,
    degree_day_sum_f32
);

/// Makes an `IntEnum` class with the given members.
fn make_enum<'py>(
    py: Python<'py>,
    name: &str,
    members: &[(&str, i32)],
) -> PyResult<Bound<'py, PyAny>> {
    let class = py
        .import("enum")?
        .getattr("IntEnum")?
        .call1((name, members.to_vec()))?;
    class.setattr("__module__", "pyrmathenergybasic._native_pyo3")?;
    Ok(class)
}

/// Adds the general functions.
fn add_general(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(two_node_steady, module)?)?;
    module.add_function(wrap_pyfunction!(two_node_steady_f32, module)?)?;
    module.add_function(wrap_pyfunction!(two_node_time_constants, module)?)?;
    module.add_function(wrap_pyfunction!(two_node_time_constants_f32, module)?)?;
    module.add_function(wrap_pyfunction!(two_node_step, module)?)?;
    module.add_function(wrap_pyfunction!(two_node_step_f32, module)?)?;
    module.add_function(wrap_pyfunction!(power_law_fit, module)?)?;
    module.add_function(wrap_pyfunction!(power_law_fit_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_hourly, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_hourly_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_hourly, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_hourly_f32, module)?)?;
    module.add_function(wrap_pyfunction!(degree_day_sum, module)?)?;
    module.add_function(wrap_pyfunction!(degree_day_sum_f32, module)?)?;
    Ok(())
}

/// The module `pyrmathenergybasic._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let [base, invalid, no_value] = classes(py)?;
    module.add("EnergyBasicError", base.bind(py))?;
    module.add("InvalidInputError", invalid.bind(py))?;
    module.add("NoValueError", no_value.bind(py))?;
    module.add_function(wrap_pyfunction!(raise_for_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_mean, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_mean_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_mean, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_mean_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_met_office, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_met_office_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_met_office, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_met_office_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_single_sine, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_single_sine_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_double_sine, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_double_sine_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine_horizontal, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine_horizontal_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine_vertical, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_single_sine_vertical_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine_horizontal, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine_horizontal_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine_vertical, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_double_sine_vertical_f32, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_monthly_erbs, module)?)?;
    module.add_function(wrap_pyfunction!(hdd_monthly_erbs_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_monthly_erbs, module)?)?;
    module.add_function(wrap_pyfunction!(cdd_monthly_erbs_f32, module)?)?;
    add_building(module)?;
    add_general(module)?;
    x24::add_f64(module)?;
    x24::add_f32(module)?;
    whole_task::add(module)?;
    module.add_class::<x24::FiveRoneC>()?;
    module.add_class::<x24::FiveRoneCInput>()?;
    module.add_class::<x24::FiveRoneCState>()?;
    module.add_class::<x24::RcNetwork>()?;
    module.add_class::<TwoNode>()?;
    module.add_class::<PowerLawFit>()?;
    module.add(
        "DegreeDayKind",
        make_enum(py, "DegreeDayKind", &[("HEATING", 0), ("COOLING", 1)])?,
    )?;
    module.add(
        "DailyMethod",
        make_enum(
            py,
            "DailyMethod",
            &[("MEAN", 0), ("MET_OFFICE", 1), ("SINGLE_SINE", 2)],
        )?,
    )?;
    Ok(())
}

/// Register the building-physics functions.
fn add_building(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(balance_point, module)?)?;
    module.add_function(wrap_pyfunction!(balance_point_f32, module)?)?;
    module.add_function(wrap_pyfunction!(degree_day_energy, module)?)?;
    module.add_function(wrap_pyfunction!(degree_day_energy_f32, module)?)?;
    module.add_function(wrap_pyfunction!(ua_from_energy, module)?)?;
    module.add_function(wrap_pyfunction!(ua_from_energy_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_time_constant, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_time_constant_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_steady, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_steady_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_step, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_step_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_heat_for_setpoint, module)?)?;
    module.add_function(wrap_pyfunction!(rc1_heat_for_setpoint_f32, module)?)?;
    module.add_function(wrap_pyfunction!(sherman_grimsrud_flow, module)?)?;
    module.add_function(wrap_pyfunction!(sherman_grimsrud_flow_f32, module)?)?;
    module.add_function(wrap_pyfunction!(enhanced_flow, module)?)?;
    module.add_function(wrap_pyfunction!(enhanced_flow_f32, module)?)?;
    module.add_function(wrap_pyfunction!(air_changes_per_hour, module)?)?;
    module.add_function(wrap_pyfunction!(air_changes_per_hour_f32, module)?)?;
    module.add_function(wrap_pyfunction!(stack_pressure, module)?)?;
    module.add_function(wrap_pyfunction!(stack_pressure_f32, module)?)?;
    module.add_function(wrap_pyfunction!(wind_pressure, module)?)?;
    module.add_function(wrap_pyfunction!(wind_pressure_f32, module)?)?;
    module.add_function(wrap_pyfunction!(power_law_flow, module)?)?;
    module.add_function(wrap_pyfunction!(power_law_flow_f32, module)?)?;
    module.add_function(wrap_pyfunction!(leakage_area, module)?)?;
    module.add_function(wrap_pyfunction!(leakage_area_f32, module)?)?;
    module.add_function(wrap_pyfunction!(superpose_flows, module)?)?;
    module.add_function(wrap_pyfunction!(superpose_flows_f32, module)?)?;
    Ok(())
}
