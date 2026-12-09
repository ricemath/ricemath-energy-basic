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
    Ok(())
}
