//! The 5R1C model of ISO 13790 and the N-node network.

use super::{error_at, reals_f32, reals_f64};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_energy_basic::Error;
use ricemath_energy_basic::iso13790::{self, FiveRoneC as Building, FiveRoneCInput as Input};
use ricemath_energy_basic::rc_network::{self, RcNetwork as Network};

/// Makes a frozen class of float fields.
macro_rules! record {
    ($(#[$lint:meta])* $doc:literal, $name:ident, $($f:ident),+) => {
        #[doc = $doc]
        #[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
        #[derive(Debug, PartialEq)]
        pub(super) struct $name {
            $(#[doc = stringify!($f)] $f: f64,)+
        }
        #[pymethods]
        $(#[$lint])*
        impl $name {
            #[new]
            #[pyo3(signature = ($($f),+))]
            const fn new($($f: f64),+) -> Self {
                Self { $($f),+ }
            }
        }
    };
}

/// Extracts `N` named float arguments from Python positional and keyword arguments.
fn extract_named_f64<const N: usize>(
    cls: &str,
    names: &[&str; N],
    args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<[f64; N]> {
    if args.len() > N {
        return Err(PyTypeError::new_err(format!(
            "{cls}() takes {N} positional arguments but {} were given",
            args.len()
        )));
    }
    let mut values = [None; N];
    for (slot, item) in values.iter_mut().zip(args.iter()) {
        *slot = Some(item.extract::<f64>()?);
    }
    if let Some(map) = kwargs {
        for (key, value) in map.iter() {
            let name: String = key.extract()?;
            let Some(pos) = names.iter().position(|&expected| expected == name) else {
                return Err(PyTypeError::new_err(format!(
                    "{cls}() got an unexpected keyword argument '{name}'"
                )));
            };
            let Some(slot) = values.get_mut(pos) else {
                return Err(PyTypeError::new_err(format!(
                    "{cls}() got an unexpected keyword argument '{name}'"
                )));
            };
            if slot.is_some() {
                return Err(PyTypeError::new_err(format!(
                    "{cls}() got multiple values for argument '{name}'"
                )));
            }
            *slot = Some(value.extract::<f64>()?);
        }
    }
    let mut out = [0.0; N];
    for ((dst, src), &name) in out.iter_mut().zip(values).zip(names.iter()) {
        let Some(v) = src else {
            return Err(PyTypeError::new_err(format!(
                "{cls}() missing required argument '{name}'"
            )));
        };
        *dst = v;
    }
    Ok(out)
}

/// A 5R1C building.
#[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
pub(super) struct FiveRoneC {
    /// `h_ve`
    h_ve: f64,
    /// `h_is`
    h_is: f64,
    /// `h_w`
    h_w: f64,
    /// `h_ms`
    h_ms: f64,
    /// `h_em`
    h_em: f64,
    /// `c_m`
    c_m: f64,
}

#[pymethods]
impl FiveRoneC {
    #[new]
    #[pyo3(
        signature = (*args, **kwargs),
        text_signature = "(h_ve, h_is, h_w, h_ms, h_em, c_m)"
    )]
    fn new(args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        const NAMES: [&str; 6] = ["h_ve", "h_is", "h_w", "h_ms", "h_em", "c_m"];
        let [h_ve, air_surface, h_w, mass_surface, h_em, c_m] =
            extract_named_f64("FiveRoneC", &NAMES, args, kwargs)?;
        Ok(Self {
            h_ve,
            h_is: air_surface,
            h_w,
            h_ms: mass_surface,
            h_em,
            c_m,
        })
    }
}
record!(
    "The inputs of one 5R1C step.",
    FiveRoneCInput,
    t_sup,
    t_ext,
    phi_air,
    phi_surface,
    phi_mass
);
record!(
    "The result of one 5R1C step.",
    FiveRoneCState,
    mass_end,
    mass_mean,
    surface,
    air
);

/// An N-node network: capacitances, outside and node-to-node conductances.
#[pyclass(frozen, eq, get_all, module = "pyrmathenergybasic._native_pyo3")]
#[derive(Debug, PartialEq)]
pub(super) struct RcNetwork {
    /// The heat capacity of each node.
    capacitance: Vec<f64>,
    /// The conductance of each node to the outside.
    g_out: Vec<f64>,
    /// The conductances between the nodes.
    g: Vec<Vec<f64>>,
}

#[pymethods]
impl RcNetwork {
    #[new]
    #[pyo3(signature = (capacitance, g_out, g))]
    const fn new(capacitance: Vec<f64>, g_out: Vec<f64>, g: Vec<Vec<f64>>) -> Self {
        Self {
            capacitance,
            g_out,
            g,
        }
    }
}

/// Makes the array of one value per node.
fn per_node<T: Copy, const N: usize>(name: &str, values: &[T]) -> PyResult<[T; N]> {
    <[T; N]>::try_from(values)
        .map_err(|_| PyValueError::new_err(format!("{name} must have one value per node")))
}

/// Calls a generic network function with the node count as a constant.
macro_rules! dispatch {
    ($py:expr, $n:expr, $f:ident, $names:expr, ($($arg:expr),*)) => {
        match $n {
            1 => $f::<1>($($arg),*), 2 => $f::<2>($($arg),*), 3 => $f::<3>($($arg),*),
            4 => $f::<4>($($arg),*), 5 => $f::<5>($($arg),*), 6 => $f::<6>($($arg),*),
            7 => $f::<7>($($arg),*), 8 => $f::<8>($($arg),*),
            _ => {
                let e = Error::InvalidInput { name: "n", reason: "the node count is not in 1 to 8" };
                Err(error_at($py, &e, $names)?)
            }
        }
    };
}

pub(super) use wide::add as add_f64;

/// The functions in `f64`.
mod wide {
    use super::{
        Bound, Building, Error, FiveRoneCState, Input, Network, PyAny, PyAnyMethods, PyModule,
        PyModuleMethods, PyResult, PyTuple, Python, error_at, iso13790, per_node, pyfunction,
        rc_network, reals_f64, wrap_pyfunction,
    };

    fn field(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<f64> {
        obj.getattr(name)?.extract()
    }

    fn parts(b: &Bound<'_, PyAny>, i: &Bound<'_, PyAny>) -> PyResult<(Building<f64>, Input<f64>)> {
        Ok((
            Building {
                h_ve: field(b, "h_ve")?,
                h_is: field(b, "h_is")?,
                h_w: field(b, "h_w")?,
                h_ms: field(b, "h_ms")?,
                h_em: field(b, "h_em")?,
                c_m: field(b, "c_m")?,
            },
            Input {
                t_sup: field(i, "t_sup")?,
                t_ext: field(i, "t_ext")?,
                phi_air: field(i, "phi_air")?,
                phi_surface: field(i, "phi_surface")?,
                phi_mass: field(i, "phi_mass")?,
            },
        ))
    }

    /// Return the state after one Crank-Nicolson step.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs))]
    fn iso13790_5r1c_step_cn(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f64,
        mass: f64,
        inputs: &Bound<'_, PyAny>,
    ) -> PyResult<FiveRoneCState> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_step_cn(&b, dt, mass, &i)) {
            Ok(s) => Ok(FiveRoneCState::new(
                s.mass_end,
                s.mass_mean,
                s.surface,
                s.air,
            )),
            Err(e) => Err(error_at(
                py,
                &e,
                &["building", "dt", "mass", "input", "out"],
            )?),
        }
    }

    /// Return the state after one exact step.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs))]
    fn iso13790_5r1c_step_exact(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f64,
        mass: f64,
        inputs: &Bound<'_, PyAny>,
    ) -> PyResult<FiveRoneCState> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_step_exact(&b, dt, mass, &i)) {
            Ok(s) => Ok(FiveRoneCState::new(
                s.mass_end,
                s.mass_mean,
                s.surface,
                s.air,
            )),
            Err(e) => Err(error_at(
                py,
                &e,
                &["building", "dt", "mass", "input", "out"],
            )?),
        }
    }

    /// Return the heat flow that holds the air at `set_air`.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs, set_air))]
    fn iso13790_5r1c_demand_cn(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f64,
        mass: f64,
        inputs: &Bound<'_, PyAny>,
        set_air: f64,
    ) -> PyResult<f64> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_demand_cn(&b, dt, mass, &i, set_air)) {
            Ok(v) => Ok(v),
            Err(e) => {
                let names = ["building", "dt", "mass", "input", "set_air", "out"];
                Err(error_at(py, &e, &names)?)
            }
        }
    }

    /// Return the (air, surface, mass) shares of the gains.
    #[pyfunction]
    #[pyo3(signature = (phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface))]
    fn iso13790_gain_split(
        py: Python<'_>,
        phi_int: f64,
        phi_sol: f64,
        air_fraction: f64,
        a_m: f64,
        a_t: f64,
        h_w: f64,
        h_surface: f64,
    ) -> PyResult<(f64, f64, f64)> {
        match iso13790::iso13790_gain_split(
            phi_int,
            phi_sol,
            air_fraction,
            a_m,
            a_t,
            h_w,
            h_surface,
        ) {
            Ok([a, b, c]) => Ok((a, b, c)),
            Err(e) => {
                let names = [
                    "phi_int",
                    "phi_sol",
                    "air_fraction",
                    "a_m",
                    "a_t",
                    "h_w",
                    "h_surface",
                    "out",
                ];
                Err(error_at(py, &e, &names)?)
            }
        }
    }

    /// The network values, flat, in the order capacitance, outside, matrix.
    struct Flat {
        capacitance: Vec<f64>,
        g_out: Vec<f64>,
        g: Vec<Vec<f64>>,
    }

    fn flat(net: &Bound<'_, PyAny>) -> PyResult<Flat> {
        let g = net.getattr("g")?;
        Ok(Flat {
            capacitance: reals_f64(&net.getattr("capacitance")?)?,
            g_out: reals_f64(&net.getattr("g_out")?)?,
            g: g.try_iter()?
                .map(|row| reals_f64(&row?))
                .collect::<PyResult<_>>()?,
        })
    }

    fn network<const N: usize>(flat: &Flat) -> PyResult<Network<f64, N>> {
        let g_out = per_node("g_out", &flat.g_out)?;
        let rows: [&Vec<f64>; N] = per_node("g", &flat.g.iter().collect::<Vec<_>>())?;
        let mut g = [[0.0; N]; N];
        for (slot, row) in g.iter_mut().zip(rows) {
            *slot = per_node("g", row)?;
        }
        Ok(Network {
            capacitance: per_node("capacitance", &flat.capacitance)?,
            g_out,
            g,
        })
    }

    fn tuple<'py, const N: usize>(
        py: Python<'py>,
        result: Result<[f64; N], Error>,
        names: &[&str],
    ) -> PyResult<Bound<'py, PyTuple>> {
        match result {
            Ok(v) => PyTuple::new(py, v),
            Err(e) => Err(error_at(py, &e, names)?),
        }
    }

    fn steady<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        t_out: f64,
        heat: &[f64],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let heat = per_node("heat", heat)?;
        let result = py.detach(|| rc_network::rc_network_steady(&net, t_out, &heat));
        tuple(
            py,
            result,
            &["n", "capacitance", "g_out", "g", "t_out", "heat", "out"],
        )
    }

    fn tau<'py, const N: usize>(py: Python<'py>, flat: &Flat) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let result = py.detach(|| rc_network::rc_network_time_constants(&net));
        tuple(py, result, &["n", "capacitance", "g_out", "g", "out"])
    }

    /// Return the steady node temperatures.
    #[pyfunction]
    #[pyo3(signature = (net, t_out, heat))]
    fn rc_network_steady<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        t_out: f64,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, heat) = (flat(net)?, reals_f64(heat)?);
        let names = ["n", "capacitance", "g_out", "g", "t_out", "heat", "out"];
        dispatch!(
            py,
            flat.capacitance.len(),
            steady,
            &names,
            (py, &flat, t_out, &heat)
        )
    }

    /// Return the time constants, the longest first.
    #[pyfunction]
    #[pyo3(signature = (net))]
    fn rc_network_time_constants<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let flat = flat(net)?;
        let names = ["n", "capacitance", "g_out", "g", "out"];
        dispatch!(py, flat.capacitance.len(), tau, &names, (py, &flat))
    }

    fn exact<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        dt: f64,
        state: &[f64],
        t_out: f64,
        heat: &[f64],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let state = per_node("state", state)?;
        let heat = per_node("heat", heat)?;
        let result =
            py.detach(|| rc_network::rc_network_step_exact(&net, dt, &state, t_out, &heat));
        tuple(
            py,
            result,
            &[
                "n",
                "capacitance",
                "g_out",
                "g",
                "dt",
                "state",
                "t_out",
                "heat",
                "out",
            ],
        )
    }

    /// Return the node temperatures after one exact step.
    #[pyfunction]
    #[pyo3(signature = (net, dt, state, t_out, heat))]
    fn rc_network_step_exact<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        dt: f64,
        state: &Bound<'py, PyAny>,
        t_out: f64,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, state, heat) = (flat(net)?, reals_f64(state)?, reals_f64(heat)?);
        let names = [
            "n",
            "capacitance",
            "g_out",
            "g",
            "dt",
            "state",
            "t_out",
            "heat",
            "out",
        ];
        dispatch!(
            py,
            flat.capacitance.len(),
            exact,
            &names,
            (py, &flat, dt, &state, t_out, &heat)
        )
    }

    fn cn<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        dt: f64,
        state: &[f64],
        t_out: f64,
        heat: &[f64],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let state = per_node("state", state)?;
        let heat = per_node("heat", heat)?;
        let result = py.detach(|| rc_network::rc_network_step_cn(&net, dt, &state, t_out, &heat));
        tuple(
            py,
            result,
            &[
                "n",
                "capacitance",
                "g_out",
                "g",
                "dt",
                "state",
                "t_out",
                "heat",
                "out",
            ],
        )
    }

    /// Return the node temperatures after one Crank-Nicolson step.
    #[pyfunction]
    #[pyo3(signature = (net, dt, state, t_out, heat))]
    fn rc_network_step_cn<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        dt: f64,
        state: &Bound<'py, PyAny>,
        t_out: f64,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, state, heat) = (flat(net)?, reals_f64(state)?, reals_f64(heat)?);
        let names = [
            "n",
            "capacitance",
            "g_out",
            "g",
            "dt",
            "state",
            "t_out",
            "heat",
            "out",
        ];
        dispatch!(
            py,
            flat.capacitance.len(),
            cn,
            &names,
            (py, &flat, dt, &state, t_out, &heat)
        )
    }

    /// Adds the functions.
    pub(in super::super) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add_function(wrap_pyfunction!(iso13790_5r1c_step_cn, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_5r1c_step_exact, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_5r1c_demand_cn, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_gain_split, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_steady, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_time_constants, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_step_exact, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_step_cn, module)?)?;
        Ok(())
    }
}

