# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors); route X values (`polyfit`, `corrcoef`, `linalg.solve`, `linalg.eigvals`) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: `integrate.quad`, `integrate.solve_ivp`, `linalg.expm`; source not read |
| The papers and method descriptions in `spec/*.yaml` | as published | papers, guides, handbooks, standards (cite, no text or table copied) | text | the sources of the methods; not read for the seed (`read: none`) |

The Rust code is written new from the mathematics of the methods: the closed form of the
integral of a daily sine, the exact solution of a linear ODE with constant inputs, the matrix
exponential of a 2 x 2 matrix with real eigenvalues by divided differences, least squares in the
logarithms. The forms of the Met Office degree-day method, of Erbs (with `a = 1.698`), of the
Sherman-Grimsrud and the enhanced infiltration models and of the superposition with an interaction
factor were written from memory of their public descriptions (`PLAN.md`, adjustment 3). A later row
that reads a source adds it here as read first.

The oracle Python environment of the owner (owner approval 2026-11-30) also holds `fluids`, `ht`,
`gsw`, `acoustics` and `miepython`; the generator of this crate does not import them. No code of
another building-energy library (for example EnergyPlus, OpenStudio, a degree-day package) was read
or copied. scipy and numpy were called for values only; their source was not read.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library or of Numerical Recipes, and did not read the source of scipy or numpy, while writing this
repository. Nothing was downloaded.
