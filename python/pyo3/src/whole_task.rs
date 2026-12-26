//! The whole task "heating energy of a building for a year" in one call.

use super::error_at;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_energy_basic::whole_task::{self, HeatingYear as Year};
use ricemath_energy_basic::{Error, Float};

/// Heating of one building for one year; the two lists have 12 values and start with January.
#[pyclass(frozen, eq, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
pub(super) struct HeatingYear {
    /// Base temperature in degC.
    #[pyo3(get)]
    base_temperature: f64,
    degree_days: Vec<f64>,
    /// Heating degree days of the year in K d.
    #[pyo3(get)]
    degree_days_year: f64,
    energy_kwh_months: Vec<f64>,
    /// Energy that the heating system uses in the year, in kWh.
    #[pyo3(get)]
    energy_kwh_year: f64,
    /// Heat that the building needs in the year, in kWh.
    #[pyo3(get)]
    heat_kwh_year: f64,
    /// Mean heat power over the year in W.
    #[pyo3(get)]
    mean_power_w: f64,
}

#[pymethods]
impl HeatingYear {
    #[new]
    #[pyo3(signature = (base_temperature, degree_days, degree_days_year, energy_kwh_months, energy_kwh_year, heat_kwh_year, mean_power_w))]
    const fn new(
        base_temperature: f64,
        degree_days: Vec<f64>,
        degree_days_year: f64,
        energy_kwh_months: Vec<f64>,
        energy_kwh_year: f64,
        heat_kwh_year: f64,
        mean_power_w: f64,
    ) -> Self {
        Self {
            base_temperature,
            degree_days,
            degree_days_year,
            energy_kwh_months,
            energy_kwh_year,
            heat_kwh_year,
            mean_power_w,
        }
    }

    /// Heating degree days of each month in K d.
    #[getter]
    fn degree_days<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, &self.degree_days)
    }

    /// Energy that the heating system uses in each month, in kWh.
    #[getter]
    fn energy_kwh_months<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, &self.energy_kwh_months)
    }
}

/// Heat that the building needs and energy that the heating system uses, in kWh.
#[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
pub(super) struct HeatingDegreeDays {
    /// Heat that the building needs in kWh.
    heat_kwh: f64,
    /// Energy that the heating system uses in kWh.
    energy_kwh: f64,
}

#[pymethods]
impl HeatingDegreeDays {
    #[new]
    #[pyo3(signature = (heat_kwh, energy_kwh))]
    const fn new(heat_kwh: f64, energy_kwh: f64) -> Self {
        Self {
            heat_kwh,
            energy_kwh,
        }
    }
}

const YEAR_NAMES: [&str; 10] = [
    "mean_temperatures",
    "mean_temperatures_len",
    "daily_sigmas",
    "daily_sigmas_len",
    "leap_year",
    "t_set",
    "gains",
    "ua",
    "efficiency",
    "out",
];

/// Copies 12 values of a list, or says which length is wrong.
fn twelve<T: Float>(values: &[f64], name: &'static str) -> Result<[T; 12], Error> {
    if values.len() != 12 {
        return Err(Error::InvalidInput {
            name,
            reason: "must be 12",
        });
    }
    let mut out = [T::ZERO; 12];
    for (slot, v) in out.iter_mut().zip(values) {
        *slot = T::from_f64(*v);
    }
    Ok(out)
}

fn widen<T: Float>(y: &Year<T>) -> HeatingYear {
    HeatingYear {
        base_temperature: y.base_temperature.to_f64(),
        degree_days: y.degree_days.iter().map(|v| v.to_f64()).collect(),
        degree_days_year: y.degree_days_year.to_f64(),
        energy_kwh_months: y.energy_kwh_months.iter().map(|v| v.to_f64()).collect(),
        energy_kwh_year: y.energy_kwh_year.to_f64(),
        heat_kwh_year: y.heat_kwh_year.to_f64(),
        mean_power_w: y.mean_power_w.to_f64(),
    }
}

macro_rules! precision {
    ($year:ident, $dd:ident, $t:ty) => {
        /// Tell the heating energy of a building for a year from 12 monthly mean temperatures.
        #[pyfunction]
        #[pyo3(signature = (mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency))]
        fn $year(
            mean_temperatures: Vec<f64>,
            daily_sigmas: Vec<f64>,
            leap_year: bool,
            t_set: $t,
            gains: $t,
            ua: $t,
            efficiency: $t,
        ) -> PyResult<HeatingYear> {
            let run = || {
                let means = twelve::<$t>(&mean_temperatures, "mean_temperatures_len")?;
                let sigmas = twelve::<$t>(&daily_sigmas, "daily_sigmas_len")?;
                whole_task::heating_energy_year(
                    &means, &sigmas, leap_year, t_set, gains, ua, efficiency,
                )
            };
            run().map(|y| widen(&y))
                .map_err(|e| {
                    Python::attach(|py| error_at(py, &e, &YEAR_NAMES).unwrap_or_else(|x| x))
                })
        }

        /// Tell the heat and the energy of a year from its degree days.
        #[pyfunction]
        #[pyo3(signature = (degree_days_year, ua, efficiency))]
        fn $dd(
            py: Python<'_>,
            degree_days_year: $t,
            ua: $t,
            efficiency: $t,
        ) -> PyResult<HeatingDegreeDays> {
            match whole_task::heating_energy_from_degree_days(degree_days_year, ua, efficiency) {
                Ok((heat, energy)) => Ok(HeatingDegreeDays {
                    heat_kwh: heat.to_f64(),
                    energy_kwh: energy.to_f64(),
                }),
                Err(e) => {
                    let names = ["degree_days_year", "ua", "efficiency", "out"];
                    Err(error_at(py, &e, &names)?)
                }
            }
        }
    };
}
precision!(heating_energy_year, heating_energy_from_degree_days, f64);
precision!(
    heating_energy_year_f32,
    heating_energy_from_degree_days_f32,
    f32
);

/// Adds the classes and the functions.
pub(super) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<HeatingYear>()?;
    module.add_class::<HeatingDegreeDays>()?;
    module.add_function(wrap_pyfunction!(heating_energy_year, module)?)?;
    module.add_function(wrap_pyfunction!(heating_energy_year_f32, module)?)?;
    module.add_function(wrap_pyfunction!(heating_energy_from_degree_days, module)?)?;
    module.add_function(wrap_pyfunction!(
        heating_energy_from_degree_days_f32,
        module
    )?)?;
    Ok(())
}
