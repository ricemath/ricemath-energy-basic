//! A thermal network of `N` nodes, each with a heat capacity, linked to each other and to
//! one outside temperature by conductances: `c_i dT_i/dt = g_out_i (t_out - T_i) +
//! sum_j g_ij (T_j - T_i) + q_i`.
//!
//! The exact step uses the eigenvalues of the symmetric matrix `C^-1/2 K C^-1/2` by cyclic
//! Jacobi rotations; the Crank-Nicolson step and the steady state use Gaussian elimination
//! of a symmetric positive definite matrix. Both are textbook linear algebra (no source
//! text was read; locator missing). Nothing is allocated; the matrices are on the stack
//! (`N * N` values), so keep `N` small on small targets.

use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

/// A network of `N` thermal nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RcNetwork<T, const N: usize> {
    /// Heat capacity of each node (J/K), greater than 0.
    pub capacitance: [T; N],
    /// Conductance from each node to the outside (W/K), at least 0.
    pub g_out: [T; N],
    /// Conductance between the nodes `i` and `j` (W/K): symmetric, at least 0, zero diagonal.
    pub g: [[T; N]; N],
}

type Matrix<T, const N: usize> = [[T; N]; N];

fn at<T: Float, const N: usize>(m: &Matrix<T, N>, i: usize, j: usize) -> T {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(T::NAN)
}

fn put<T: Float, const N: usize>(m: &mut Matrix<T, N>, i: usize, j: usize, v: T) {
    if let Some(x) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

fn item<T: Float, const N: usize>(v: &[T; N], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::NAN)
}

fn check_net<T: Float, const N: usize>(net: &RcNetwork<T, N>) -> Result<(), Error> {
    if N == 0 {
        return Err(Error::InvalidInput {
            name: "net",
            reason: "must have at least one node",
        });
    }
    for &c in &net.capacitance {
        check("capacitance", c, Rule::Positive)?;
    }
    for &g in &net.g_out {
        check("g_out", g, Rule::NonNegative)?;
    }
    for i in 0..N {
        for j in 0..N {
            let v = at(&net.g, i, j);
            check("g", v, Rule::NonNegative)?;
            let mirror = at(&net.g, j, i);
            if (v - mirror).abs() > T::ZERO || (i == j && v > T::ZERO) {
                return Err(Error::InvalidInput {
                    name: "g",
                    reason: "must be symmetric with a zero diagonal",
                });
            }
        }
    }
    Ok(())
}

fn check_all<T: Float, const N: usize>(name: &'static str, v: &[T; N]) -> Result<(), Error> {
    v.iter().try_for_each(|&x| check(name, x, Rule::Finite))
}

/// Refuses a network in which a node has no path of positive conductances to the outside.
fn check_paths<T: Float, const N: usize>(net: &RcNetwork<T, N>) -> Result<(), Error> {
    let mut reached = net.g_out.map(|g| g > T::ZERO);
    for _ in 0..N {
        let before = reached;
        for (flag, row) in reached.iter_mut().zip(&net.g) {
            *flag |= row.iter().zip(&before).any(|(&g, &r)| r && g > T::ZERO);
        }
    }
    if reached.iter().all(|&r| r) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "a node has no path to the outside",
        })
    }
}

/// The matrix `K` of the conductances: `C du/dt = q - K u` with `u = T - t_out`.
fn conductance<T: Float, const N: usize>(net: &RcNetwork<T, N>) -> Matrix<T, N> {
    let mut k = [[T::ZERO; N]; N];
    for i in 0..N {
        let mut diagonal = item(&net.g_out, i);
        for j in 0..N {
            let g = at(&net.g, i, j);
            diagonal = diagonal + g;
            put(&mut k, i, j, -g);
        }
        put(&mut k, i, i, diagonal);
    }
    k
}

