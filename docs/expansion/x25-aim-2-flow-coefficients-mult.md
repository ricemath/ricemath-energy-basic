# X25: AIM-2 flow coefficients and multi-zone stack effect

Row: ENERGY-X25-AIM-2-FLOW-COEFFICIENTS-MULT-RS. Source of the request: `PLAN.md` line 59
(2026-12-09 list of later work): "the AIM-2 flow coefficients, the stack effect of multi-zone buildings".

## Result per function

| Item | Status | Evidence / reason |
|---|---|---|
| Multi-zone stack effect (flow through several leaks at different heights) | already present | `src/power_law.rs`: `neutral_level` (line 451) finds the neutral level of a set of leaks given as `[z, c, n]`; `stack_flows` (line 515 doc example) writes the flow of each leak and the total into the building. |
| AIM-2 flow coefficients | left out | See below. No function was built in this row. |

No new public function was added to the crate by this row. No source file, test, fixture or spec was changed.

## Why AIM-2 is left out

1. **No source text on this machine.** The AIM-2 model is a published model (Walker and Wilson, LBL). Its
   method text is not in the sources listed in `PROVENANCE.md` (mpmath, numpy and scipy documentation). AGENTS.md
   section 1 allows only those sources for the methods. Writing the equations from memory would be a
   `read: none` citation of a method whose exact form cannot be checked here.
2. **The coefficients are design-code tables.** AIM-2 flow coefficients are set by building type and
   leakage distribution. Owner decision D13 (AGENTS.md section 5.3) forbids copying such tables into the
   crate: a coefficient is a caller input.
3. **No independent reference values.** The fixture rule (AGENTS.md section 2) forbids typing fixture
   values by hand, and `tools/oracle/` may not be changed by a row. Without a generator entry the new
   functions could not be checked against independent values with a named source, as the task requires.

## What would unblock AIM-2

- The published AIM-2 paper or report placed in `docs/sources/` with a `PROVENANCE.md` row (licence checked).
- A generator entry in `tools/oracle/formulas.py` for the flow equations, so the fixtures come from the generator.
- A decision on whether the caller passes the coefficients (D13 says yes).

## Notes for later language tasks

Only `stack_flows` and `neutral_level` are the multi-zone stack effect. Other languages should bind those,
not a new AIM-2 function, until the blockers above are resolved.

Go: this file lists nothing built for this part.
C and wasm/JavaScript/TypeScript: this file lists nothing built for this part.

<<<<<<< HEAD
Ada and Perl: neutral_level and stack_flows are built in Rust. Perl binds them (perl/lib/Math/RiceMath/EnergyBasic.pm). Ada has no binding (ada/src has no neutral_level or stack_flows). No Ada port was made under this row because ada/ is outside its allowed scope. No AIM-2 function is built for Ada or Perl.
=======
Python (ctypes and pyo3): this file lists nothing built for this part.
MATLAB/Octave and Excel (Office.js and XLL): this file lists nothing built for this part.
>>>>>>> ef998f2d09fe9f0fcf6962f03acc6b421e376882
