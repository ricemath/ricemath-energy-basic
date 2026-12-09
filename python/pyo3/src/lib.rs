//! The pyo3 module `pyrmathenergybasic._native_pyo3`: exception classes that match the ctypes layer.
//!
//! The classes have the names, bases, fields and status numbers of the ctypes layer. Status 1
//! gives `InvalidInputError`, status 2 gives `NoValueError`, and any other status gives
//! `EnergyBasicError`. The public functions come in a later part.

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_energy_basic::Error;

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
    let class = py.import("builtins")?.getattr("type")?.call1((name, bases, namespace))?;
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
            &[base.clone().into_any(), builtins.getattr("ArithmeticError")?],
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
    let value = class.bind(py).call1((format!("{name}: {field}: {reason}"),))?;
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
    let position = parameters.iter().position(|p| *p == field);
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
        "invalid_input" => Error::InvalidInput { name: "", reason: "" },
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
scalar!(ricemath_energy_basic::daily::hdd_mean, "Return the result of `hdd_mean`.", hdd_mean, hdd_mean_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::daily::cdd_mean, "Return the result of `cdd_mean`.", cdd_mean, cdd_mean_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::daily::hdd_met_office, "Return the result of `hdd_met_office`.", hdd_met_office, hdd_met_office_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::daily::cdd_met_office, "Return the result of `cdd_met_office`.", cdd_met_office, cdd_met_office_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::sine::hdd_single_sine, "Return the result of `hdd_single_sine`.", hdd_single_sine, hdd_single_sine_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::sine::cdd_single_sine, "Return the result of `cdd_single_sine`.", cdd_single_sine, cdd_single_sine_f32, (t_min,t_max,base));
scalar!(ricemath_energy_basic::sine::hdd_double_sine, "Return the result of `hdd_double_sine`.", hdd_double_sine, hdd_double_sine_f32, (t_min,t_max,t_min_next,base));
scalar!(ricemath_energy_basic::sine::cdd_double_sine, "Return the result of `cdd_double_sine`.", cdd_double_sine, cdd_double_sine_f32, (t_min,t_max,t_min_next,base));
scalar!(ricemath_energy_basic::sine::cdd_single_sine_horizontal, "Return the result of `cdd_single_sine_horizontal`.", cdd_single_sine_horizontal, cdd_single_sine_horizontal_f32, (t_min,t_max,base,upper));
scalar!(ricemath_energy_basic::sine::cdd_single_sine_vertical, "Return the result of `cdd_single_sine_vertical`.", cdd_single_sine_vertical, cdd_single_sine_vertical_f32, (t_min,t_max,base,upper));
scalar!(ricemath_energy_basic::sine::cdd_double_sine_horizontal, "Return the result of `cdd_double_sine_horizontal`.", cdd_double_sine_horizontal, cdd_double_sine_horizontal_f32, (t_min,t_max,t_min_next,base,upper));
scalar!(ricemath_energy_basic::sine::cdd_double_sine_vertical, "Return the result of `cdd_double_sine_vertical`.", cdd_double_sine_vertical, cdd_double_sine_vertical_f32, (t_min,t_max,t_min_next,base,upper));
scalar!(ricemath_energy_basic::monthly::hdd_monthly_erbs, "Return the result of `hdd_monthly_erbs`.", hdd_monthly_erbs, hdd_monthly_erbs_f32, (t_mean,sigma,base,days));
scalar!(ricemath_energy_basic::monthly::cdd_monthly_erbs, "Return the result of `cdd_monthly_erbs`.", cdd_monthly_erbs, cdd_monthly_erbs_f32, (t_mean,sigma,base,days));
scalar!(ricemath_energy_basic::balance::balance_point, "Return the result of `balance_point`.", balance_point, balance_point_f32, (t_set,gains,ua));
scalar!(ricemath_energy_basic::balance::degree_day_energy, "Return the result of `degree_day_energy`.", degree_day_energy, degree_day_energy_f32, (ua,degree_days,efficiency));
scalar!(ricemath_energy_basic::balance::ua_from_energy, "Return the result of `ua_from_energy`.", ua_from_energy, ua_from_energy_f32, (energy,degree_days,efficiency));
scalar!(ricemath_energy_basic::rc1::rc1_time_constant, "Return the result of `rc1_time_constant`.", rc1_time_constant, rc1_time_constant_f32, (r,c));
scalar!(ricemath_energy_basic::rc1::rc1_steady, "Return the result of `rc1_steady`.", rc1_steady, rc1_steady_f32, (r,t_out,q));
scalar!(ricemath_energy_basic::rc1::rc1_step, "Return the result of `rc1_step`.", rc1_step, rc1_step_f32, (r,c,dt,t0,t_out,q));
scalar!(ricemath_energy_basic::rc1::rc1_heat_for_setpoint, "Return the result of `rc1_heat_for_setpoint`.", rc1_heat_for_setpoint, rc1_heat_for_setpoint_f32, (r,c,dt,t0,t_out,t_set));
scalar!(ricemath_energy_basic::infiltration::sherman_grimsrud_flow, "Return the result of `sherman_grimsrud_flow`.", sherman_grimsrud_flow, sherman_grimsrud_flow_f32, (ela,dt,wind,c_stack,c_wind));
scalar!(ricemath_energy_basic::infiltration::enhanced_flow, "Return the result of `enhanced_flow`.", enhanced_flow, enhanced_flow_f32, (c,n,dt,wind,c_stack,c_wind,shelter));
scalar!(ricemath_energy_basic::infiltration::air_changes_per_hour, "Return the result of `air_changes_per_hour`.", air_changes_per_hour, air_changes_per_hour_f32, (flow,volume));
scalar!(ricemath_energy_basic::power_law::stack_pressure, "Return the result of `stack_pressure`.", stack_pressure, stack_pressure_f32, (rho_out,g,height,t_in,t_out));
scalar!(ricemath_energy_basic::power_law::wind_pressure, "Return the result of `wind_pressure`.", wind_pressure, wind_pressure_f32, (rho,cp,speed));
scalar!(ricemath_energy_basic::power_law::power_law_flow, "Return the result of `power_law_flow`.", power_law_flow, power_law_flow_f32, (c,n,dp));
scalar!(ricemath_energy_basic::power_law::leakage_area, "Return the result of `leakage_area`.", leakage_area, leakage_area_f32, (c,n,dp_ref,rho,cd));
scalar!(ricemath_energy_basic::power_law::superpose_flows, "Return the result of `superpose_flows`.", superpose_flows, superpose_flows_f32, (q_stack,q_wind,n,b));

/// The module `pyrmathenergybasic._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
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
