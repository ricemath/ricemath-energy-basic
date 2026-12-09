Mutants not caught before this row: 38; killed by this row: 12 (confirmed by a mutation run); listed as equivalent: 20; open: 6.

The counts come from a `cargo mutants` run on the head of this row (26 mutants still reported MISSED: 20 equivalent, 6 open).

| Location | Mutation | Reason |
|---|---|---|
| src/daily.rs line 272 (hdd_met_office) | `t_min < base` to `<=` | At `t_min == base` the branch gives `0.25 * (base - t_min)`, which is 0, the value of the else branch. |
| src/daily.rs line 323 (cdd_met_office) | `t_max > base` to `>=` | At `t_max == base` the branch gives `0.25 * (t_max - base)`, which is 0, the value of the else branch. |
| src/fit.rs line 148 (power_law_fit) | `ratio > 1` to `>=` | At `ratio == 1` the clamp returns 1, the same value as `ratio`. |
| src/fit.rs line 163 (degree) | `gap > 0` to `>=` | At `gap == 0` the code returns `gap`, which is zero, the same as the else value. |
| src/fit.rs line 197 (regress) | `ratio > 1` to `>=` | At `ratio == 1` the clamp returns 1, the same value as `ratio`. |
| src/fit.rs line 381 (variable_base_fit) | `grid_base - width > base_lo` to `>=` | At equality both branches give the same value, `base_lo`. |
| src/fit.rs line 386 (variable_base_fit) | `grid_base + width < base_hi` to `<=` | At equality both branches give the same value, `base_hi`. |
| src/infiltration.rs line 321 (ach_from_decay_series) | `sum_ln + ln(..)` to `*` or `-`; `c - c_out` to `c + c_out` | Only `mean_ln` changes, and the slope uses `sum(dev_t * (ln - mean_ln))` where `sum(dev_t)` is 0, so the slope is the same up to rounding. |
| src/infiltration.rs line 331 (ach_from_decay_series) | `ln - mean_ln` to `+` | A constant added to every `ln` term is multiplied by `sum(dev_t)`, which is 0, so the slope is the same up to rounding. |
| src/monthly.rs line 46 (erbs) | `h > 0` to `h >= 0` | At `h == 0` the branch gives `h + x` with `h` zero, which is `x`, the value of the other branch. |
| src/power_law.rs line 322 (power_law_flow) | `dp > 0` to `>=` | The branch is reached only when `mag > 0`, so `dp` is never 0 there. |
| src/power_law.rs line 475 (neutral_level) | `t_in > t_out` to `>=` | The case `t_in == t_out` returns an error on the line before, so the comparison never sees equal values. |
| src/power_law.rs line 494 (neutral_inputs) | `z < lo` to `<=` | At `z == lo` both branches give the same value. |
| src/power_law.rs line 495 (neutral_inputs) | `z > hi` to `>=` | At `z == hi` both branches give the same value. |
| src/power_law.rs line 547 (stack_flows) | `*slot < 0` to `<=` | At a zero slot the code subtracts zero from `inflow`, which leaves it unchanged. |
| src/series.rs line 36 (hourly) | `d > 0` to `>=` | At `d == 0` the code adds zero to the sum, which leaves it unchanged. |
| src/series.rs line 260 (degree_days_from_bins) | `d > 0` to `>=` | At `d == 0` the code adds `h * 0`, which is zero for a finite `h`, so the sum is unchanged. |
| src/series.rs line 293 (bin_energy) | `balance > t` to `>=` | At equality the term is `h * ua * 0 / efficiency`, which is zero for finite inputs, so the sum is unchanged. |

Killed by tests in `tests/mutants_3_fit_power_law.rs` (confirmed by a mutation run): power_law.rs 458, 464 (three), 475 (`sum > 0`), 494 (`<` to `==`); series.rs 216 (two), 217; fit.rs 352, 369, 197 (`>` to `==`).

Open, no test written: fit.rs 204 (two: the score of a base with no spread, `0 - 1` to `0 + 1` and `0 / 1`; a test was tried and did not kill them), fit.rs 373 (`>` to `>=`, a tie of r squared), fit.rs 381 and 386 (the `-` and `+` of the refine window: the golden search hides them).