/// Solves `a x = b` for a symmetric positive definite `a` (no pivoting is needed).
fn solve<T: Float, const N: usize>(mut a: Matrix<T, N>, mut b: [T; N]) -> [T; N] {
    for p in 0..N {
        for i in p + 1..N {
            let factor = at(&a, i, p) / at(&a, p, p);
            for j in p..N {
                let v = at(&a, i, j) - factor * at(&a, p, j);
                put(&mut a, i, j, v);
            }
            let v = item(&b, i) - factor * item(&b, p);
            if let Some(x) = b.get_mut(i) {
                *x = v;
            }
        }
    }
    let mut x = [T::ZERO; N];
    for i in (0..N).rev() {
        let mut sum = item(&b, i);
        for j in i + 1..N {
            sum = sum - at(&a, i, j) * item(&x, j);
        }
        let v = sum / at(&a, i, i);
        if let Some(slot) = x.get_mut(i) {
            *slot = v;
        }
    }
    x
}

/// Rotates the columns `p` and `q` of `m` by the cosine `c` and the sine `s`.
fn rotate<T: Float, const N: usize>(m: &mut Matrix<T, N>, p: usize, q: usize, c: T, s: T) {
    for row in m {
        let a = item(row, p);
        let b = item(row, q);
        if let Some(x) = row.get_mut(p) {
            *x = c * a - s * b;
        }
        if let Some(x) = row.get_mut(q) {
            *x = s * a + c * b;
        }
    }
}

/// The eigenvalues and eigenvectors (columns) of a symmetric matrix, by Jacobi rotations.
fn eigen<T: Float, const N: usize>(mut a: Matrix<T, N>) -> ([T; N], Matrix<T, N>) {
    let mut v = [[T::ZERO; N]; N];
    for i in 0..N {
        put(&mut v, i, i, T::ONE);
    }
    for _sweep in 0..60 {
        let mut rotated = false;
        for p in 0..N {
            for q in p + 1..N {
                let off = at(&a, p, q);
                let size = at(&a, p, p).abs().sqrt() * at(&a, q, q).abs().sqrt();
                if off.abs() <= T::EPSILON * size || off.abs() < T::MIN_POSITIVE {
                    continue;
                }
                rotated = true;
                let theta = (at(&a, q, q) - at(&a, p, p)) / (T::TWO * off);
                let root = theta.abs() + (theta * theta + T::ONE).sqrt();
                let t = if theta < T::ZERO { -T::ONE } else { T::ONE } / root;
                let c = T::ONE / (t * t + T::ONE).sqrt();
                let s = t * c;
                let app = at(&a, p, p) - t * off;
                let aqq = at(&a, q, q) + t * off;
                rotate(&mut a, p, q, c, s);
                for j in 0..N {
                    let x = at(&a, j, p);
                    let y = at(&a, j, q);
                    put(&mut a, p, j, x);
                    put(&mut a, q, j, y);
                }
                put(&mut a, p, p, app);
                put(&mut a, q, q, aqq);
                put(&mut a, p, q, T::ZERO);
                put(&mut a, q, p, T::ZERO);
                rotate(&mut v, p, q, c, s);
            }
        }
        if !rotated {
            break;
        }
    }
    let mut values = [T::ZERO; N];
    for (i, value) in values.iter_mut().enumerate() {
        *value = at(&a, i, i);
    }
    (values, v)
}

/// The matrix `C^-1/2 K C^-1/2`.
fn scaled<T: Float, const N: usize>(net: &RcNetwork<T, N>) -> Matrix<T, N> {
    let k = conductance(net);
    let root = net.capacitance.map(Float::sqrt);
    let mut s = [[T::ZERO; N]; N];
    for i in 0..N {
        for j in 0..N {
            put(&mut s, i, j, at(&k, i, j) / item(&root, i) / item(&root, j));
        }
    }
    s
}

fn finite_all<T: Float, const N: usize>(v: [T; N]) -> Result<[T; N], Error> {
    for &x in &v {
        finite(x, "overflow")?;
    }
    Ok(v)
}

