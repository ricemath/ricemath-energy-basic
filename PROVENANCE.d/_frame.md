# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors); route X values (`polyfit`, `corrcoef`, `linalg.solve`, `linalg.eigvals`) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: `integrate.quad`, `integrate.solve_ivp`, `linalg.expm`; source not read |
| P. Michalak, Energies 15(10):3709 (2022), Eqs. 1 to 11 | as published | CC BY 4.0 | text | network and Crank-Nicolson step of the room model (Eq. 11 of the paper has a misprint; our code is right) |
| P. Michalak, Energies 15(11):4175 (2022), https://doi.org/10.3390/en15114175 , Eqs. 9 to 11 | as published | CC BY 4.0 | text | split of the gains of the room model |
| NIST Technical Note 1297, Eq. (A-3) | as published | US government publication | text | uncertain forms (`_u`, `_propagate`) |
| The papers and method descriptions in `spec/*.yaml` | as published | papers, guides, handbooks, standards (cite, no text or table copied) | text | the sources of the methods; not read for the seed (`read: none`) |
<!-- parts -->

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

## Method citations

Each citation has a locator (`missing` in every row) and a `read` value. `none` means that no source text was read.

| Method | Spec | Source | Locator | Read |
|---|---|---|---|---|
| Daily degree days | [spec/daily.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/daily.yaml) | UK Met Office degree-day equations; CIBSE TM41, *Degree-days: theory and application* | missing | none |
| Hourly sums | [spec/series.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/series.yaml) | UK Met Office degree-day equations | missing | none |
| Sine degree days | [spec/sine.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/sine.yaml) | Baskerville, G. L. and Emin, P. (1969); Allen, J. C. (1976) | missing | none |
| Monthly degree days | [spec/monthly.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/monthly.yaml) | Erbs, D. G., Klein, S. A. and Beckman, W. A. (1983); Duffie, J. A. and Beckman, W. A., *Solar Engineering of Thermal Processes* | missing | none |
| Infiltration | [spec/infiltration.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/infiltration.yaml) | Sherman, M. H. and Grimsrud, D. T. (1980); ASHRAE Handbook, *Fundamentals*, chapter on ventilation and infiltration | missing | none |
| Flow superposition | [spec/power_law.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/power_law.yaml) | Walker, I. S. and Wilson, D. J. (1998); orifice and power-law relations | missing | none |
| Blower-door regression | [spec/fit.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/fit.yaml) | ASTM E779 and ISO 9972, fan pressurization test context; no claim of standards compliance | missing | none |
| Balance and energy | [spec/balance.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/balance.yaml) | degree-day energy mathematics | missing | none |
| 1R1C model | [spec/rc1.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/rc1.yaml) | exact linear first-order ODE solution | missing | none |
| Two-node models | [spec/rc2.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/rc2.yaml) | Sylvester's formula and divided differences for the matrix exponential | missing | none |
| Sine cutoffs | [spec/sine_cutoff.yaml](https://github.com/ricemath/ricemath-energy-basic/blob/main/spec/sine_cutoff.yaml) | supplied equations, no source text read | missing | none |

The validation tools mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) are in the table above. Their spec entries also say `read: none`; their locators describe validation routes.
