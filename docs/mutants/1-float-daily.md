Not caught before this row: 17; killed by this row: 14 (the `>=` of power_law_fit counts as equivalent); listed as equivalent: 3.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/daily.rs` `hdd_met_office`, test `t_min < base` | `<` to `<=` | At `t_min == base` the branch gives `0.25 * (base - t_min)`, which is `+0`, the same bits as `T::ZERO`. |
| `src/daily.rs` `cdd_met_office`, test `t_max > base` | `>` to `>=` | At `t_max == base` the branch gives `0.25 * (t_max - base)`, which is `+0`, the same bits as `T::ZERO`. |
| `src/fit.rs` `power_law_fit`, `ratio > T::ONE` | `>` to `>=` | At `ratio == 1` both branches give 1. |
| `src/power_law.rs` `power_law_flow`, `dp > T::ZERO` in the `mag > 0` branch | `>` to `>=` | That branch runs only when `dp.abs() > 0`, so `dp` is never 0 there. |

The table has four rows because the `>=` mutant of `power_law_fit` is separate from the `==` mutant; the counts in the first line count mutants by their group in the task list (one `fit.rs` line holds two mutants, of which `==` is killed).