fn check_step<T: Float, const N: usize>(
    net: &RcNetwork<T, N>,
    dt: T,
    state: &[T; N],
    t_out: T,
    heat: &[T; N],
) -> Result<(), Error> {
    check_net(net)?;
    check("dt", dt, Rule::NonNegative)?;
    check_all("state", state)?;
    check("t_out", t_out, Rule::Finite)?;
    check_all("heat", heat)
}

/// The steady temperatures of the nodes.
///
/// # Usage
///
/// `t_out` is the outside temperature and `heat` the heat flow into each node (W), all
/// finite. Every node needs a path of positive conductances to the outside.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field or argument (`net` for `N = 0`);
/// [`Error::NoValue`] means a node has no path to the outside or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_steady};
/// let net = RcNetwork { capacitance: [1.0_f64; 3], g_out: [2.0, 0.0, 0.0],
///     g: [[0.0, 2.0, 0.0], [2.0, 0.0, 2.0], [0.0, 2.0, 0.0]] };
/// let t = rc_network_steady(&net, 0.0, &[0.0, 0.0, 4.0]).unwrap();
/// assert!((t[2] - 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::two_node_steady`] for two nodes.
///
/// # References
///
/// - Method: `docs/methods/rc_network.md#rc_network_steady`.
/// - Kind: derived; no outside source is named.
pub fn rc_network_steady<T: Float, const N: usize>(
    net: &RcNetwork<T, N>,
    t_out: T,
    heat: &[T; N],
) -> Result<[T; N], Error> {
    check_net(net)?;
    check("t_out", t_out, Rule::Finite)?;
    check_all("heat", heat)?;
    check_paths(net)?;
    finite_all(solve(conductance(net), *heat).map(|u| t_out + u))
}

/// The time constants of the network (s), the longest first.
///
/// # Usage
///
/// They are the reciprocals of the eigenvalues of `C^-1 K`. Every node needs a path to the
/// outside. In `f32` a network with very different time constants loses accuracy.
///
/// # Errors
///
/// As [`rc_network_steady`].
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_time_constants};
/// let net = RcNetwork { capacitance: [6.0_f64, 8.0], g_out: [2.0, 2.0], g: [[0.0; 2]; 2] };
/// let tau = rc_network_time_constants(&net).unwrap();
/// assert!((tau[0] - 4.0).abs() < 1e-12 && (tau[1] - 3.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`crate::two_node_time_constants`] for two nodes.
///
/// # References
///
/// - Method: `docs/methods/rc_network.md#rc_network_time_constants`.
/// - Kind: derived; no outside source is named.
pub fn rc_network_time_constants<T: Float, const N: usize>(
    net: &RcNetwork<T, N>,
) -> Result<[T; N], Error> {
    check_net(net)?;
    check_paths(net)?;
    let (values, _) = eigen(scaled(net));
    let mut tau = values.map(|x| T::ONE / x);
    tau.sort_unstable_by(|a, b| b.partial_cmp(a).unwrap_or(core::cmp::Ordering::Equal));
    if tau.iter().any(|&x| x <= T::ZERO) {
        return Err(Error::NoValue {
            reason: "the network is numerically singular",
        });
    }
    finite_all(tau)
}

