Mutants not caught before this row: 3; killed by this row: 1; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| src/monthly.rs line 46 (erbs) | `h > 0` to `h >= 0` | At `h == 0` the branch gives `h + x` with `h` zero, which is `x`, the same value as the other branch. |
| src/series.rs line 44 (hourly) | `d > 0` to `d >= 0` | At `d == 0` the code adds zero to the sum, and adding zero leaves the sum unchanged. |