pub(super) use narrow::add as add_f32;

/// The functions in `f32`.
mod narrow {
    use super::{
        Bound, Building, Error, FiveRoneCState, Input, Network, PyAny, PyAnyMethods, PyModule,
        PyModuleMethods, PyResult, PyTuple, Python, error_at, iso13790, per_node, pyfunction,
        rc_network, reals_f32, wrap_pyfunction,
    };

    fn field(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<f32> {
        obj.getattr(name)?.extract()
    }

    fn parts(b: &Bound<'_, PyAny>, i: &Bound<'_, PyAny>) -> PyResult<(Building<f32>, Input<f32>)> {
        Ok((
            Building {
                h_ve: field(b, "h_ve")?,
                h_is: field(b, "h_is")?,
                h_w: field(b, "h_w")?,
                h_ms: field(b, "h_ms")?,
                h_em: field(b, "h_em")?,
                c_m: field(b, "c_m")?,
            },
            Input {
                t_sup: field(i, "t_sup")?,
                t_ext: field(i, "t_ext")?,
                phi_air: field(i, "phi_air")?,
                phi_surface: field(i, "phi_surface")?,
                phi_mass: field(i, "phi_mass")?,
            },
        ))
    }

    /// Return the state after one Crank-Nicolson step.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs))]
    fn iso13790_5r1c_step_cn_f32(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f32,
        mass: f32,
        inputs: &Bound<'_, PyAny>,
    ) -> PyResult<FiveRoneCState> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_step_cn(&b, dt, mass, &i)) {
            Ok(s) => Ok(FiveRoneCState::new(
                f64::from(s.mass_end),
                f64::from(s.mass_mean),
                f64::from(s.surface),
                f64::from(s.air),
            )),
            Err(e) => Err(error_at(
                py,
                &e,
                &["building", "dt", "mass", "input", "out"],
            )?),
        }
    }

    /// Return the state after one exact step.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs))]
    fn iso13790_5r1c_step_exact_f32(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f32,
        mass: f32,
        inputs: &Bound<'_, PyAny>,
    ) -> PyResult<FiveRoneCState> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_step_exact(&b, dt, mass, &i)) {
            Ok(s) => Ok(FiveRoneCState::new(
                f64::from(s.mass_end),
                f64::from(s.mass_mean),
                f64::from(s.surface),
                f64::from(s.air),
            )),
            Err(e) => Err(error_at(
                py,
                &e,
                &["building", "dt", "mass", "input", "out"],
            )?),
        }
    }

    /// Return the heat flow that holds the air at `set_air`.
    #[pyfunction]
    #[pyo3(signature = (building, dt, mass, inputs, set_air))]
    fn iso13790_5r1c_demand_cn_f32(
        py: Python<'_>,
        building: &Bound<'_, PyAny>,
        dt: f32,
        mass: f32,
        inputs: &Bound<'_, PyAny>,
        set_air: f32,
    ) -> PyResult<f32> {
        let (b, i) = parts(building, inputs)?;
        match py.detach(|| iso13790::iso13790_5r1c_demand_cn(&b, dt, mass, &i, set_air)) {
            Ok(v) => Ok(v),
            Err(e) => {
                let names = ["building", "dt", "mass", "input", "set_air", "out"];
                Err(error_at(py, &e, &names)?)
            }
        }
    }

    /// Return the (air, surface, mass) shares of the gains.
    #[pyfunction]
    #[pyo3(signature = (phi_int, phi_sol, air_fraction, a_m, a_t, h_w, h_surface))]
    fn iso13790_gain_split_f32(
        py: Python<'_>,
        phi_int: f32,
        phi_sol: f32,
        air_fraction: f32,
        a_m: f32,
        a_t: f32,
        h_w: f32,
        h_surface: f32,
    ) -> PyResult<(f32, f32, f32)> {
        match iso13790::iso13790_gain_split(
            phi_int,
            phi_sol,
            air_fraction,
            a_m,
            a_t,
            h_w,
            h_surface,
        ) {
            Ok([a, b, c]) => Ok((a, b, c)),
            Err(e) => {
                let names = [
                    "phi_int",
                    "phi_sol",
                    "air_fraction",
                    "a_m",
                    "a_t",
                    "h_w",
                    "h_surface",
                    "out",
                ];
                Err(error_at(py, &e, &names)?)
            }
        }
    }

    /// The network values, flat, in the order capacitance, outside, matrix.
    struct Flat {
        capacitance: Vec<f32>,
        g_out: Vec<f32>,
        g: Vec<Vec<f32>>,
    }

    fn flat(net: &Bound<'_, PyAny>) -> PyResult<Flat> {
        let g = net.getattr("g")?;
        Ok(Flat {
            capacitance: reals_f32(&net.getattr("capacitance")?)?,
            g_out: reals_f32(&net.getattr("g_out")?)?,
            g: g.try_iter()?
                .map(|row| reals_f32(&row?))
                .collect::<PyResult<_>>()?,
        })
    }

    fn network<const N: usize>(flat: &Flat) -> PyResult<Network<f32, N>> {
        let g_out = per_node("g_out", &flat.g_out)?;
        let rows: [&Vec<f32>; N] = per_node("g", &flat.g.iter().collect::<Vec<_>>())?;
        let mut g = [[0.0; N]; N];
        for (slot, row) in g.iter_mut().zip(rows) {
            *slot = per_node("g", row)?;
        }
        Ok(Network {
            capacitance: per_node("capacitance", &flat.capacitance)?,
            g_out,
            g,
        })
    }

    fn tuple<'py, const N: usize>(
        py: Python<'py>,
        result: Result<[f32; N], Error>,
        names: &[&str],
    ) -> PyResult<Bound<'py, PyTuple>> {
        match result {
            Ok(v) => PyTuple::new(py, v),
            Err(e) => Err(error_at(py, &e, names)?),
        }
    }

    fn steady<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        t_out: f32,
        heat: &[f32],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let heat = per_node("heat", heat)?;
        let result = py.detach(|| rc_network::rc_network_steady(&net, t_out, &heat));
        tuple(
            py,
            result,
            &["n", "capacitance", "g_out", "g", "t_out", "heat", "out"],
        )
    }

    fn tau<'py, const N: usize>(py: Python<'py>, flat: &Flat) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let result = py.detach(|| rc_network::rc_network_time_constants(&net));
        tuple(py, result, &["n", "capacitance", "g_out", "g", "out"])
    }

    /// Return the steady node temperatures.
    #[pyfunction]
    #[pyo3(signature = (net, t_out, heat))]
    fn rc_network_steady_f32<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        t_out: f32,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, heat) = (flat(net)?, reals_f32(heat)?);
        let names = ["n", "capacitance", "g_out", "g", "t_out", "heat", "out"];
        dispatch!(
            py,
            flat.capacitance.len(),
            steady,
            &names,
            (py, &flat, t_out, &heat)
        )
    }

    /// Return the time constants, the longest first.
    #[pyfunction]
    #[pyo3(signature = (net))]
    fn rc_network_time_constants_f32<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let flat = flat(net)?;
        let names = ["n", "capacitance", "g_out", "g", "out"];
        dispatch!(py, flat.capacitance.len(), tau, &names, (py, &flat))
    }

    fn exact<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        dt: f32,
        state: &[f32],
        t_out: f32,
        heat: &[f32],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let state = per_node("state", state)?;
        let heat = per_node("heat", heat)?;
        let result =
            py.detach(|| rc_network::rc_network_step_exact(&net, dt, &state, t_out, &heat));
        tuple(
            py,
            result,
            &[
                "n",
                "capacitance",
                "g_out",
                "g",
                "dt",
                "state",
                "t_out",
                "heat",
                "out",
            ],
        )
    }

    /// Return the node temperatures after one exact step.
    #[pyfunction]
    #[pyo3(signature = (net, dt, state, t_out, heat))]
    fn rc_network_step_exact_f32<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        dt: f32,
        state: &Bound<'py, PyAny>,
        t_out: f32,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, state, heat) = (flat(net)?, reals_f32(state)?, reals_f32(heat)?);
        let names = [
            "n",
            "capacitance",
            "g_out",
            "g",
            "dt",
            "state",
            "t_out",
            "heat",
            "out",
        ];
        dispatch!(
            py,
            flat.capacitance.len(),
            exact,
            &names,
            (py, &flat, dt, &state, t_out, &heat)
        )
    }

    fn cn<'py, const N: usize>(
        py: Python<'py>,
        flat: &Flat,
        dt: f32,
        state: &[f32],
        t_out: f32,
        heat: &[f32],
    ) -> PyResult<Bound<'py, PyTuple>> {
        let net = network::<N>(flat)?;
        let state = per_node("state", state)?;
        let heat = per_node("heat", heat)?;
        let result = py.detach(|| rc_network::rc_network_step_cn(&net, dt, &state, t_out, &heat));
        tuple(
            py,
            result,
            &[
                "n",
                "capacitance",
                "g_out",
                "g",
                "dt",
                "state",
                "t_out",
                "heat",
                "out",
            ],
        )
    }

    /// Return the node temperatures after one Crank-Nicolson step.
    #[pyfunction]
    #[pyo3(signature = (net, dt, state, t_out, heat))]
    fn rc_network_step_cn_f32<'py>(
        py: Python<'py>,
        net: &Bound<'py, PyAny>,
        dt: f32,
        state: &Bound<'py, PyAny>,
        t_out: f32,
        heat: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        let (flat, state, heat) = (flat(net)?, reals_f32(state)?, reals_f32(heat)?);
        let names = [
            "n",
            "capacitance",
            "g_out",
            "g",
            "dt",
            "state",
            "t_out",
            "heat",
            "out",
        ];
        dispatch!(
            py,
            flat.capacitance.len(),
            cn,
            &names,
            (py, &flat, dt, &state, t_out, &heat)
        )
    }

    /// Adds the functions.
    pub(in super::super) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add_function(wrap_pyfunction!(iso13790_5r1c_step_cn_f32, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_5r1c_step_exact_f32, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_5r1c_demand_cn_f32, module)?)?;
        module.add_function(wrap_pyfunction!(iso13790_gain_split_f32, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_steady_f32, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_time_constants_f32, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_step_exact_f32, module)?)?;
        module.add_function(wrap_pyfunction!(rc_network_step_cn_f32, module)?)?;
        Ok(())
    }
}