/// The node temperatures after `dt` by the exact solution (matrix exponential).
///
/// # Usage
///
/// `state` holds the temperatures at the start; `t_out` and `heat` (W) are constant over
/// `dt >= 0` (s). A node without a path to the outside is allowed. In `f32` a network with
/// very different time constants loses accuracy.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field or argument (`net` for `N = 0`);
/// [`Error::NoValue`] means a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_step_exact};
/// let net = RcNetwork { capacitance: [1.0_f64; 3], g_out: [0.0; 3], g: [[0.0; 3]; 3] };
/// let t = rc_network_step_exact(&net, 2.0, &[1.0, 2.0, 3.0], 0.0, &[1.0; 3]).unwrap();
/// assert_eq!(t, [3.0, 4.0, 5.0]);
/// ```
///
/// # See also
///
/// [`rc_network_step_cn`]; [`crate::two_node_step`] for two nodes.
///
/// # References
///
/// - Method: `docs/methods/rc_network.md#rc_network_step_exact`.
/// - Kind: derived; no outside source is named.
pub fn rc_network_step_exact<T: Float, const N: usize>(
    net: &RcNetwork<T, N>,
    dt: T,
    state: &[T; N],
    t_out: T,
    heat: &[T; N],
) -> Result<[T; N], Error> {
    check_step(net, dt, state, t_out, heat)?;
    let (values, v) = eigen(scaled(net));
    let root = net.capacitance.map(Float::sqrt);
    let mut y = [T::ZERO; N];
    // In each mode z: z1 = exp(-lambda dt) z0 + (1 - exp(-lambda dt)) / lambda * source.
    for (mode, &lambda) in values.iter().enumerate() {
        let mut start = T::ZERO;
        let mut source = T::ZERO;
        for i in 0..N {
            let e = at(&v, i, mode);
            start = start + e * item(&root, i) * (item(state, i) - t_out);
            source = source + e * item(heat, i) / item(&root, i);
        }
        let x = if lambda > T::ZERO {
            lambda * dt
        } else {
            T::ZERO
        };
        let gain = if x > T::ZERO {
            -(-x).exp_m1() / x
        } else {
            T::ONE
        };
        let z = (-x).exp() * start + gain * dt * source;
        for (i, out) in y.iter_mut().enumerate() {
            *out = *out + at(&v, i, mode) * z;
        }
    }
    for (out, &r) in y.iter_mut().zip(&root) {
        *out = t_out + *out / r;
    }
    finite_all(y)
}

/// The node temperatures after `dt` by the Crank-Nicolson (trapezoidal) scheme.
///
/// # Usage
///
/// The inputs are those of [`rc_network_step_exact`]. The scheme is second order; a step
/// much longer than the shortest time constant makes it oscillate.
///
/// # Errors
///
/// As [`rc_network_step_exact`].
///
/// # Examples
///
/// ```
/// use ricemath_energy_basic::rc_network::{RcNetwork, rc_network_step_cn};
/// let net = RcNetwork { capacitance: [1.0_f64], g_out: [2.0], g: [[0.0]] };
/// assert_eq!(rc_network_step_cn(&net, 1.0, &[4.0], 0.0, &[0.0]).unwrap(), [0.0]);
/// ```
///
/// # See also
///
/// [`rc_network_step_exact`].
///
/// # References
///
/// - Method: `docs/methods/rc_network.md#rc_network_step_cn`.
/// - Kind: derived; no outside source is named.
pub fn rc_network_step_cn<T: Float, const N: usize>(
    net: &RcNetwork<T, N>,
    dt: T,
    state: &[T; N],
    t_out: T,
    heat: &[T; N],
) -> Result<[T; N], Error> {
    check_step(net, dt, state, t_out, heat)?;
    let k = conductance(net);
    let mut left = [[T::ZERO; N]; N];
    let mut right = [T::ZERO; N];
    for (i, slot) in right.iter_mut().enumerate() {
        let mut flow = item(heat, i);
        for j in 0..N {
            flow = flow - at(&k, i, j) * (item(state, j) - t_out);
            put(&mut left, i, j, T::HALF * dt * at(&k, i, j));
        }
        let v = at(&left, i, i) + item(&net.capacitance, i);
        put(&mut left, i, i, v);
        *slot = dt * flow;
    }
    let mut out = solve(left, right);
    for (x, &start) in out.iter_mut().zip(state) {
        *x = start + *x;
    }
    finite_all(out)
}

#[rustfmt::skip]
#[path = "generated/rc_network.rs"]
mod forms;
pub use forms::*;
